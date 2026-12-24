//! Expense and category endpoints.

use crate::{ApiResult, AppState, ErrorBody, bad, not_found};
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::NaiveDate;
use engine::Cents;
use engine::expenses::{Category, Expense};
use serde::Deserialize;
use storage::Store;
use utoipa::{IntoParams, ToSchema};

fn same(a: &str, b: &str) -> bool {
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
    /// Moves the category's expenses to this category first. Required when it has any.
    move_to: Option<i64>,
}

/// Deletes a category. One with expenses needs `move_to`.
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
            let n = store.category_expenses(id)?;
            if n > 0 {
                let count = if n == 1 { "1 expense".to_owned() } else { format!("{n} expenses") };
                return Err(bad(format!("{} has {count}. Choose a category to move them to.", c.name)));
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
    date: NaiveDate,
    /// The user's cost. Negative for a refund.
    cents: Cents,
    category_id: i64,
    note: Option<String>,
    /// The account it was paid from. Its balance isn't changed.
    account_id: Option<i64>,
}

fn check_expense(store: &Store, id: i64, b: ExpenseEntry) -> ApiResult<Expense> {
    if !store.categories()?.iter().any(|c| c.id == b.category_id) {
        return Err(bad(format!("No category with id {}.", b.category_id)));
    }
    if let Some(a) = b.account_id
        && !store.accounts()?.iter().any(|x| x.id == a)
    {
        return Err(bad(format!("No account with id {a}.")));
    }
    let note = b.note.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty());
    Ok(Expense { id, date: b.date, cents: b.cents, category_id: b.category_id, note, account_id: b.account_id })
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

/// Replaces an expense: a note or account left out is removed.
#[utoipa::path(put, path = "/api/expenses/{id}", request_body = ExpenseEntry, responses(
    (status = 200, body = Expense), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn update_expense(
    State(s): State<AppState>,
    Path(id): Path<i64>,
    body: Result<Json<ExpenseEntry>, JsonRejection>,
) -> ApiResult<Json<Expense>> {
    let Json(b) = body?;
    let store = s.lock().unwrap();
    let e = check_expense(&store, id, b)?;
    if store.update_expense(&e)? { Ok(Json(e)) } else { Err(not_found(format!("No expense with id {id}."))) }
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
