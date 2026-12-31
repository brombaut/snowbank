//! Expense and category endpoints.

use crate::{ApiResult, AppState, ErrorBody, ImportQuery, ImportResult, attachment, bad, csv_amount, import, internal, not_found};
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use chrono::NaiveDate;
use engine::Cents;
use engine::expenses::{Category, Expense};
use crate::cashflow::parse_period;
use engine::spending::{Period, Spending};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use storage::Store;
use utoipa::{IntoParams, ToSchema};

pub(crate) fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Checks and tidies a category against the others: names trimmed, a group
/// that exists already spelled the same way, no two alike.
fn check_category(all: &[Category], mut c: Category) -> ApiResult<Category> {
    c.group = c.group.trim().to_owned();
    c.name = c.name.trim().to_owned();
    if c.group.is_empty() || c.name.is_empty() {
        return Err(bad("A category needs a group and a name."));
    }
    let others: Vec<&Category> = all.iter().filter(|o| o.id != c.id && same(&o.group, &c.group)).collect();
    if let Some(o) = others.first() {
        c.group = o.group.clone();
    }
    if others.iter().any(|o| same(&o.name, &c.name)) {
        return Err(bad(format!("{} already has a category named {}.", c.group, c.name)));
    }
    Ok(c)
}

fn find_category(all: &[Category], id: i64) -> ApiResult<Category> {
    all.iter().find(|c| c.id == id).cloned().ok_or_else(|| not_found(format!("No category with id {id}.")))
}

/// Expense categories, by group then name.
#[utoipa::path(get, path = "/api/categories", responses((status = 200, body = Vec<Category>)))]
pub(crate) async fn list_categories(State(s): State<AppState>) -> ApiResult<Json<Vec<Category>>> {
    Ok(Json(s.lock().unwrap().categories()?))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct NewCategory {
    /// An existing group or a new one.
    group: String,
    name: String,
    /// True for a cost that stays about the same each month. Defaults to false.
    #[serde(default)]
    fixed: bool,
}

/// Adds an expense category.
#[utoipa::path(post, path = "/api/categories", request_body = NewCategory, responses((status = 201, body = Category), (status = 400, body = ErrorBody)))]
pub(crate) async fn add_category(State(s): State<AppState>, body: Result<Json<NewCategory>, JsonRejection>) -> ApiResult<(StatusCode, Json<Category>)> {
    let Json(b) = body?;
    let store = s.lock().unwrap();
    let mut c = check_category(&store.categories()?, Category { id: 0, group: b.group, name: b.name, fixed: b.fixed })?;
    c.id = store.add_category(&c)?;
    Ok((StatusCode::CREATED, Json(c)))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct CategoryChanges {
    /// Moves the category to this group, existing or new.
    group: Option<String>,
    name: Option<String>,
    fixed: Option<bool>,
}

/// Renames a category, moves it to another group, or changes whether it is
/// fixed. Leave out what doesn't change.
#[utoipa::path(patch, path = "/api/categories/{id}", request_body = CategoryChanges, responses(
    (status = 200, body = Category), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn update_category(
    State(s): State<AppState>,
    Path(id): Path<i64>,
    body: Result<Json<CategoryChanges>, JsonRejection>,
) -> ApiResult<Json<Category>> {
    let Json(b) = body?;
    let mut store = s.lock().unwrap();
    let all = store.categories()?;
    let old = find_category(&all, id)?;
    let c = check_category(&all, Category {
        id,
        group: b.group.unwrap_or(old.group),
        name: b.name.unwrap_or(old.name),
        fixed: b.fixed.unwrap_or(old.fixed),
    })?;
    store.update_categories(std::slice::from_ref(&c))?;
    Ok(Json(c))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct GroupRename {
    from: String,
    /// If this group exists already, the two are joined.
    to: String,
}

/// Renames a category group. Returns all categories.
#[utoipa::path(post, path = "/api/categories/rename-group", request_body = GroupRename, responses(
    (status = 200, body = Vec<Category>), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn rename_group(State(s): State<AppState>, body: Result<Json<GroupRename>, JsonRejection>) -> ApiResult<Json<Vec<Category>>> {
    let Json(b) = body?;
    let mut store = s.lock().unwrap();
    let (moved, rest): (Vec<_>, Vec<_>) = store.categories()?.into_iter().partition(|c| same(&c.group, b.from.trim()));
    if moved.is_empty() {
        return Err(not_found(format!("No category group named {}.", b.from.trim())));
    }
    let moved = moved
        .into_iter()
        .map(|c| check_category(&rest, Category { group: b.to.clone(), ..c }))
        .collect::<ApiResult<Vec<_>>>()?;
    store.update_categories(&moved)?;
    Ok(Json(store.categories()?))
}

#[derive(Deserialize, IntoParams)]
pub(crate) struct DeleteCategoryQuery {
    /// Moves the category's expenses and bills to this category first. Required when it has any.
    move_to: Option<i64>,
}

/// Deletes a category. One with expenses or bills needs `move_to`.
#[utoipa::path(delete, path = "/api/categories/{id}", params(DeleteCategoryQuery), responses(
    (status = 204, description = "Deleted"), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn delete_category(State(s): State<AppState>, Path(id): Path<i64>, Query(q): Query<DeleteCategoryQuery>) -> ApiResult<StatusCode> {
    let mut store = s.lock().unwrap();
    let all = store.categories()?;
    let c = find_category(&all, id)?;
    match q.move_to {
        Some(to) if to == id => return Err(bad("Choose a different category to move the expenses to.")),
        Some(to) if !all.iter().any(|c| c.id == to) => return Err(bad(format!("No category with id {to}."))),
        Some(_) => {}
        None => {
            let count = |n: i64, what: &str| (n > 0).then(|| format!("{n} {what}{}", if n == 1 { "" } else { "s" }));
            let (expenses, bills) = store.category_uses(id)?;
            let uses: Vec<String> = [count(expenses, "expense"), count(bills, "bill")].into_iter().flatten().collect();
            if !uses.is_empty() {
                return Err(bad(format!("{} has {}. Choose a category to move them to.", c.name, uses.join(" and "))));
            }
        }
    }
    store.delete_category(id, q.move_to)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, IntoParams)]
pub(crate) struct ExpenseQuery {
    /// First day to include.
    from: Option<NaiveDate>,
    /// Last day to include.
    to: Option<NaiveDate>,
    category_id: Option<i64>,
}

/// Expenses, newest first. Every one, unless filtered.
#[utoipa::path(get, path = "/api/expenses", params(ExpenseQuery), responses((status = 200, body = Vec<Expense>), (status = 400, body = ErrorBody)))]
pub(crate) async fn list_expenses(State(s): State<AppState>, Query(q): Query<ExpenseQuery>) -> ApiResult<Json<Vec<Expense>>> {
    if let (Some(from), Some(to)) = (q.from, q.to)
        && from > to
    {
        return Err(bad(format!("The period starts ({from}) after it ends ({to}).")));
    }
    Ok(Json(s.lock().unwrap().expenses(q.from, q.to, q.category_id)?))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct ExpenseEntry {
    pub(crate) date: NaiveDate,
    /// The user's cost. Negative for a refund.
    pub(crate) cents: Cents,
    pub(crate) category_id: i64,
    pub(crate) note: Option<String>,
    /// The account it was paid from. Its balance isn't changed.
    pub(crate) account_id: Option<i64>,
    /// A cost outside a normal month: left out of averages and comparisons.
    /// Defaults to false.
    #[serde(default)]
    pub(crate) one_off: bool,
}

pub(crate) fn check_expense(store: &Store, id: i64, b: ExpenseEntry) -> ApiResult<Expense> {
    if !store.categories()?.iter().any(|c| c.id == b.category_id) {
        return Err(bad(format!("No category with id {}.", b.category_id)));
    }
    if let Some(a) = b.account_id
        && !store.accounts()?.iter().any(|x| x.id == a)
    {
        return Err(bad(format!("No account with id {a}.")));
    }
    let note = b.note.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty());
    Ok(Expense { id, date: b.date, cents: b.cents, category_id: b.category_id, note, account_id: b.account_id, one_off: b.one_off, bill_id: None, confirmed: true, label: None })
}

/// Adds an expense.
#[utoipa::path(post, path = "/api/expenses", request_body = ExpenseEntry, responses((status = 201, body = Expense), (status = 400, body = ErrorBody)))]
pub(crate) async fn add_expense(State(s): State<AppState>, body: Result<Json<ExpenseEntry>, JsonRejection>) -> ApiResult<(StatusCode, Json<Expense>)> {
    let Json(b) = body?;
    let store = s.lock().unwrap();
    let mut e = check_expense(&store, 0, b)?;
    e.id = store.add_expense(&e)?;
    Ok((StatusCode::CREATED, Json(e)))
}

/// Replaces an expense: a note or account left out is removed. Confirms one a
/// bill filled in.
#[utoipa::path(put, path = "/api/expenses/{id}", request_body = ExpenseEntry, responses(
    (status = 200, body = Expense), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn update_expense(
    State(s): State<AppState>,
    Path(id): Path<i64>,
    body: Result<Json<ExpenseEntry>, JsonRejection>,
) -> ApiResult<Json<Expense>> {
    let Json(b) = body?;
    let mut store = s.lock().unwrap();
    let mut e = check_expense(&store, id, b)?;
    let was = store.expense(id)?.ok_or_else(|| not_found(format!("No expense with id {id}.")))?;
    (e.bill_id, e.label) = (was.bill_id, was.label);
    store.update_expense(&e)?;
    Ok(Json(e))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct OneOff {
    ids: Vec<i64>,
    one_off: bool,
}

/// Marks expenses as one-off, or as normal again.
#[utoipa::path(post, path = "/api/expenses/one-off", request_body = OneOff, responses((status = 204, description = "Marked"), (status = 404, body = ErrorBody)))]
pub(crate) async fn mark_one_off(State(s): State<AppState>, body: Result<Json<OneOff>, JsonRejection>) -> ApiResult<StatusCode> {
    let Json(b) = body?;
    match s.lock().unwrap().set_one_off(&b.ids, b.one_off)? {
        None => Ok(StatusCode::NO_CONTENT),
        Some(id) => Err(not_found(format!("No expense with id {id}."))),
    }
}

/// Deletes an expense.
#[utoipa::path(delete, path = "/api/expenses/{id}", responses((status = 204, description = "Deleted"), (status = 404, body = ErrorBody)))]
pub(crate) async fn delete_expense(State(s): State<AppState>, Path(id): Path<i64>) -> ApiResult<StatusCode> {
    if s.lock().unwrap().delete_expense(id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(not_found(format!("No expense with id {id}.")))
    }
}

/// What an expenses import holds, beyond the counts every import has.
#[derive(Serialize, ToSchema)]
pub(crate) struct ExpenseImport {
    count: usize,
    total: Cents,
    /// Categories Snowbank doesn't have yet; importing adds them.
    new_categories: Vec<ImportedCategory>,
    /// Rows worth a look, in file order. They are imported all the same.
    rows: Vec<FlaggedRow>,
}

#[derive(Serialize, ToSchema)]
struct ImportedCategory {
    group: String,
    name: String,
    fixed: bool,
    /// Its expenses in the file.
    count: usize,
    total: Cents,
}

#[derive(Serialize, ToSchema)]
struct FlaggedRow {
    /// The line in the file; the header is 1.
    row: usize,
    date: NaiveDate,
    cents: Cents,
    group: String,
    category: String,
    note: Option<String>,
    reasons: Vec<RowFlag>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum RowFlag {
    /// The amount is zero.
    Zero,
    /// Exactly the same as an earlier row of the file.
    Repeat,
    /// Exactly the same as an expense already recorded.
    Recorded,
    /// A bill filled in this month's already (same category and note), and it isn't confirmed.
    Bill,
}

/// Imports a file in the expenses layout, or previews it.
pub(crate) fn import_expenses(store: &mut Store, text: &str, q: ImportQuery) -> ApiResult<(StatusCode, Json<ImportResult>)> {
    let categories = store.categories()?;
    let parsed = import::expenses(text, &store.accounts()?, &categories).map_err(bad)?;
    if parsed.expenses.is_empty() {
        return Err(bad("The file has no expenses."));
    }
    let key = |e: &Expense| (e.date, e.cents, e.category_id, e.note.clone(), e.account_id);
    let before = store.expenses(None, None, None)?;
    let recorded: HashSet<_> = before.iter().map(key).collect();
    let bills = store.bills()?;
    let filled: Vec<&Expense> = before.iter().filter(|e| !e.confirmed).collect();
    let by_bill = |e: &Expense| filled.iter().any(|f| bills.iter().any(|b| f.bill_id == Some(b.id) && b.matches(e, f.date)));
    let by_id: HashMap<i64, &Category> = categories.iter().chain(&parsed.new_categories).map(|c| (c.id, c)).collect();
    let mut seen = HashSet::new();
    let mut rows = vec![];
    for (row, e) in &parsed.expenses {
        let mut reasons = vec![];
        if e.cents.0 == 0 {
            reasons.push(RowFlag::Zero);
        }
        if recorded.contains(&key(e)) {
            reasons.push(RowFlag::Recorded);
        } else if by_bill(e) {
            reasons.push(RowFlag::Bill);
        }
        if !seen.insert(key(e)) {
            reasons.push(RowFlag::Repeat);
        }
        if !reasons.is_empty() {
            let c = by_id[&e.category_id];
            rows.push(FlaggedRow { row: *row, date: e.date, cents: e.cents, group: c.group.clone(), category: c.name.clone(), note: e.note.clone(), reasons });
        }
    }
    let expenses: Vec<Expense> = parsed.expenses.into_iter().map(|(_, e)| e).collect();
    let sum = |cents: &mut dyn Iterator<Item = Cents>| cents.fold(Cents(0), |a, c| a + c);
    let new_categories = parsed
        .new_categories
        .iter()
        .map(|c| {
            let of = || expenses.iter().filter(|e| e.category_id == c.id);
            ImportedCategory { group: c.group.clone(), name: c.name.clone(), fixed: c.fixed, count: of().count(), total: sum(&mut of().map(|e| e.cents)) }
        })
        .collect();
    let mut res = ImportResult {
        saved: false,
        id: None,
        check_ins: 0,
        balances: 0,
        movements: 0,
        from: expenses.iter().map(|e| e.date).min(),
        to: expenses.iter().map(|e| e.date).max(),
        flags: vec![],
        pay: None,
        room: None,
        expenses: Some(ExpenseImport { count: expenses.len(), total: sum(&mut expenses.iter().map(|e| e.cents)), new_categories, rows }),
    };
    if q.preview {
        return Ok((StatusCode::OK, Json(res)));
    }
    let name = q.name.unwrap_or_else(|| "expenses.csv".into());
    res.id = Some(store.add_expense_import(&name, &parsed.new_categories, &expenses)?);
    res.saved = true;
    Ok((StatusCode::CREATED, Json(res)))
}

/// Every expense, as CSV in the expenses import layout (see docs/IMPORT.md),
/// oldest first.
#[utoipa::path(get, path = "/api/export/expenses.csv", responses((status = 200, description = "CSV file", content_type = "text/csv", body = String)))]
pub(crate) async fn export_expenses(State(s): State<AppState>) -> ApiResult<Response> {
    let store = s.lock().unwrap();
    let (accounts, categories) = (store.accounts()?, store.categories()?);
    let by_id: HashMap<i64, &Category> = categories.iter().map(|c| (c.id, c)).collect();
    let mut w = csv::Writer::from_writer(vec![]);
    w.write_record(["date", "amount", "group", "category", "note", "type", "account", "one_off"]).map_err(internal)?;
    for e in store.expenses(None, None, None)?.iter().rev() {
        let c = by_id[&e.category_id];
        let account = accounts.iter().find(|a| Some(a.id) == e.account_id).map_or("", |a| &a.name);
        let kind = if c.fixed { "fixed" } else { "variable" };
        let one_off = if e.one_off { "yes" } else { "" };
        w.write_record([e.date.to_string().as_str(), &csv_amount(e.cents), &c.group, &c.name, e.note.as_deref().unwrap_or(""), kind, account, one_off]).map_err(internal)?;
    }
    let today = chrono::Local::now().date_naive();
    Ok(attachment(format!("snowbank-expenses-{today}.csv"), "text/csv", w.into_inner().map_err(internal)?))
}

#[derive(Deserialize, IntoParams)]
pub(crate) struct SpendingQuery {
    /// A month (2026-11), a year (2026) or "all". Defaults to the latest month with expenses.
    period: Option<String>,
    /// How many months a month is shown among and averaged over, 1 to 1200. Defaults to 12.
    months: Option<u32>,
    /// Counts only this category group.
    group: Option<String>,
    /// Counts only this category.
    category_id: Option<i64>,
    /// Today, for a period not over yet. Defaults to the actual date.
    as_of: Option<NaiveDate>,
}

/// Spending over a period, by month and by category, compared with the period
/// before and the monthly average. One-off expenses count in what was spent, and
/// are left out of the rest. Null when no expenses are recorded.
#[utoipa::path(get, path = "/api/spending", params(SpendingQuery), responses((status = 200, body = Option<Spending>), (status = 400, body = ErrorBody)))]
pub(crate) async fn spending(State(s): State<AppState>, Query(q): Query<SpendingQuery>) -> ApiResult<Json<Option<Spending>>> {
    let store = s.lock().unwrap();
    let (categories, expenses) = (store.categories()?, store.expenses(None, None, None)?);
    // Newest first.
    let (Some(last), Some(first)) = (expenses.first(), expenses.last()) else {
        return Ok(Json(None));
    };
    let period = match q.period.as_deref() {
        None => Period::Month(last.date),
        Some(p) => parse_period(p)?,
    };
    let months = q.months.unwrap_or(12);
    if !(1..=1200).contains(&months) {
        return Err(bad("The number of months must be from 1 to 1200."));
    }
    let counted: HashSet<i64> = categories
        .iter()
        .filter(|c| q.category_id.is_none_or(|id| c.id == id) && q.group.as_deref().is_none_or(|g| same(&c.group, g)))
        .map(|c| c.id)
        .collect();
    let picked: Vec<&Expense> = expenses.iter().filter(|e| counted.contains(&e.category_id)).collect();
    let today = q.as_of.unwrap_or_else(|| chrono::Local::now().date_naive());
    Ok(Json(Some(engine::spending::spending(&picked, &categories, first.date, last.date, period, months, today))))
}
