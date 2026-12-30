//! Cash flow endpoint.

use crate::{ApiResult, AppState, ErrorBody, bad};
use axum::Json;
use axum::extract::{Query, State};
use chrono::{Days, Months, NaiveDate};
use engine::cashflow::CashFlow;
use engine::spending::Period;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Deserialize, IntoParams)]
pub(crate) struct CashFlowQuery {
    /// A month (2026-11) or a year (2026). Defaults to the last month that is over.
    period: Option<String>,
    /// How many months a month is shown among and averaged over, 1 to 1200. Defaults to 12.
    months: Option<u32>,
    /// Today, for a month not over yet. Defaults to the actual date.
    as_of: Option<NaiveDate>,
}

/// Reads "2026-11", "2026" or "all".
pub(crate) fn parse_period(p: &str) -> ApiResult<Period> {
    if p == "all" {
        return Ok(Period::All);
    }
    match (NaiveDate::parse_from_str(&format!("{p}-01"), "%Y-%m-%d"), p.parse::<i32>()) {
        (Ok(month), _) => Ok(Period::Month(month)),
        (_, Ok(year)) if (1900..=2200).contains(&year) => Ok(Period::Year(year)),
        _ => Err(bad(format!("“{p}” is not a period; use a month (2026-11), a year (2026) or all."))),
    }
}

/// Where income went (taxes, deductions, spending, investments and what was
/// left) and the savings rate (invested ÷ gross pay), compared with the month or year before and the
/// average month. Null when the period has no pay recorded.
#[utoipa::path(get, path = "/api/cash-flow", params(CashFlowQuery), responses((status = 200, body = Option<CashFlow>), (status = 400, body = ErrorBody)))]
pub(crate) async fn cash_flow(State(s): State<AppState>, Query(q): Query<CashFlowQuery>) -> ApiResult<Json<Option<CashFlow>>> {
    let period = q.period.as_deref().map(parse_period).transpose()?;
    let count = q.months.unwrap_or(12);
    if !(1..=1200).contains(&count) {
        return Err(bad("The number of months must be from 1 to 1200."));
    }
    let today = q.as_of.unwrap_or_else(|| chrono::Local::now().date_naive());
    let store = s.lock().unwrap();
    let pay = store.pay()?;
    let Some(months) = engine::cashflow::recorded(&pay) else { return Ok(Json(None)) };
    let (accounts, check_ins) = (store.accounts()?, store.check_ins()?);
    // The end before the first month, each month's end, and a later one so the
    // last month reads the check-in closest to its end.
    let mut ends: Vec<NaiveDate> = months.iter().map(|m| *m - Days::new(1)).collect();
    let end = *months.last().expect("a month") + Months::new(1) - Days::new(1);
    ends.extend([end, today.max(end + Days::new(1))]);
    let now = engine::net_worth(&accounts, &engine::balances_of(&check_ins), *ends.last().expect("an end"));
    let put: Vec<_> = engine::history(&accounts, &check_ins, &ends).iter().take(months.len()).map(|p| engine::cashflow::invested(p, &now, &check_ins)).collect();
    Ok(Json(engine::cashflow::cash_flow(&pay, &store.expenses(None, None, None)?, &put, period, count, today)))
}
