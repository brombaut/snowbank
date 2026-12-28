//! Pay endpoints.

use crate::{ApiResult, AppState, ErrorBody, ImportQuery, ImportResult, attachment, bad, csv_amount, import, internal, not_found};
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use chrono::NaiveDate;
use engine::Cents;
use engine::pay::{Pay, PayKind, PayReport, YearPay};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use storage::Store;
use utoipa::{IntoParams, ToSchema};

/// Pay and other income, newest first.
#[utoipa::path(get, path = "/api/pay", responses((status = 200, body = Vec<Pay>)))]
pub(crate) async fn list_pay(State(s): State<AppState>) -> ApiResult<Json<Vec<Pay>>> {
    Ok(Json(s.lock().unwrap().pay()?))
}

/// Pay totals by calendar year, newest first.
#[utoipa::path(get, path = "/api/pay/years", responses((status = 200, body = Vec<YearPay>)))]
pub(crate) async fn pay_years(State(s): State<AppState>) -> ApiResult<Json<Vec<YearPay>>> {
    Ok(Json(engine::pay::by_year(&s.lock().unwrap().pay()?)))
}

#[derive(Deserialize, IntoParams)]
pub(crate) struct PayReportQuery {
    /// A calendar year; all years if left out.
    year: Option<i32>,
    /// Today, for a year not over yet. Defaults to the actual date.
    as_of: Option<NaiveDate>,
}

/// Where gross pay went over a year, by month, compared with the same days of
/// the year before; or over all years, by year. Null when no pay is recorded.
#[utoipa::path(get, path = "/api/pay/report", params(PayReportQuery), responses((status = 200, body = Option<PayReport>), (status = 400, body = ErrorBody)))]
pub(crate) async fn pay_report(State(s): State<AppState>, Query(q): Query<PayReportQuery>) -> ApiResult<Json<Option<PayReport>>> {
    if q.year.is_some_and(|y| !(1900..=2200).contains(&y)) {
        return Err(bad("That is not a year."));
    }
    let today = q.as_of.unwrap_or_else(|| chrono::Local::now().date_naive());
    Ok(Json(engine::pay::report(&s.lock().unwrap().pay()?, q.year, today)))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct PayEntry {
    /// The day it was paid.
    date: NaiveDate,
    /// The employer, or where it came from.
    source: String,
    /// Defaults to pay.
    #[serde(default)]
    kind: PayKind,
    /// Before deductions, without taxable benefits.
    gross: Cents,
    /// Taxed but not paid out, such as employer insurance premiums.
    #[serde(default)]
    taxable_benefits: Cents,
    /// Deducted before tax, such as a group RRSP.
    #[serde(default)]
    pre_tax: Cents,
    /// Income tax, QPP or CPP, EI and QPIP.
    #[serde(default)]
    taxes: Cents,
    /// Deducted after tax, such as insurance.
    #[serde(default)]
    post_tax: Cents,
    /// The amount received. Defaults to gross less the deductions.
    take_home: Option<Cents>,
}

fn check(id: i64, b: PayEntry) -> ApiResult<Pay> {
    let source = b.source.trim().to_owned();
    if source.is_empty() {
        return Err(bad("Pay needs a source, such as the employer."));
    }
    let take_home = b.take_home.unwrap_or_else(|| engine::pay::take_home(b.gross, b.pre_tax, b.taxes, b.post_tax));
    Ok(Pay {
        id,
        date: b.date,
        source,
        kind: b.kind,
        gross: b.gross,
        taxable_benefits: b.taxable_benefits,
        pre_tax: b.pre_tax,
        taxes: b.taxes,
        post_tax: b.post_tax,
        take_home,
    })
}

/// Adds a pay, or other income.
#[utoipa::path(post, path = "/api/pay", request_body = PayEntry, responses((status = 201, body = Pay), (status = 400, body = ErrorBody)))]
pub(crate) async fn add_pay(State(s): State<AppState>, body: Result<Json<PayEntry>, JsonRejection>) -> ApiResult<(StatusCode, Json<Pay>)> {
    let Json(b) = body?;
    let mut p = check(0, b)?;
    p.id = s.lock().unwrap().add_pay(&p)?;
    Ok((StatusCode::CREATED, Json(p)))
}

/// Replaces a pay record.
#[utoipa::path(put, path = "/api/pay/{id}", request_body = PayEntry, responses(
    (status = 200, body = Pay), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn update_pay(State(s): State<AppState>, Path(id): Path<i64>, body: Result<Json<PayEntry>, JsonRejection>) -> ApiResult<Json<Pay>> {
    let Json(b) = body?;
    let p = check(id, b)?;
    if s.lock().unwrap().update_pay(&p)? { Ok(Json(p)) } else { Err(not_found(format!("No pay with id {id}."))) }
}

/// Deletes a pay record.
#[utoipa::path(delete, path = "/api/pay/{id}", responses((status = 204, description = "Deleted"), (status = 404, body = ErrorBody)))]
pub(crate) async fn delete_pay(State(s): State<AppState>, Path(id): Path<i64>) -> ApiResult<StatusCode> {
    if s.lock().unwrap().delete_pay(id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(not_found(format!("No pay with id {id}.")))
    }
}

/// What a pay import holds, beyond the counts every import has.
#[derive(Serialize, ToSchema)]
pub(crate) struct PayImport {
    count: usize,
    /// Totals by year, newest first.
    years: Vec<YearPay>,
    /// Rows worth a look, in file order. They are imported all the same.
    rows: Vec<FlaggedPay>,
}

#[derive(Serialize, ToSchema)]
struct FlaggedPay {
    /// The line in the file; the header is 1.
    row: usize,
    date: NaiveDate,
    source: String,
    gross: Cents,
    take_home: Cents,
    reasons: Vec<PayFlag>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum PayFlag {
    /// The gross amount is zero.
    Zero,
    /// Take-home isn't gross less the deductions.
    Mismatch,
    /// Exactly the same as an earlier row of the file.
    Repeat,
    /// Exactly the same as a pay already recorded.
    Recorded,
}

/// Imports a file in the pay layout, or previews it.
pub(crate) fn import_pay(store: &mut Store, text: &str, q: ImportQuery) -> ApiResult<(StatusCode, Json<ImportResult>)> {
    let parsed = import::pay(text).map_err(bad)?;
    if parsed.is_empty() {
        return Err(bad("The file has no pay."));
    }
    let recorded: HashSet<Pay> = store.pay()?.into_iter().map(|p| Pay { id: 0, ..p }).collect();
    let mut seen = HashSet::new();
    let mut rows = vec![];
    for (row, p) in &parsed {
        let flags = [
            (p.gross.0 == 0, PayFlag::Zero),
            (p.take_home != engine::pay::take_home(p.gross, p.pre_tax, p.taxes, p.post_tax), PayFlag::Mismatch),
            (recorded.contains(p), PayFlag::Recorded),
            (!seen.insert(p.clone()), PayFlag::Repeat),
        ];
        let reasons: Vec<PayFlag> = flags.into_iter().filter(|f| f.0).map(|f| f.1).collect();
        if !reasons.is_empty() {
            rows.push(FlaggedPay { row: *row, date: p.date, source: p.source.clone(), gross: p.gross, take_home: p.take_home, reasons });
        }
    }
    let pay: Vec<Pay> = parsed.into_iter().map(|(_, p)| p).collect();
    let mut res = ImportResult {
        saved: false,
        id: None,
        check_ins: 0,
        balances: 0,
        movements: 0,
        from: pay.iter().map(|p| p.date).min(),
        to: pay.iter().map(|p| p.date).max(),
        flags: vec![],
        expenses: None,
        pay: Some(PayImport { count: pay.len(), years: engine::pay::by_year(&pay), rows }),
        room: None,
    };
    if q.preview {
        return Ok((StatusCode::OK, Json(res)));
    }
    let name = q.name.unwrap_or_else(|| "pay.csv".into());
    res.id = Some(store.add_pay_import(&name, &pay)?);
    res.saved = true;
    Ok((StatusCode::CREATED, Json(res)))
}

/// Every pay, as CSV in the pay import layout (see docs/IMPORT.md), oldest first.
#[utoipa::path(get, path = "/api/export/pay.csv", responses((status = 200, description = "CSV file", content_type = "text/csv", body = String)))]
pub(crate) async fn export_pay(State(s): State<AppState>) -> ApiResult<Response> {
    let mut w = csv::Writer::from_writer(vec![]);
    w.write_record(import::PAY_COLUMNS).map_err(internal)?;
    for p in s.lock().unwrap().pay()?.iter().rev() {
        let [gross, benefits, pre_tax, taxes, post_tax, take_home] =
            [p.gross, p.taxable_benefits, p.pre_tax, p.taxes, p.post_tax, p.take_home].map(csv_amount);
        w.write_record([&p.date.to_string(), &p.source, &gross, &benefits, &pre_tax, &taxes, &post_tax, &take_home, p.kind.as_str()]).map_err(internal)?;
    }
    let today = chrono::Local::now().date_naive();
    Ok(attachment(format!("snowbank-pay-{today}.csv"), "text/csv", w.into_inner().map_err(internal)?))
}
