//! JSON API and the embedded web UI.

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::NaiveDate;
use engine::{Account, AccountKind, Cents, Flag, Movement, NetWorth};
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
        .route("/api/check-ins", post(add_check_in))
        .route("/api/net-worth", get(net_worth))
        .route("/api/status", get(status))
        .route("/api/openapi.json", get(|| async { Json(ApiDoc::openapi()) }))
        .route("/api/{*rest}", get(api_not_found).post(api_not_found))
        .fallback(get(ui))
        .with_state(Arc::new(Mutex::new(store)))
}

#[derive(OpenApi)]
#[openapi(
    info(title = "Snowbank API", description = "Local API of a Snowbank server. Amounts are integer cents; dates are YYYY-MM-DD."),
    paths(list_accounts, add_account, add_check_in, net_worth, status)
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
    let account = s.lock().unwrap().add_account(name, body.kind, body.share_pct)?;
    Ok((StatusCode::CREATED, Json(account)))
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
#[derive(Deserialize, ToSchema)]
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
    if body.balances.is_empty() {
        return Err(bad("A check-in needs at least one balance."));
    }
    let mut store = s.lock().unwrap();
    let accounts = store.accounts()?;
    let mut seen = HashSet::new();
    for b in &body.balances {
        if !accounts.iter().any(|a| a.id == b.account_id) {
            return Err(bad(format!("No account with id {}.", b.account_id)));
        }
        if !seen.insert(b.account_id) {
            return Err(bad(format!(
                "Account {} appears twice in this check-in.",
                b.account_id
            )));
        }
    }
    for m in &body.movements {
        let Some(account) = accounts.iter().find(|a| a.id == m.account_id) else {
            return Err(bad(format!("No account with id {}.", m.account_id)));
        };
        if !account.kind.tracks_movements() {
            return Err(bad(format!(
                "Money in and out is recorded only for investment and registered accounts; {} isn't one.",
                account.name
            )));
        }
        if !seen.contains(&m.account_id) {
            return Err(bad(format!(
                "Record {}'s balance in this check-in along with the money moved.",
                account.name
            )));
        }
        if m.cents.0 <= 0 {
            return Err(bad(format!(
                "Amounts moved must be positive; the kind gives the direction ({}).",
                account.name
            )));
        }
        if let Some(c) = m.counterpart_account_id {
            if !m.kind.is_transfer() {
                return Err(bad("Only a transfer can name another account."));
            }
            if c == m.account_id || !accounts.iter().any(|a| a.id == c) {
                return Err(bad(format!("Transfer counterpart {c} isn't another account.")));
            }
        }
    }

    let pairs: Vec<(i64, Cents)> = body.balances.iter().map(|b| (b.account_id, b.cents)).collect();
    let mut balances = store.balances()?;
    let flags = engine::check_in_flags(&accounts, &balances, body.date, &pairs, &body.movements);
    let before = engine::net_worth(&accounts, &balances, body.date);
    // Appended last, so the new balances win over any on the same date.
    balances.extend(body.balances.iter().map(|b| engine::Balance {
        account_id: b.account_id,
        date: body.date,
        cents: b.cents,
    }));
    let after = engine::net_worth(&accounts, &balances, body.date);

    let mut res = CheckInResult { saved: false, id: None, flags, before, after };
    if q.preview {
        return Ok((StatusCode::OK, Json(res)));
    }
    res.id = Some(store.add_check_in(body.date, &pairs, &body.movements)?);
    res.saved = true;
    Ok((StatusCode::CREATED, Json(res)))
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
    Ok(Json(engine::net_worth(&store.accounts()?, &store.balances()?, as_of)))
}

#[derive(Serialize, ToSchema)]
struct Status {
    /// Problems the user should know about, such as a synced data folder.
    warnings: Vec<String>,
}

/// Server status.
#[utoipa::path(get, path = "/api/status", responses((status = 200, body = Status)))]
async fn status(State(s): State<AppState>) -> Json<Status> {
    let warnings = s.lock().unwrap().sync_warning.iter().cloned().collect();
    Json(Status { warnings })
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
