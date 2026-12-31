//! JSON API and the embedded web UI.

mod bank;
mod bills;
mod cashflow;
mod expenses;
mod import;
mod pay;
mod room;
pub mod settings;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, Uri, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, delete, get, patch};
use axum::{Json, Router};
use chrono::{Datelike, NaiveDate};
use engine::expenses::{Category, Expense};
use engine::pace::SavedAssumptions;
use engine::room::{Pool, RoomReport, RoomStart, RoomState, RoomYear};
use engine::{Account, AccountBalance, AccountColour, AccountKind, Cents, ChangeReport, CheckIn, Flag, FlagCode, HistoryPoint, ImportBatch, Movement, NetWorth, Profile};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use storage::Store;
use utoipa::{IntoParams, OpenApi, ToSchema};

// ponytail: one global lock around the database; fine for a single user.
pub type AppState = Arc<Mutex<Store>>;

pub fn app(store: Store) -> Router {
    Router::new()
        .route("/api/accounts", get(list_accounts).post(add_account))
        .route("/api/accounts/{id}", patch(update_account))
        .route("/api/check-ins", get(list_check_ins).post(add_check_in))
        .route("/api/check-ins/draft", get(get_draft).put(put_draft).delete(delete_draft))
        .route("/api/check-ins/draft/finish", axum::routing::post(finish_draft))
        .route("/api/check-ins/{id}", delete(delete_check_in))
        .route("/api/imports", get(list_imports).post(add_import))
        .route("/api/imports/{id}", delete(delete_import))
        .route("/api/net-worth", get(net_worth))
        .route("/api/change", get(change))
        .route("/api/history", get(history))
        .route("/api/pace", get(pace))
        .route("/api/pace/assumptions", get(get_pace_assumptions).put(put_pace_assumptions))
        .route("/api/profile", get(get_profile).put(put_profile))
        .route("/api/loans", get(list_loans))
        .route("/api/export", get(export_json))
        .route("/api/export/records.csv", get(export_csv))
        .route("/api/export/pay.csv", get(pay::export_pay))
        .route("/api/export/expenses.csv", get(expenses::export_expenses))
        .route("/api/accounts/{id}/loan", axum::routing::put(set_loan))
        .route("/api/room", get(room_report))
        .route("/api/room-starts", get(list_room_starts).post(add_room_start))
        .route("/api/room-starts/{id}", delete(delete_room_start))
        .route("/api/categories", get(expenses::list_categories).post(expenses::add_category))
        .route("/api/categories/{id}", patch(expenses::update_category).delete(expenses::delete_category))
        .route("/api/categories/rename-group", axum::routing::post(expenses::rename_group))
        .route("/api/expenses", get(expenses::list_expenses).post(expenses::add_expense))
        .route("/api/expenses/{id}/confirm", axum::routing::post(bills::confirm_expense))
        .route("/api/expenses/one-off", axum::routing::post(expenses::mark_one_off))
        .route("/api/bills", get(bills::list_bills).post(bills::add_bill))
        .route("/api/bills/fill", axum::routing::post(bills::fill_bills))
        .route("/api/bills/{id}", axum::routing::put(bills::update_bill).delete(bills::delete_bill))
        .route("/api/bank-files", get(bank::list_bank_files).post(bank::add_bank_file))
        .route("/api/bank-files/rows", axum::routing::put(bank::sort_bank_rows))
        .route("/api/bank-files/{id}/save", axum::routing::post(bank::save_bank_file))
        .route("/api/spending", get(expenses::spending))
        .route("/api/expenses/{id}", axum::routing::put(expenses::update_expense).delete(expenses::delete_expense))
        .route("/api/cash-flow", get(cashflow::cash_flow))
        .route("/api/milestones", get(milestones))
        .route("/api/pay", get(pay::list_pay).post(pay::add_pay))
        .route("/api/pay/years", get(pay::pay_years))
        .route("/api/pay/report", get(pay::pay_report))
        .route("/api/pay/{id}", axum::routing::put(pay::update_pay).delete(pay::delete_pay))
        .route("/api/status", get(status))
        .route("/api/data-folder", axum::routing::put(set_data_folder))
        .route("/api/openapi.json", get(|| async { Json(ApiDoc::openapi()) }))
        .route("/api/{*rest}", any(api_not_found))
        .fallback(get(ui))
        .layer(middleware::from_fn(own_page_only))
        .with_state(Arc::new(Mutex::new(store)))
}

/// Refuses requests that other websites make through the user's browser.
/// There is no login, so this is what keeps them out: the address asked for
/// must be this computer (a site can point its own name at 127.0.0.1), and a
/// request sent by a page must come from Snowbank's own. Scripts send no Origin.
async fn own_page_only(headers: HeaderMap, req: axum::extract::Request, next: Next) -> Response {
    let host = headers.get(header::HOST).map(|h| h.to_str().unwrap_or_default());
    let name = host.map(|h| h.rsplit_once(':').filter(|(_, port)| port.bytes().all(|b| b.is_ascii_digit())).map_or(h, |(name, _)| name));
    let local = name.is_none_or(|n| ["127.0.0.1", "localhost", "[::1]"].contains(&n));
    let own = headers.get(header::ORIGIN).is_none_or(|o| host.is_some_and(|h| o.as_bytes() == format!("http://{h}").as_bytes()));
    if local && own {
        return next.run(req).await;
    }
    (StatusCode::FORBIDDEN, Json(ErrorBody { error: "Snowbank only answers its own page on this computer.".into() })).into_response()
}

#[derive(OpenApi)]
#[openapi(
    info(title = "Snowbank API", description = "Local API of a Snowbank server. Amounts are integer cents; dates are YYYY-MM-DD."),
    paths(list_accounts, add_account, update_account, list_check_ins, add_check_in, get_draft, put_draft, delete_draft, finish_draft, delete_check_in, list_imports, add_import, delete_import, net_worth, change, history, pace, get_pace_assumptions, put_pace_assumptions, get_profile, put_profile, list_loans, set_loan, export_json, export_csv, expenses::export_expenses, room_report, list_room_starts, add_room_start, delete_room_start, expenses::list_categories, expenses::add_category, expenses::update_category, expenses::rename_group, expenses::delete_category, expenses::list_expenses, expenses::add_expense, expenses::update_expense, expenses::delete_expense, expenses::mark_one_off, expenses::spending, bills::list_bills, bills::add_bill, bills::update_bill, bills::delete_bill, bills::fill_bills, bills::confirm_expense, bank::add_bank_file, bank::list_bank_files, bank::sort_bank_rows, bank::save_bank_file, milestones, cashflow::cash_flow, pay::list_pay, pay::pay_years, pay::pay_report, pay::add_pay, pay::update_pay, pay::delete_pay, pay::export_pay, status, set_data_folder)
)]
pub struct ApiDoc;

/// The API description as pretty JSON, as committed in docs/openapi.json.
pub fn openapi_json() -> String {
    ApiDoc::openapi().to_pretty_json().unwrap() + "\n"
}

/// An error with a message in the user's terms.
pub struct ApiError(StatusCode, String);

#[derive(Serialize, ToSchema)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(ErrorBody { error: self.1 })).into_response()
    }
}

impl From<storage::Error> for ApiError {
    fn from(e: storage::Error) -> Self {
        ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {e}"))
    }
}

impl From<JsonRejection> for ApiError {
    fn from(e: JsonRejection) -> Self {
        ApiError(e.status(), e.body_text())
    }
}

fn bad(msg: impl Into<String>) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg.into())
}

fn internal(e: impl std::fmt::Display) -> ApiError {
    ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

fn not_found(msg: impl Into<String>) -> ApiError {
    ApiError(StatusCode::NOT_FOUND, msg.into())
}

type ApiResult<T> = Result<T, ApiError>;

async fn api_not_found(Path(rest): Path<String>) -> ApiError {
    ApiError(StatusCode::NOT_FOUND, format!("No API endpoint /api/{rest}"))
}

/// All accounts.
#[utoipa::path(get, path = "/api/accounts", responses((status = 200, body = Vec<Account>)))]
async fn list_accounts(State(s): State<AppState>) -> ApiResult<Json<Vec<Account>>> {
    Ok(Json(s.lock().unwrap().accounts()?))
}

#[derive(Deserialize, ToSchema)]
struct NewAccount {
    name: String,
    kind: AccountKind,
    /// The user's share in percent, 1 to 100. Defaults to 100; 50 for a
    /// typical joint account.
    #[serde(default = "full_share")]
    share_pct: u8,
    /// Defaults to the first colour no account uses yet.
    colour: Option<AccountColour>,
    /// Opening balance for the whole account. It joins the check-in already
    /// on `as_of`, if any, so setting up several accounts makes one check-in.
    balance: Option<Cents>,
    /// Date of the opening balance. Defaults to today.
    as_of: Option<NaiveDate>,
}

fn full_share() -> u8 {
    100
}

/// Adds an account.
#[utoipa::path(post, path = "/api/accounts", request_body = NewAccount, responses(
    (status = 201, body = Account),
    (status = 400, body = ErrorBody),
))]
async fn add_account(
    State(s): State<AppState>,
    body: Result<Json<NewAccount>, JsonRejection>,
) -> ApiResult<(StatusCode, Json<Account>)> {
    let Json(body) = body?;
    let name = body.name.trim();
    if name.is_empty() {
        return Err(bad("Account name can't be empty."));
    }
    if !(1..=100).contains(&body.share_pct) {
        return Err(bad("Ownership share must be between 1 and 100 percent."));
    }
    let mut store = s.lock().unwrap();
    let colour = match body.colour {
        Some(c) => c,
        None => AccountColour::next(&store.accounts()?),
    };
    let account = store.add_account(name, body.kind, body.share_pct, colour)?;
    if let Some(cents) = body.balance {
        let as_of = body.as_of.unwrap_or_else(|| chrono::Local::now().date_naive());
        store.add_opening_balance(account.id, as_of, cents)?;
    }
    Ok((StatusCode::CREATED, Json(account)))
}

#[derive(Deserialize, ToSchema)]
struct AccountChanges {
    name: Option<String>,
    /// The user's share in percent, 1 to 100.
    share_pct: Option<u8>,
    colour: Option<AccountColour>,
}

/// Renames an account or changes its share or colour. Leave out what doesn't change.
#[utoipa::path(patch, path = "/api/accounts/{id}", request_body = AccountChanges, responses(
    (status = 200, body = Account),
    (status = 400, body = ErrorBody),
    (status = 404, body = ErrorBody),
))]
async fn update_account(
    State(s): State<AppState>,
    Path(id): Path<i64>,
    body: Result<Json<AccountChanges>, JsonRejection>,
) -> ApiResult<Json<Account>> {
    let Json(body) = body?;
    let store = s.lock().unwrap();
    let Some(mut account) = store.accounts()?.into_iter().find(|a| a.id == id) else {
        return Err(not_found(format!("No account with id {id}.")));
    };
    if let Some(name) = body.name {
        let name = name.trim();
        if name.is_empty() {
            return Err(bad("Account name can't be empty."));
        }
        account.name = name.to_owned();
    }
    if let Some(pct) = body.share_pct {
        if !(1..=100).contains(&pct) {
            return Err(bad("Ownership share must be between 1 and 100 percent."));
        }
        account.share_pct = pct;
    }
    if let Some(colour) = body.colour {
        account.colour = colour;
    }
    store.update_account(&account)?;
    Ok(Json(account))
}

/// All check-ins, oldest first, with their balances and money moved.
#[utoipa::path(get, path = "/api/check-ins", responses((status = 200, body = Vec<CheckIn>)))]
async fn list_check_ins(State(s): State<AppState>) -> ApiResult<Json<Vec<CheckIn>>> {
    Ok(Json(s.lock().unwrap().check_ins()?))
}

/// Deletes a check-in with its balances and money moved.
#[utoipa::path(delete, path = "/api/check-ins/{id}", responses(
    (status = 204, description = "Deleted"),
    (status = 404, body = ErrorBody),
))]
async fn delete_check_in(State(s): State<AppState>, Path(id): Path<i64>) -> ApiResult<StatusCode> {
    if s.lock().unwrap().delete_check_in(id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(not_found(format!("No check-in with id {id}.")))
    }
}

#[derive(Deserialize, ToSchema)]
struct NewCheckIn {
    date: NaiveDate,
    /// Balances for the accounts that changed; leave the rest out.
    balances: Vec<NewBalance>,
    /// Money moved in or out since each account's previous check-in.
    /// Only for investment and registered accounts with a balance here.
    #[serde(default)]
    movements: Vec<Movement>,
}

/// A recorded balance. Liabilities are the amount owed.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
struct NewBalance {
    account_id: i64,
    cents: Cents,
}

#[derive(Deserialize, IntoParams)]
struct PreviewQuery {
    /// Return the result without saving.
    #[serde(default)]
    preview: bool,
}

#[derive(Serialize, ToSchema)]
struct CheckInResult {
    saved: bool,
    /// The new check-in's id; null for a preview.
    id: Option<i64>,
    /// Things to look at; they don't stop the save.
    flags: Vec<Flag>,
    /// Net worth on the check-in date without this check-in.
    before: NetWorth,
    /// Net worth on the check-in date with it.
    after: NetWorth,
    /// Change from the previous check-in to this one, with it.
    change: ChangeReport,
    /// For each pool this check-in contributes to: available room before and after it.
    room: Vec<RoomEffect>,
}

/// Records a check-in: balances for the accounts that changed. With
/// `preview=true`, returns the same result without saving.
#[utoipa::path(post, path = "/api/check-ins", params(PreviewQuery), request_body = NewCheckIn, responses(
    (status = 201, description = "Saved", body = CheckInResult),
    (status = 200, description = "Preview, not saved", body = CheckInResult),
    (status = 400, body = ErrorBody),
))]
async fn add_check_in(
    State(s): State<AppState>,
    Query(q): Query<PreviewQuery>,
    body: Result<Json<NewCheckIn>, JsonRejection>,
) -> ApiResult<(StatusCode, Json<CheckInResult>)> {
    let Json(body) = body?;
    let balances: Vec<AccountBalance> = body
        .balances
        .iter()
        .map(|b| AccountBalance { account_id: b.account_id, cents: b.cents, movements_recorded: true })
        .collect();
    let mut store = s.lock().unwrap();
    let save = if q.preview { Save::Preview } else { Save::New };
    record_check_in(&mut store, body.date, balances, body.movements, save)
}

enum Save {
    Preview,
    New,
    /// Save and clear the draft.
    Draft,
}

/// Checks a check-in, works out its result, and saves it unless previewing.
fn record_check_in(
    store: &mut Store,
    date: NaiveDate,
    balances: Vec<AccountBalance>,
    movements: Vec<Movement>,
    save: Save,
) -> ApiResult<(StatusCode, Json<CheckInResult>)> {
    let accounts = store.accounts()?;
    validate_check_in(&accounts, date, &balances, &movements).map_err(bad)?;

    let pairs: Vec<(i64, Cents)> = balances.iter().map(|b| (b.account_id, b.cents)).collect();
    let mut check_ins = store.check_ins()?;
    let recorded = engine::balances_of(&check_ins);
    let mut flags = engine::check_in_flags(&accounts, &recorded, date, &pairs, &movements);
    let before = engine::net_worth(&accounts, &recorded, date);
    let previous = check_ins.iter().map(|c| c.date).filter(|d| *d < date).max();
    flags.extend(engine::redeposit_flags(&accounts, &check_ins, date, &movements));

    // The newest check-in on its date, so its balances win over any on the same date.
    let at = check_ins.partition_point(|c| c.date <= date);
    check_ins.insert(at, CheckIn { id: 0, date, import_batch_id: None, balances: balances.clone(), movements: movements.clone() });
    let after = engine::net_worth(&accounts, &engine::balances_of(&check_ins), date);
    let (room_flags, room) = room_effects(store, &accounts, &store.check_ins()?, &check_ins, date)?;
    flags.extend(room_flags);
    let change = engine::change_report(&accounts, &check_ins, previous.unwrap_or(date), date);

    let mut res = CheckInResult { saved: false, id: None, flags, before, after, change, room };
    res.id = match save {
        Save::Preview => return Ok((StatusCode::OK, Json(res))),
        Save::New => Some(store.add_check_in(date, None, &balances, &movements)?),
        Save::Draft => Some(store.finish_draft(date, &balances, &movements)?),
    };
    res.saved = true;
    Ok((StatusCode::CREATED, Json(res)))
}

/// The open check-in: what has been entered so far this month. Saved as it
/// is entered, and turned into a check-in when finished.
#[derive(Serialize, Deserialize, ToSchema)]
struct Draft {
    /// The check-in's date.
    date: NaiveDate,
    /// Balances entered so far, changed or not. Liabilities are the amount owed.
    #[serde(default)]
    balances: Vec<NewBalance>,
    /// Money put in or taken out during the month, one entry each.
    #[serde(default)]
    moves: Vec<DraftMove>,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum MoveKind {
    Contribution,
    Withdrawal,
}

/// Money put into or taken out of an investment, registered or property account.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
struct DraftMove {
    /// The day the money moved.
    date: NaiveDate,
    account_id: i64,
    kind: MoveKind,
    /// Always positive.
    cents: Cents,
    /// Where the money came from (a contribution) or went to (a withdrawal),
    /// when it is an account in Snowbank. A cash account is noted only: its
    /// balance already shows the money. A registered account that allows a
    /// direct transfer (same kind, or RRSP and FHSA) makes it a direct
    /// transfer. Any other account gets the matching withdrawal or contribution.
    #[serde(default)]
    other_account_id: Option<i64>,
    /// Moved by direct transfer from or to a registered account at an
    /// institution that isn't in Snowbank.
    #[serde(default)]
    other_institution: bool,
    /// A contribution made by an employer (a group RRSP, say).
    #[serde(default)]
    employer: bool,
}

/// The check-in a draft makes: balances that changed or have money moved, and
/// the movements its entries make.
fn draft_check_in(accounts: &[Account], recorded: &[engine::Balance], d: &Draft) -> Result<(Vec<AccountBalance>, Vec<Movement>), String> {
    use engine::MovementKind as K;
    let account = |id: i64| accounts.iter().find(|a| a.id == id).ok_or(format!("No account with id {id}."));
    let registered = |k: AccountKind| matches!(k, AccountKind::Tfsa | AccountKind::Rrsp | AccountKind::Fhsa);
    let mut movements = vec![];
    for m in &d.moves {
        let a = account(m.account_id)?;
        let contribution = m.kind == MoveKind::Contribution;
        let (here, there) = if contribution { (K::Contribution, K::Withdrawal) } else { (K::Withdrawal, K::Contribution) };
        let (t_here, t_there) = if contribution { (K::TransferIn, K::TransferOut) } else { (K::TransferOut, K::TransferIn) };
        let mv = |account_id, kind, counterpart_account_id, employer| Movement {
            account_id,
            kind,
            cents: m.cents,
            counterpart_account_id,
            employer,
            date: Some(m.date),
        };
        if m.employer && (!contribution || m.other_account_id.is_some() || m.other_institution) {
            return Err(format!("An employer contribution to {} comes from the employer, not from another account.", a.name));
        }
        if m.other_institution && (!registered(a.kind) || m.other_account_id.is_some()) {
            return Err(format!("Only a registered account takes a direct transfer from another institution; {} isn't one.", a.name));
        }
        match m.other_account_id {
            None if m.other_institution => movements.push(mv(a.id, t_here, None, false)),
            None => movements.push(mv(a.id, here, None, m.employer)),
            Some(o) => {
                let o = account(o)?;
                if o.id == a.id {
                    return Err(format!("Money can't move from {} to itself.", a.name));
                }
                let direct = registered(a.kind)
                    && registered(o.kind)
                    && (a.kind == o.kind || !matches!((a.kind, o.kind), (AccountKind::Tfsa, _) | (_, AccountKind::Tfsa)));
                if !o.kind.tracks_movements() {
                    movements.push(mv(a.id, here, Some(o.id), false));
                } else if direct {
                    movements.push(mv(a.id, t_here, Some(o.id), false));
                    movements.push(mv(o.id, t_there, Some(a.id), false));
                } else {
                    movements.push(mv(a.id, here, Some(o.id), false));
                    movements.push(mv(o.id, there, Some(a.id), false));
                }
            }
        }
    }

    let latest = |id: i64| {
        recorded
            .iter()
            .filter(|b| b.account_id == id && b.date <= d.date)
            .fold(None::<&engine::Balance>, |best, b| match best {
                Some(x) if x.date > b.date => Some(x),
                _ => Some(b),
            })
            .map(|b| b.cents)
    };
    let moved = |id: i64| movements.iter().any(|m: &Movement| m.account_id == id);
    let mut balances: Vec<AccountBalance> = d
        .balances
        .iter()
        .filter(|b| latest(b.account_id) != Some(b.cents) || moved(b.account_id))
        .map(|b| AccountBalance { account_id: b.account_id, cents: b.cents, movements_recorded: true })
        .collect();
    for m in &movements {
        if balances.iter().any(|b| b.account_id == m.account_id) {
            continue;
        }
        let a = account(m.account_id)?;
        let cents = latest(a.id).ok_or(format!("Enter {}'s balance: money moved in or out of it needs one.", a.name))?;
        balances.push(AccountBalance { account_id: a.id, cents, movements_recorded: true });
    }
    Ok((balances, movements))
}

/// The open check-in, or null if there is none.
#[utoipa::path(get, path = "/api/check-ins/draft", responses((status = 200, body = Option<Draft>)))]
async fn get_draft(State(s): State<AppState>) -> ApiResult<Json<Option<Draft>>> {
    // Written by put_draft from a valid Draft.
    let body = s.lock().unwrap().draft()?;
    Ok(Json(body.map(|b| serde_json::from_str(&b).expect("draft in database"))))
}

/// Saves the open check-in as entered so far. It is checked when previewed or finished.
#[utoipa::path(put, path = "/api/check-ins/draft", request_body = Draft, responses(
    (status = 200, body = Draft),
    (status = 400, body = ErrorBody),
))]
async fn put_draft(State(s): State<AppState>, body: Result<Json<Draft>, JsonRejection>) -> ApiResult<Json<Draft>> {
    let Json(body) = body?;
    s.lock().unwrap().set_draft(&serde_json::to_string(&body).expect("draft serializes"))?;
    Ok(Json(body))
}

/// Discards the open check-in.
#[utoipa::path(delete, path = "/api/check-ins/draft", responses((status = 204, description = "Discarded")))]
async fn delete_draft(State(s): State<AppState>) -> ApiResult<StatusCode> {
    s.lock().unwrap().delete_draft()?;
    Ok(StatusCode::NO_CONTENT)
}

/// Finishes the open check-in: saves it as a check-in and clears the draft.
/// Only balances that changed, and accounts with money moved, are recorded.
/// With `preview=true`, returns the result without saving.
#[utoipa::path(post, path = "/api/check-ins/draft/finish", params(PreviewQuery), responses(
    (status = 201, description = "Saved", body = CheckInResult),
    (status = 200, description = "Preview, not saved", body = CheckInResult),
    (status = 400, body = ErrorBody),
))]
async fn finish_draft(State(s): State<AppState>, Query(q): Query<PreviewQuery>) -> ApiResult<(StatusCode, Json<CheckInResult>)> {
    let mut store = s.lock().unwrap();
    let Some(body) = store.draft()? else { return Err(bad("There is no open check-in.")) };
    let draft: Draft = serde_json::from_str(&body).expect("draft in database");
    let accounts = store.accounts()?;
    let recorded = engine::balances_of(&store.check_ins()?);
    let (balances, movements) = draft_check_in(&accounts, &recorded, &draft).map_err(bad)?;
    if balances.is_empty() {
        return Err(bad("Nothing has changed since the last check-in."));
    }
    let save = if q.preview { Save::Preview } else { Save::Draft };
    record_check_in(&mut store, draft.date, balances, movements, save)
}

#[derive(Deserialize, IntoParams)]
struct ImportQuery {
    /// "wide", "long", "expenses", "pay" or "room" (see docs/IMPORT.md).
    layout: String,
    /// The file name, to recognise the import later.
    name: Option<String>,
    /// Check the file and return the result without saving.
    #[serde(default)]
    preview: bool,
}

#[derive(Serialize, ToSchema)]
struct ImportResult {
    saved: bool,
    /// The import's id, for undoing it; null for a preview.
    id: Option<i64>,
    check_ins: usize,
    balances: usize,
    movements: usize,
    /// First and last dates in the file.
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
    /// Things to look at; they don't stop the import.
    flags: Vec<Flag>,
    /// For the expenses layout; null otherwise.
    expenses: Option<expenses::ExpenseImport>,
    /// For the pay layout; null otherwise.
    pay: Option<pay::PayImport>,
    /// For the room layout; null otherwise.
    room: Option<room::RoomImport>,
}

/// Imports history from a CSV file (the request body), in the wide, long,
/// expenses, pay or room layout. The accounts must exist already; the expenses layout
/// adds the categories it needs. With `preview=true`, checks the
/// file and returns the result without saving.
#[utoipa::path(post, path = "/api/imports", params(ImportQuery),
    request_body(content = String, content_type = "text/csv"),
    responses(
        (status = 201, description = "Imported", body = ImportResult),
        (status = 200, description = "Preview, not saved", body = ImportResult),
        (status = 400, body = ErrorBody),
    ))]
async fn add_import(State(s): State<AppState>, Query(q): Query<ImportQuery>, text: String) -> ApiResult<(StatusCode, Json<ImportResult>)> {
    let mut store = s.lock().unwrap();
    if q.layout == "expenses" {
        return expenses::import_expenses(&mut store, &text, q);
    }
    if q.layout == "pay" {
        return pay::import_pay(&mut store, &text, q);
    }
    if q.layout == "room" {
        return room::import_room(&mut store, &text, q);
    }
    let accounts = store.accounts()?;
    let parsed = match q.layout.as_str() {
        "wide" => import::wide(&text, &accounts),
        "long" => import::long(&text, &accounts),
        other => Err(format!("“{other}” is not a layout; use wide, long, expenses, pay or room.")),
    }
    .map_err(bad)?;
    if parsed.is_empty() {
        return Err(bad("The file has no balances."));
    }

    let mut recorded = engine::balances_of(&store.check_ins()?);
    let mut flags = vec![];
    for (row, c) in &parsed {
        validate_check_in(&accounts, c.date, &c.balances, &c.movements).map_err(|e| bad(format!("Row {row} ({}): {e}", c.date)))?;
        let pairs: Vec<(i64, Cents)> = c.balances.iter().map(|b| (b.account_id, b.cents)).collect();
        for mut f in engine::check_in_flags(&accounts, &recorded, c.date, &pairs, &c.movements) {
            // Without money in/out data, a large change is expected, not suspicious.
            let unsplit = c.balances.iter().any(|b| Some(b.account_id) == f.account_id && !b.movements_recorded);
            if f.code == FlagCode::LargeChange && unsplit {
                continue;
            }
            f.message = format!("{}: {}", c.date, f.message);
            flags.push(f);
        }
        recorded.extend(c.balances.iter().map(|b| engine::Balance { account_id: b.account_id, date: c.date, cents: b.cents }));
    }

    let check_ins: Vec<engine::NewCheckIn> = parsed.into_iter().map(|(_, c)| c).collect();
    let mut res = ImportResult {
        saved: false,
        id: None,
        check_ins: check_ins.len(),
        balances: check_ins.iter().map(|c| c.balances.len()).sum(),
        movements: check_ins.iter().map(|c| c.movements.len()).sum(),
        from: check_ins.first().map(|c| c.date),
        to: check_ins.last().map(|c| c.date),
        flags,
        expenses: None,
        pay: None,
        room: None,
    };
    if q.preview {
        return Ok((StatusCode::OK, Json(res)));
    }
    let name = q.name.unwrap_or_else(|| "history.csv".into());
    res.id = Some(store.add_import(&name, &q.layout, &check_ins)?);
    res.saved = true;
    Ok((StatusCode::CREATED, Json(res)))
}

/// History imports, newest first. A bank file is one once all its rows are sorted.
#[utoipa::path(get, path = "/api/imports", responses((status = 200, body = Vec<ImportBatch>)))]
async fn list_imports(State(s): State<AppState>) -> ApiResult<Json<Vec<ImportBatch>>> {
    Ok(Json(s.lock().unwrap().imports()?))
}

/// Undoes an import: deletes the check-ins, expenses, pay or room years it created, and the
/// categories it added that no other expense uses. A bank file still being sorted
/// is discarded, and bills' expenses it changed go back to what they were.
#[utoipa::path(delete, path = "/api/imports/{id}", responses(
    (status = 204, description = "Undone"),
    (status = 404, body = ErrorBody),
))]
async fn delete_import(State(s): State<AppState>, Path(id): Path<i64>) -> ApiResult<StatusCode> {
    if s.lock().unwrap().delete_import(id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(not_found(format!("No import with id {id}.")))
    }
}

/// Checks a check-in against the accounts, in the user's terms.
pub(crate) fn validate_check_in(accounts: &[Account], date: NaiveDate, balances: &[AccountBalance], movements: &[Movement]) -> Result<(), String> {
    let mut seen = HashSet::new();
    for b in balances {
        let Some(account) = accounts.iter().find(|a| a.id == b.account_id) else {
            return Err(format!("No account with id {}.", b.account_id));
        };
        if !seen.insert(b.account_id) {
            return Err(format!("{} appears twice in this check-in.", account.name));
        }
    }
    for m in movements {
        let Some(account) = accounts.iter().find(|a| a.id == m.account_id) else {
            return Err(format!("No account with id {}.", m.account_id));
        };
        if !account.kind.tracks_movements() {
            return Err(format!(
                "Money in and out is recorded only for investment, registered and property accounts; {} isn't one.",
                account.name
            ));
        }
        if !seen.contains(&m.account_id) {
            return Err(format!("Record {}'s balance in this check-in along with the money moved.", account.name));
        }
        if m.cents.0 <= 0 {
            return Err(format!("Amounts moved must be positive; the kind gives the direction ({}).", account.name));
        }
        if m.employer && m.kind != engine::MovementKind::Contribution {
            return Err("Only a contribution can be marked as made by an employer.".into());
        }
        if let Some(d) = m.date.filter(|d| *d > date) {
            return Err(format!("Money moved on {d} is after the check-in's date ({date}) ({}).", account.name));
        }
        if let Some(c) = m.counterpart_account_id {
            if m.employer {
                return Err("An employer contribution can't name another account.".into());
            }
            if c == m.account_id || !accounts.iter().any(|a| a.id == c) {
                return Err(format!("Transfer counterpart {c} isn't another account."));
            }
        }
    }
    if balances.is_empty() {
        return Err("A check-in needs at least one balance.".into());
    }
    Ok(())
}

#[derive(Deserialize, IntoParams)]
struct AsOf {
    /// Defaults to today.
    as_of: Option<NaiveDate>,
}

/// Net worth on a date, with each account at its latest balance on or before it.
#[utoipa::path(get, path = "/api/net-worth", params(AsOf), responses((status = 200, body = NetWorth)))]
async fn net_worth(State(s): State<AppState>, Query(q): Query<AsOf>) -> ApiResult<Json<NetWorth>> {
    let as_of = q.as_of.unwrap_or_else(|| chrono::Local::now().date_naive());
    let store = s.lock().unwrap();
    let balances = engine::balances_of(&store.check_ins()?);
    Ok(Json(engine::net_worth(&store.accounts()?, &balances, as_of)))
}

#[derive(Deserialize, IntoParams)]
struct Period {
    /// Defaults to the check-in before `to`.
    from: Option<NaiveDate>,
    /// Defaults to the latest check-in (today if there is none).
    to: Option<NaiveDate>,
}

/// Net worth change over a period, split into money put in and market growth.
#[utoipa::path(get, path = "/api/change", params(Period), responses((status = 200, body = ChangeReport)))]
async fn change(State(s): State<AppState>, Query(q): Query<Period>) -> ApiResult<Json<ChangeReport>> {
    let store = s.lock().unwrap();
    let check_ins = store.check_ins()?;
    let today = chrono::Local::now().date_naive();
    let to = q.to.unwrap_or_else(|| check_ins.iter().map(|c| c.date).filter(|d| *d <= today).max().unwrap_or(today));
    let from = q
        .from
        .unwrap_or_else(|| check_ins.iter().map(|c| c.date).filter(|d| *d < to).max().unwrap_or(to));
    if from > to {
        return Err(bad(format!("The period starts ({from}) after it ends ({to}).")));
    }
    Ok(Json(engine::change_report(&store.accounts()?, &check_ins, from, to)))
}

#[derive(Deserialize, IntoParams)]
struct HistoryQuery {
    /// Number of months, 1 to 120. Defaults to 12.
    months: Option<u32>,
    /// The last month ends here (month to date). Defaults to today.
    to: Option<NaiveDate>,
}

/// Month by month: net worth at each month end and where each month's change
/// came from. The last month runs to `to`.
#[utoipa::path(get, path = "/api/history", params(HistoryQuery), responses((status = 200, body = Vec<HistoryPoint>), (status = 400, body = ErrorBody)))]
async fn history(State(s): State<AppState>, Query(q): Query<HistoryQuery>) -> ApiResult<Json<Vec<HistoryPoint>>> {
    let months = q.months.unwrap_or(12);
    if !(1..=120).contains(&months) {
        return Err(bad("months must be between 1 and 120."));
    }
    let to = q.to.unwrap_or_else(|| chrono::Local::now().date_naive());
    // Month ends going back from `to`: the end of each earlier month, then `to`.
    let first_of_month = to.with_day(1).expect("day 1 exists");
    let mut ends: Vec<NaiveDate> = (1..=months)
        .map(|i| first_of_month - chrono::Months::new(i - 1) - chrono::Days::new(1))
        .collect();
    ends.reverse();
    if ends.last() != Some(&to) {
        ends.push(to);
    }
    let store = s.lock().unwrap();
    Ok(Json(engine::history(&store.accounts()?, &store.check_ins()?, &ends)))
}

#[derive(Deserialize, IntoParams)]
struct PaceQuery {
    /// Asset mix for the default return: conservative, balanced (default), growth, all_equity.
    mix: Option<engine::pace::AssetMix>,
    /// Overrides, in percent a year: return before fees, fees, inflation.
    return_pct: Option<rust_decimal::Decimal>,
    fees_pct: Option<rust_decimal::Decimal>,
    inflation_pct: Option<rust_decimal::Decimal>,
    /// Saved per month in today's dollars, in cents. Defaults to the 12-month average.
    monthly_savings: Option<Cents>,
    /// Years to project, 1 to 60. Defaults to 5.
    years: Option<u32>,
    /// Defaults to today.
    as_of: Option<NaiveDate>,
}

/// Savings pace: saved each month (measured from balances), the 12-month
/// average, and net worth projected at that pace in today's dollars, pre-tax.
#[utoipa::path(get, path = "/api/pace", params(PaceQuery), responses((status = 200, body = engine::pace::Pace), (status = 400, body = ErrorBody)))]
async fn pace(State(s): State<AppState>, Query(q): Query<PaceQuery>) -> ApiResult<Json<engine::pace::Pace>> {
    if q.years.is_some_and(|y| !(1..=60).contains(&y)) {
        return Err(bad("years must be between 1 and 60."));
    }
    let today = q.as_of.unwrap_or_else(|| chrono::Local::now().date_naive());
    let store = s.lock().unwrap();
    let (accounts, check_ins) = (store.accounts()?, store.check_ins()?);
    let last_check_in = check_ins.iter().map(|c| c.date).filter(|d| *d <= today).max();
    // Month ends over the last 24 months, then today.
    let first_of_month = today.with_day(1).expect("day 1 exists");
    let mut ends: Vec<NaiveDate> = (1..=25u32).map(|i| first_of_month - chrono::Months::new(i - 1) - chrono::Days::new(1)).collect();
    ends.reverse();
    ends.push(today);
    let history = engine::history(&accounts, &check_ins, &ends);
    let now = engine::net_worth(&accounts, &engine::balances_of(&check_ins), today);
    // Query values, then the saved assumptions, then the defaults.
    let saved = store.pace_assumptions()?;
    let o = engine::pace::Overrides {
        mix: q.mix.or(saved.mix),
        return_pct: q.return_pct.or(saved.return_pct),
        fees_pct: q.fees_pct.or(saved.fees_pct),
        inflation_pct: q.inflation_pct.or(saved.inflation_pct),
        monthly_savings: q.monthly_savings.or(saved.monthly_savings),
        years: q.years.or(saved.years),
        birth_year: store.profile()?.birth_year,
    };
    let past = investments_past(&accounts, &check_ins, today);
    let mut p = engine::pace::pace(&history, last_check_in, &now, past, &o);
    let room = engine::room::room(&accounts, &check_ins, &store.room_starts()?, &store.room_years()?, &store.profile()?, today);
    p.runway = engine::room::runway(&room, p.assumptions.monthly_savings);
    Ok(Json(p))
}

/// Investments at the first check-in, each month end since, and `until`, whose
/// balances are the last on or before it.
fn investments_past(accounts: &[Account], check_ins: &[CheckIn], until: NaiveDate) -> Vec<engine::pace::ProjectionPoint> {
    let Some(first) = check_ins.iter().map(|c| c.date).filter(|d| *d <= until).min() else { return vec![] };
    let mut ends = vec![first];
    let mut m = first.with_day(1).expect("day 1") + chrono::Months::new(1);
    while m - chrono::Days::new(1) < until {
        if m - chrono::Days::new(1) > first {
            ends.push(m - chrono::Days::new(1));
        }
        m = m + chrono::Months::new(1);
    }
    if until > first {
        ends.push(until);
    }
    engine::pace::past(&engine::history(accounts, check_ins, &ends), &engine::net_worth(accounts, &engine::balances_of(check_ins), first))
}

#[derive(Deserialize, IntoParams)]
struct MilestonesQuery {
    /// Leaves out later check-ins. Defaults to today.
    as_of: Option<NaiveDate>,
}

/// When each round amount invested was reached, and what it took. Null when
/// nothing was ever invested.
#[utoipa::path(get, path = "/api/milestones", params(MilestonesQuery), responses((status = 200, body = Option<engine::milestones::Milestones>)))]
async fn milestones(State(s): State<AppState>, Query(q): Query<MilestonesQuery>) -> ApiResult<Json<Option<engine::milestones::Milestones>>> {
    let today = q.as_of.unwrap_or_else(|| chrono::Local::now().date_naive());
    let store = s.lock().unwrap();
    let (accounts, check_ins) = (store.accounts()?, store.check_ins()?);
    let Some(last) = check_ins.iter().map(|c| c.date).filter(|d| *d <= today).max() else { return Ok(Json(None)) };
    // A check-in early in a month is usually the month before's end (see
    // engine::history), which reads it only when the last end is later.
    let early = last.day() <= 15;
    let mut points = investments_past(&accounts, &check_ins, if early { last + chrono::Days::new(1) } else { last });
    if early && points.len() > 1 {
        let n = points.len();
        if points[n - 1].investments == points[n - 2].investments {
            points.pop();
        } else {
            points[n - 1].date = last;
        }
    }
    Ok(Json(engine::milestones::milestones(&points)))
}

#[derive(Serialize, ToSchema)]
struct RoomEffect {
    pool: Pool,
    /// The room year it counts against.
    year: i32,
    /// Contributions in this check-in that use the pool's room.
    contributions: Cents,
    available_before: Cents,
    available_after: Cents,
}

/// Room before and after the new check-ins for each pool they contribute to,
/// and over-contribution flags for pools pushed past the limit (zero, or the
/// $2,000 allowance for the RRSP).
fn room_effects(store: &storage::Store, accounts: &[Account], before: &[CheckIn], after: &[CheckIn], date: NaiveDate) -> ApiResult<(Vec<Flag>, Vec<RoomEffect>)> {
    let (starts, past, profile) = (store.room_starts()?, store.room_years()?, store.profile()?);
    let b = engine::room::room(accounts, before, &starts, &past, &profile, date);
    let a = engine::room::room(accounts, after, &starts, &past, &profile, date);
    let pairs = [(Pool::Tfsa, &b.tfsa, &a.tfsa), (Pool::Rrsp, &b.rrsp, &a.rrsp), (Pool::Fhsa, &b.fhsa, &a.fhsa)];
    let mut flags = vec![];
    let mut effects = vec![];
    for (pool, before, after) in pairs {
        let (Some(before), Some(after)) = (before, after) else { continue };
        if after.contributions != before.contributions {
            effects.push(RoomEffect {
                pool,
                year: after.year,
                contributions: after.contributions - before.contributions,
                available_before: before.available,
                available_after: after.available,
            });
        }
        if after.available >= before.available || after.state == RoomState::Ok {
            continue;
        }
        let name = pool.as_str().to_uppercase();
        let short = Cents(-after.available.0);
        let message = match after.state {
            RoomState::Cushion => format!(
                "These contributions put you {short} over your {name} room for {}. That is within the $2,000 allowance, so no penalty tax yet, but it isn't deductible until new room arrives.",
                after.year
            ),
            _ if pool == Pool::Rrsp => format!(
                "These contributions put you {short} over your RRSP room for {}, past the $2,000 allowance. The excess over $2,000 is taxed at 1% a month until it is withdrawn or new room arrives.",
                after.year
            ),
            _ => format!(
                "These contributions put you {short} over your {name} room for {}. There is no allowance: the excess is taxed at 1% a month until it is withdrawn or new room arrives.",
                after.year
            ),
        };
        flags.push(Flag { code: FlagCode::OverContribution, account_id: None, message });
    }
    Ok((flags, effects))
}

#[derive(Serialize, ToSchema)]
struct Export {
    /// RFC 3339, local time.
    exported_at: String,
    /// The data file's format version (its schema version).
    format: usize,
    profile: Profile,
    accounts: Vec<Account>,
    check_ins: Vec<CheckIn>,
    imports: Vec<ImportBatch>,
    room_starts: Vec<RoomStart>,
    room_years: Vec<RoomYear>,
    loans: Vec<LoanEntry>,
    pace_assumptions: SavedAssumptions,
    categories: Vec<Category>,
    /// Newest first.
    expenses: Vec<Expense>,
    bills: Vec<engine::bills::Bill>,
    /// Newest first.
    pay: Vec<engine::pay::Pay>,
}

#[derive(Serialize, ToSchema)]
struct LoanEntry {
    account_id: i64,
    details: engine::loans::LoanDetails,
}

fn attachment(name: String, content_type: &'static str, body: Vec<u8>) -> Response {
    let disposition = format!("attachment; filename=\"{name}\"");
    ([(header::CONTENT_TYPE, content_type.to_owned()), (header::CONTENT_DISPOSITION, disposition)], body).into_response()
}

/// Everything recorded, as one JSON file.
#[utoipa::path(get, path = "/api/export", responses((status = 200, body = Export)))]
async fn export_json(State(s): State<AppState>) -> ApiResult<Response> {
    let store = s.lock().unwrap();
    let export = Export {
        exported_at: chrono::Local::now().to_rfc3339(),
        format: storage::FORMAT_VERSION,
        profile: store.profile()?,
        accounts: store.accounts()?,
        check_ins: store.check_ins()?,
        imports: store.imports()?,
        room_starts: store.room_starts()?,
        room_years: store.room_years()?,
        loans: store.loans()?.into_iter().map(|(account_id, details)| LoanEntry { account_id, details }).collect(),
        pace_assumptions: store.pace_assumptions()?,
        categories: store.categories()?,
        expenses: store.expenses(None, None, None)?,
        bills: store.bills()?,
        pay: store.pay()?,
    };
    let today = chrono::Local::now().date_naive();
    Ok(attachment(format!("snowbank-export-{today}.json"), "application/json", serde_json::to_vec_pretty(&export).expect("serializable")))
}

/// 123450 -> "1234.50", as the import layouts read it.
fn csv_amount(c: Cents) -> String {
    format!("{}{}.{:02}", if c.0 < 0 { "-" } else { "" }, c.0.abs() / 100, c.0.abs() % 100)
}

/// Every balance and amount of money moved, as CSV in the long import layout
/// (date, account, record, amount, counterpart; see docs/IMPORT.md).
#[utoipa::path(get, path = "/api/export/records.csv", responses((status = 200, description = "CSV file", content_type = "text/csv", body = String)))]
async fn export_csv(State(s): State<AppState>) -> ApiResult<Response> {
    let store = s.lock().unwrap();
    let accounts = store.accounts()?;
    let name = |id: i64| accounts.iter().find(|a| a.id == id).map(|a| a.name.clone()).unwrap_or_default();
    let mut w = csv::Writer::from_writer(vec![]);
    let row = |w: &mut csv::Writer<Vec<u8>>, r: [String; 6]| w.write_record(r).map_err(internal);
    row(&mut w, ["date", "account", "record", "amount", "counterpart", "moved_on"].map(String::from))?;
    for c in store.check_ins()? {
        for b in &c.balances {
            row(&mut w, [c.date.to_string(), name(b.account_id), "balance".into(), csv_amount(b.cents), String::new(), String::new()])?;
        }
        for m in &c.movements {
            let record = if m.employer { "employer_contribution" } else { m.kind.as_str() };
            let moved_on = m.date.map(|d| d.to_string()).unwrap_or_default();
            row(&mut w, [c.date.to_string(), name(m.account_id), record.into(), csv_amount(m.cents), m.counterpart_account_id.map(name).unwrap_or_default(), moved_on])?;
        }
    }
    let body = w.into_inner().map_err(internal)?;
    let today = chrono::Local::now().date_naive();
    Ok(attachment(format!("snowbank-records-{today}.csv"), "text/csv", body))
}

/// Loan accounts with details, and their projected payoff.
#[utoipa::path(get, path = "/api/loans", responses((status = 200, body = Vec<engine::loans::Payoff>)))]
async fn list_loans(State(s): State<AppState>) -> ApiResult<Json<Vec<engine::loans::Payoff>>> {
    let store = s.lock().unwrap();
    let check_ins = store.check_ins()?;
    Ok(Json(store.loans()?.iter().filter_map(|(id, d)| engine::loans::payoff(*id, d, &check_ins)).collect()))
}

/// Sets a loan account's details: rate, payment, frequency and compounding
/// (semi-annual for fixed-rate mortgages in Canada, monthly otherwise).
#[utoipa::path(put, path = "/api/accounts/{id}/loan", request_body = engine::loans::LoanDetails, responses(
    (status = 200, body = engine::loans::LoanDetails), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody)))]
async fn set_loan(
    State(s): State<AppState>,
    Path(id): Path<i64>,
    body: Result<Json<engine::loans::LoanDetails>, JsonRejection>,
) -> ApiResult<Json<engine::loans::LoanDetails>> {
    let Json(d) = body?;
    let store = s.lock().unwrap();
    let Some(account) = store.accounts()?.into_iter().find(|a| a.id == id) else {
        return Err(not_found(format!("No account with id {id}.")));
    };
    if account.kind != AccountKind::Loan {
        return Err(bad(format!("{} isn't a loan.", account.name)));
    }
    if d.rate_pct < rust_decimal::Decimal::ZERO || d.rate_pct > rust_decimal::Decimal::ONE_HUNDRED {
        return Err(bad("The interest rate must be between 0 and 100 percent."));
    }
    if d.payment.0 <= 0 {
        return Err(bad("The payment must be more than zero."));
    }
    store.set_loan(id, &d)?;
    Ok(Json(d))
}

/// The savings pace assumptions the user edited; null means the default.
#[utoipa::path(get, path = "/api/pace/assumptions", responses((status = 200, body = SavedAssumptions)))]
async fn get_pace_assumptions(State(s): State<AppState>) -> ApiResult<Json<SavedAssumptions>> {
    Ok(Json(s.lock().unwrap().pace_assumptions()?))
}

/// Replaces the saved savings pace assumptions. `/api/pace` uses them in
/// place of the defaults. Send nulls to go back to the defaults.
#[utoipa::path(put, path = "/api/pace/assumptions", request_body = SavedAssumptions, responses((status = 200, body = SavedAssumptions), (status = 400, body = ErrorBody)))]
async fn put_pace_assumptions(State(s): State<AppState>, body: Result<Json<SavedAssumptions>, JsonRejection>) -> ApiResult<Json<SavedAssumptions>> {
    let Json(a) = body?;
    let in_range = |d: Option<rust_decimal::Decimal>, lo: i64, hi: i64| d.is_none_or(|d| d >= lo.into() && d <= hi.into());
    if !in_range(a.return_pct, -20, 30) || !in_range(a.inflation_pct, -5, 20) || !in_range(a.fees_pct, 0, 5) {
        return Err(bad("Return must be between -20% and 30%, inflation between -5% and 20%, and fees between 0% and 5%."));
    }
    if a.years.is_some_and(|y| !(1..=60).contains(&y)) {
        return Err(bad("The projection runs 1 to 60 years."));
    }
    s.lock().unwrap().set_pace_assumptions(&a)?;
    Ok(Json(a))
}

/// The user's profile.
#[utoipa::path(get, path = "/api/profile", responses((status = 200, body = Profile)))]
async fn get_profile(State(s): State<AppState>) -> ApiResult<Json<Profile>> {
    Ok(Json(s.lock().unwrap().profile()?))
}

/// Replaces the profile.
#[utoipa::path(put, path = "/api/profile", request_body = Profile, responses((status = 200, body = Profile), (status = 400, body = ErrorBody)))]
async fn put_profile(State(s): State<AppState>, body: Result<Json<Profile>, JsonRejection>) -> ApiResult<Json<Profile>> {
    let Json(mut p) = body?;
    p.province = p.province.trim().to_uppercase();
    const PROVINCES: [&str; 13] = ["AB", "BC", "MB", "NB", "NL", "NS", "NT", "NU", "ON", "PE", "QC", "SK", "YT"];
    if !PROVINCES.contains(&p.province.as_str()) {
        return Err(bad(format!("“{}” is not a province or territory code (e.g. QC, ON).", p.province)));
    }
    let this_year = chrono::Local::now().year();
    if p.birth_year.is_some_and(|y| !(1900..=this_year).contains(&y)) {
        return Err(bad("Birth year must be a year in the past."));
    }
    if p.first_fhsa_year.is_some_and(|y| !(2023..=this_year).contains(&y)) {
        return Err(bad(format!("FHSAs exist from 2023; the first FHSA year must be between 2023 and {this_year}.")));
    }
    p.earned_income.sort_by_key(|e| e.year);
    p.earned_income.dedup_by_key(|e| e.year);
    if p.earned_income.iter().any(|e| e.cents.0 < 0 || !(1991..=this_year).contains(&e.year)) {
        return Err(bad(format!("Earned income must be zero or more, for a year between 1991 and {this_year}.")));
    }
    s.lock().unwrap().set_profile(&p)?;
    Ok(Json(p))
}

/// Contribution room for each pool with a starting point, as statements that add up.
#[utoipa::path(get, path = "/api/room", params(AsOf), responses((status = 200, body = RoomReport)))]
async fn room_report(State(s): State<AppState>, Query(q): Query<AsOf>) -> ApiResult<Json<RoomReport>> {
    let as_of = q.as_of.unwrap_or_else(|| chrono::Local::now().date_naive());
    let store = s.lock().unwrap();
    let profile = store.profile()?;
    Ok(Json(engine::room::room(&store.accounts()?, &store.check_ins()?, &store.room_starts()?, &store.room_years()?, &profile, as_of)))
}

/// Room starting points, oldest first.
#[utoipa::path(get, path = "/api/room-starts", responses((status = 200, body = Vec<RoomStart>)))]
async fn list_room_starts(State(s): State<AppState>) -> ApiResult<Json<Vec<RoomStart>>> {
    Ok(Json(s.lock().unwrap().room_starts()?))
}

#[derive(Serialize, ToSchema)]
struct RoomStartResult {
    start: RoomStart,
    /// What Snowbank had projected for the same figure, before this starting
    /// point, and the difference (entered - projected). Null when there was no projection.
    projected: Option<Cents>,
    difference: Option<Cents>,
}

/// Adds a starting point: a pool's room on 1 January of a year. The latest
/// per pool is the one used; later years are worked out from it.
#[utoipa::path(post, path = "/api/room-starts", request_body = RoomStart, responses((status = 201, body = RoomStartResult), (status = 400, body = ErrorBody)))]
async fn add_room_start(State(s): State<AppState>, body: Result<Json<RoomStart>, JsonRejection>) -> ApiResult<(StatusCode, Json<RoomStartResult>)> {
    let Json(mut start) = body?;
    let this_year = chrono::Local::now().year();
    let first = match start.pool {
        Pool::Tfsa => 2009,
        Pool::Rrsp => 1991,
        Pool::Fhsa => 2023,
    };
    if !(first..=this_year + 1).contains(&start.year) {
        return Err(bad(format!("The year must be between {first} and {}.", this_year + 1)));
    }
    let negative = [start.room, start.unused, start.lifetime_before, start.unrecorded_contributions, start.unrecorded_withdrawals];
    if negative.iter().any(|c| c.0 < 0) {
        return Err(bad("Amounts must be zero or more."));
    }
    let store = s.lock().unwrap();
    let (accounts, check_ins, starts, profile) = (store.accounts()?, store.check_ins()?, store.room_starts()?, store.profile()?);
    // What the current projection says for the same figure, to show the difference.
    let jan1 = NaiveDate::from_ymd_opt(start.year, 1, 1).expect("valid");
    let before = engine::room::room(&accounts, &check_ins, &starts, &[], &profile, jan1);
    let projected = match start.pool {
        Pool::Tfsa => before.tfsa.and_then(|t| t.years.iter().find(|y| y.year == start.year).map(|y| y.room)),
        Pool::Fhsa => before.fhsa.and_then(|t| t.years.iter().find(|y| y.year == start.year).map(|y| y.room)),
        Pool::Rrsp => before.rrsp.and_then(|t| t.years.iter().find(|y| y.year == start.year).map(|y| y.room)),
    };
    let today = chrono::Local::now().date_naive();
    start.id = store.add_room_start(&start, today)?;
    start.entered_on = Some(today);
    let difference = projected.map(|p| start.room - p);
    Ok((StatusCode::CREATED, Json(RoomStartResult { start, projected, difference })))
}

/// Deletes a starting point.
#[utoipa::path(delete, path = "/api/room-starts/{id}", responses((status = 204, description = "Deleted"), (status = 404, body = ErrorBody)))]
async fn delete_room_start(State(s): State<AppState>, Path(id): Path<i64>) -> ApiResult<StatusCode> {
    if s.lock().unwrap().delete_room_start(id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(not_found(format!("No room starting point with id {id}.")))
    }
}

#[derive(Deserialize, ToSchema)]
struct DataFolder {
    /// An absolute path, or one starting with "~/". Created if it doesn't exist.
    path: String,
}

/// Switches to another data folder (new or existing) and remembers it for
/// the next start. The old folder is closed; nothing is moved or copied.
#[utoipa::path(put, path = "/api/data-folder", request_body = DataFolder, responses((status = 200, body = Status), (status = 400, body = ErrorBody)))]
async fn set_data_folder(State(s): State<AppState>, body: Result<Json<DataFolder>, JsonRejection>) -> ApiResult<Json<Status>> {
    let Json(body) = body?;
    let path = settings::expand(body.path.trim());
    if !path.is_absolute() {
        return Err(bad("Give the folder as a full path, like ~/Documents/Snowbank or /home/you/Snowbank."));
    }
    {
        let mut store = s.lock().unwrap();
        if store.data_dir != path {
            let new = Store::open(&path, &settings::backups_dir(&path)).map_err(bad)?;
            *store = new;
        }
        if !settings::data_dir_from_env() {
            settings::save_data_dir(&path).map_err(|e| bad(format!("The folder is open, but it couldn't be remembered for next time: {e}")))?;
        }
    }
    Ok(status(State(s)).await)
}

#[derive(Serialize, ToSchema)]
struct Status {
    /// Problems the user should know about, such as a synced data folder.
    warnings: Vec<String>,
    /// The data folder, with "~" for the home folder.
    data_folder: String,
    backups_folder: String,
    /// False when SNOWBANK_DATA sets the folder: a folder chosen in the app
    /// then lasts only until the server restarts.
    folder_choice_saved: bool,
    /// When the newest backup was taken; null if there is none yet.
    last_backup: Option<chrono::DateTime<chrono::Local>>,
}

/// Server status.
#[utoipa::path(get, path = "/api/status", responses((status = 200, body = Status)))]
async fn status(State(s): State<AppState>) -> Json<Status> {
    let store = s.lock().unwrap();
    Json(Status {
        warnings: store.sync_warning.iter().cloned().collect(),
        data_folder: settings::display(&store.data_dir),
        backups_folder: settings::display(&store.backups_dir),
        folder_choice_saved: !settings::data_dir_from_env(),
        last_backup: store.last_backup(),
    })
}

#[derive(rust_embed::Embed)]
#[folder = "../../ui/dist"]
#[allow_missing = true]
struct Ui;

/// Serves the built UI; unknown paths get index.html.
async fn ui(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let (file, path) = match Ui::get(path) {
        Some(f) if !path.is_empty() => (f, path),
        _ => match Ui::get("index.html") {
            Some(f) => (f, "index.html"),
            None => {
                return (StatusCode::NOT_FOUND, "UI not built: run `npm run build` in ui/.")
                    .into_response();
            }
        },
    };
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    ([(header::CONTENT_TYPE, mime.as_ref())], file.data).into_response()
}
