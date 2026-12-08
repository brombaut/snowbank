//! JSON API and the embedded web UI.

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::NaiveDate;
use engine::{Account, AccountKind, Cents, NetWorth};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use storage::Store;

// ponytail: one global lock around the database; fine for a single user.
pub type AppState = Arc<Mutex<Store>>;

pub fn app(store: Store) -> Router {
    Router::new()
        .route("/api/accounts", get(list_accounts).post(add_account))
        .route("/api/check-ins", post(add_check_in))
        .route("/api/net-worth", get(net_worth))
        .route("/api/{*rest}", get(api_not_found).post(api_not_found))
        .fallback(get(ui))
        .with_state(Arc::new(Mutex::new(store)))
}

/// An error with a message in the user's terms.
pub struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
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

async fn list_accounts(State(s): State<AppState>) -> ApiResult<Json<Vec<Account>>> {
    Ok(Json(s.lock().unwrap().accounts()?))
}

#[derive(Deserialize)]
struct NewAccount {
    name: String,
    kind: AccountKind,
}

async fn add_account(
    State(s): State<AppState>,
    body: Result<Json<NewAccount>, JsonRejection>,
) -> ApiResult<(StatusCode, Json<Account>)> {
    let Json(body) = body?;
    let name = body.name.trim();
    if name.is_empty() {
        return Err(bad("Account name can't be empty."));
    }
    let account = s.lock().unwrap().add_account(name, body.kind)?;
    Ok((StatusCode::CREATED, Json(account)))
}

#[derive(Deserialize)]
struct NewCheckIn {
    date: NaiveDate,
    balances: Vec<NewBalance>,
}

#[derive(Deserialize)]
struct NewBalance {
    account_id: i64,
    cents: Cents,
}

async fn add_check_in(
    State(s): State<AppState>,
    body: Result<Json<NewCheckIn>, JsonRejection>,
) -> ApiResult<(StatusCode, Json<serde_json::Value>)> {
    let Json(body) = body?;
    if body.balances.is_empty() {
        return Err(bad("A check-in needs at least one balance."));
    }
    let mut store = s.lock().unwrap();
    let known: HashSet<i64> = store.accounts()?.iter().map(|a| a.id).collect();
    let mut seen = HashSet::new();
    for b in &body.balances {
        if !known.contains(&b.account_id) {
            return Err(bad(format!("No account with id {}.", b.account_id)));
        }
        if !seen.insert(b.account_id) {
            return Err(bad(format!(
                "Account {} appears twice in this check-in.",
                b.account_id
            )));
        }
    }
    let pairs: Vec<(i64, Cents)> = body.balances.iter().map(|b| (b.account_id, b.cents)).collect();
    let id = store.add_check_in(body.date, &pairs)?;
    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

#[derive(Deserialize)]
struct AsOf {
    as_of: Option<NaiveDate>,
}

async fn net_worth(State(s): State<AppState>, Query(q): Query<AsOf>) -> ApiResult<Json<NetWorth>> {
    let as_of = q.as_of.unwrap_or_else(|| chrono::Local::now().date_naive());
    let store = s.lock().unwrap();
    Ok(Json(engine::net_worth(&store.accounts()?, &store.balances()?, as_of)))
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
