//! Recurring bill endpoints.

use crate::expenses::{ExpenseEntry, check_expense};
use crate::{ApiResult, AppState, ErrorBody, bad, not_found};
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::{Months, NaiveDate};
use engine::Cents;
use engine::bills::{Bill, SuggestedBill};
use engine::expenses::Expense;
use serde::{Deserialize, Serialize};
use storage::Store;
use utoipa::{IntoParams, ToSchema};

#[derive(Deserialize, IntoParams)]
pub(crate) struct AsOf {
    /// Today. Defaults to the actual date.
    as_of: Option<NaiveDate>,
}

impl AsOf {
    pub(crate) fn today(&self) -> NaiveDate {
        self.as_of.unwrap_or_else(|| chrono::Local::now().date_naive())
    }
}

#[derive(Serialize, ToSchema)]
pub(crate) struct Bills {
    /// The next one due first.
    bills: Vec<Bill>,
    /// Fixed costs recorded each month that no bill covers yet.
    suggested: Vec<SuggestedBill>,
}

/// Recurring bills, and ones the recorded expenses suggest.
#[utoipa::path(get, path = "/api/bills", params(AsOf), responses((status = 200, body = Bills)))]
pub(crate) async fn list_bills(State(s): State<AppState>, Query(q): Query<AsOf>) -> ApiResult<Json<Bills>> {
    let store = s.lock().unwrap();
    let bills = store.bills()?;
    let suggested = engine::bills::suggested(&store.expenses(None, None, None)?, &store.categories()?, &bills, q.today());
    Ok(Json(Bills { bills, suggested }))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct BillEntry {
    category_id: i64,
    note: Option<String>,
    /// The account it is paid from.
    account_id: Option<i64>,
    /// More than zero.
    cents: Cents,
    /// Months from one to the next, 1 to 12.
    months: u32,
    /// The next date to fill in, at most a year ago.
    next: NaiveDate,
}

fn check_bill(store: &Store, id: i64, b: BillEntry, today: NaiveDate) -> ApiResult<Bill> {
    if b.cents.0 <= 0 {
        return Err(bad("A bill needs an amount above zero."));
    }
    if !(1..=12).contains(&b.months) {
        return Err(bad("A bill comes back every 1 to 12 months."));
    }
    if b.next < today - Months::new(12) {
        return Err(bad("The next date can't be more than a year ago."));
    }
    let e = check_expense(store, 0, ExpenseEntry { date: b.next, cents: b.cents, category_id: b.category_id, note: b.note, account_id: b.account_id, one_off: false })?;
    Ok(Bill { id, category_id: e.category_id, note: e.note, account_id: e.account_id, cents: e.cents, months: b.months, start: b.next, next: b.next })
}

/// Adds a recurring bill.
#[utoipa::path(post, path = "/api/bills", params(AsOf), request_body = BillEntry, responses((status = 201, body = Bill), (status = 400, body = ErrorBody)))]
pub(crate) async fn add_bill(State(s): State<AppState>, Query(q): Query<AsOf>, body: Result<Json<BillEntry>, JsonRejection>) -> ApiResult<(StatusCode, Json<Bill>)> {
    let Json(b) = body?;
    let store = s.lock().unwrap();
    let mut bill = check_bill(&store, 0, b, q.today())?;
    bill.id = store.add_bill(&bill)?;
    Ok((StatusCode::CREATED, Json(bill)))
}

/// Replaces a bill. The expenses it already filled in don't change.
#[utoipa::path(put, path = "/api/bills/{id}", params(AsOf), request_body = BillEntry, responses(
    (status = 200, body = Bill), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn update_bill(
    State(s): State<AppState>,
    Path(id): Path<i64>,
    Query(q): Query<AsOf>,
    body: Result<Json<BillEntry>, JsonRejection>,
) -> ApiResult<Json<Bill>> {
    let Json(b) = body?;
    let store = s.lock().unwrap();
    let old = store.bills()?.into_iter().find(|b| b.id == id).ok_or_else(|| not_found(format!("No bill with id {id}.")))?;
    let mut bill = check_bill(&store, id, b, q.today())?;
    // Unless the dates change, the day of the month it started on is kept.
    if (bill.next, bill.months) == (old.next, old.months) {
        bill.start = old.start;
    }
    store.update_bill(&bill)?;
    Ok(Json(bill))
}

/// Deletes a bill. The expenses it filled in stay.
#[utoipa::path(delete, path = "/api/bills/{id}", responses((status = 204, description = "Deleted"), (status = 404, body = ErrorBody)))]
pub(crate) async fn delete_bill(State(s): State<AppState>, Path(id): Path<i64>) -> ApiResult<StatusCode> {
    if s.lock().unwrap().delete_bill(id)? { Ok(StatusCode::NO_CONTENT) } else { Err(not_found(format!("No bill with id {id}."))) }
}

#[derive(Serialize, ToSchema)]
pub(crate) struct Filled {
    /// Expenses recorded, to be confirmed.
    filled: usize,
}

/// Records an expense for every bill that has come due, to be confirmed. A
/// month that already has the expense (same category and note) isn't given a
/// second one. Doing it again changes nothing.
#[utoipa::path(post, path = "/api/bills/fill", params(AsOf), responses((status = 200, body = Filled)))]
pub(crate) async fn fill_bills(State(s): State<AppState>, Query(q): Query<AsOf>) -> ApiResult<Json<Filled>> {
    Ok(Json(Filled { filled: s.lock().unwrap().fill_bills(q.today())? }))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct Confirmation {
    /// The actual amount, if it isn't the one filled in. The bill's next ones use it.
    cents: Option<Cents>,
}

/// Confirms an expense a bill filled in. Editing one confirms it too.
#[utoipa::path(post, path = "/api/expenses/{id}/confirm", request_body = Confirmation, responses(
    (status = 200, body = Expense), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn confirm_expense(State(s): State<AppState>, Path(id): Path<i64>, body: Result<Json<Confirmation>, JsonRejection>) -> ApiResult<Json<Expense>> {
    let Json(b) = body?;
    let mut store = s.lock().unwrap();
    let mut e = store.expense(id)?.ok_or_else(|| not_found(format!("No expense with id {id}.")))?;
    e.cents = b.cents.unwrap_or(e.cents);
    e.confirmed = true;
    store.update_expense(&e)?;
    Ok(Json(e))
}
