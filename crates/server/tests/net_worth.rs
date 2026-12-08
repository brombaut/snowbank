//! Scenario: first run, accounts, a full then a partial check-in, net worth
//! over time, then a restart. All data is synthetic.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use storage::Store;
use tower::ServiceExt;

fn temp_dir() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("snowbank-test-{nanos}"))
}

fn open(dir: &Path) -> Result<Store, String> {
    Store::open(&dir.join("data"), &dir.join("backups"))
}

async fn call(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(body.map_or(Body::empty(), |b| Body::from(b.to_string())))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

fn cents(nw: &Value, field: &str) -> i64 {
    nw[field]["cents"].as_i64().unwrap()
}

#[tokio::test]
async fn net_worth_from_partial_check_ins() {
    let dir = temp_dir();
    let app = server::app(open(&dir).unwrap());

    // First run: nothing recorded yet.
    let (s, nw) = call(&app, "GET", "/api/net-worth?as_of=2026-01-31", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(cents(&nw, "net_worth"), 0);
    let (_, st) = call(&app, "GET", "/api/status", None).await;
    assert_eq!(st["warnings"], json!([]));

    let mut ids = vec![];
    for (name, kind) in [("TFSA", "tfsa"), ("Chequing", "cash"), ("Visa", "credit_card")] {
        let (s, a) = call(&app, "POST", "/api/accounts", Some(json!({"name": name, "kind": kind}))).await;
        assert_eq!(s, StatusCode::CREATED);
        ids.push(a["id"].as_i64().unwrap());
    }
    let (tfsa, chq, visa) = (ids[0], ids[1], ids[2]);

    // Full check-in on Jan 31.
    let (s, _) = call(&app, "POST", "/api/check-ins", Some(json!({
        "date": "2026-01-31",
        "balances": [
            {"account_id": tfsa, "cents": 10_000_00},
            {"account_id": chq,  "cents": 2_500_50},
            {"account_id": visa, "cents": 800_25},
        ]
    }))).await;
    assert_eq!(s, StatusCode::CREATED);

    // Preview the Feb 28 check-in: same figures as saving, nothing stored.
    let feb = json!({
        "date": "2026-02-28",
        "balances": [{"account_id": tfsa, "cents": 10_750_00}]
    });
    let (s, p) = call(&app, "POST", "/api/check-ins?preview=true", Some(feb.clone())).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(p["saved"], false);
    assert_eq!(cents(&p["before"], "net_worth"), 11_700_25);
    assert_eq!(cents(&p["after"], "net_worth"), 12_450_25);
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2026-02-28", None).await;
    assert_eq!(cents(&nw, "net_worth"), 11_700_25);

    // Partial check-in on Feb 28: only the TFSA changed.
    let (s, _) = call(&app, "POST", "/api/check-ins", Some(json!({
        "date": "2026-02-28",
        "balances": [{"account_id": tfsa, "cents": 10_750_00}]
    }))).await;
    assert_eq!(s, StatusCode::CREATED);

    // Jan 31: 10,000.00 + 2,500.50 - 800.25 = 11,700.25
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2026-01-31", None).await;
    assert_eq!(cents(&nw, "assets"), 12_500_50);
    assert_eq!(cents(&nw, "liabilities"), 800_25);
    assert_eq!(cents(&nw, "net_worth"), 11_700_25);

    // Feb 28: TFSA 10,750.00, others carried from Jan 31: 12,450.25
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2026-02-28", None).await;
    assert_eq!(cents(&nw, "net_worth"), 12_450_25);
    let chq_line = &nw["accounts"][1];
    assert_eq!(chq_line["balance"]["as_of"], "2026-01-31");
    assert_eq!(chq_line["balance"]["provenance"], "recorded");

    // Before any check-in: accounts exist but have no balance.
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2025-12-31", None).await;
    assert_eq!(cents(&nw, "net_worth"), 0);
    assert!(nw["accounts"][0]["balance"].is_null());

    // Readable errors.
    let (s, e) = call(&app, "POST", "/api/check-ins", Some(json!({
        "date": "2026-03-31", "balances": [{"account_id": 999, "cents": 1}]
    }))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(e["error"], "No account with id 999.");

    // A second server can't open the same folder while the first holds it.
    assert!(open(&dir).err().unwrap().contains("already open"));

    // Restart: data persists and a backup is taken on start.
    drop(app);
    let app = server::app(open(&dir).unwrap());
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2026-02-28", None).await;
    assert_eq!(cents(&nw, "net_worth"), 12_450_25);
    assert_eq!(std::fs::read_dir(dir.join("backups")).unwrap().count(), 1);

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn warns_when_data_folder_is_synced() {
    let dir = temp_dir();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(".stfolder"), "").unwrap(); // Syncthing marker
    let app = server::app(open(&dir).unwrap());
    let (_, st) = call(&app, "GET", "/api/status", None).await;
    assert!(st["warnings"][0].as_str().unwrap().contains("synced folder"));

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
