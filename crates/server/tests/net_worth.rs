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
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("snowbank-test-{}-{nanos}-{n}", std::process::id()))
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

async fn add_account(app: &Router, body: Value) -> i64 {
    let (s, a) = call(app, "POST", "/api/accounts", Some(body)).await;
    assert_eq!(s, StatusCode::CREATED, "{a}");
    a["id"].as_i64().unwrap()
}

#[tokio::test]
async fn movements_shares_and_flags() {
    let dir = temp_dir();
    let app = server::app(open(&dir).unwrap());
    let tfsa = add_account(&app, json!({"name": "TFSA", "kind": "tfsa"})).await;
    let joint = add_account(&app, json!({"name": "Joint", "kind": "non_registered", "share_pct": 50})).await;
    let chq = add_account(&app, json!({"name": "Chequing", "kind": "cash"})).await;

    let (s, r) = call(&app, "POST", "/api/check-ins", Some(json!({
        "date": "2026-01-31",
        "balances": [
            {"account_id": tfsa,  "cents": 10_000_00},
            {"account_id": joint, "cents": 20_000_01},
            {"account_id": chq,   "cents": 3_000_00},
        ]
    }))).await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(r["flags"], json!([]));
    // Joint counts half: 10,000.005 rounds to 10,000.01.
    // 10,000.00 + 10,000.01 + 3,000.00 = 23,000.01
    assert_eq!(cents(&r["after"], "net_worth"), 23_000_01);
    assert_eq!(r["after"]["accounts"][1]["balance"]["cents"], 20_000_01);
    assert_eq!(r["after"]["accounts"][1]["counted"]["cents"], 10_000_01);

    // Preview Feb 28. TFSA: +6,100.00, of which 6,000.00 contributed (no flag).
    // Joint: +10,000.00 with nothing moved (flag). Chequing: cash, no flag.
    let (_, r) = call(&app, "POST", "/api/check-ins?preview=true", Some(json!({
        "date": "2026-02-28",
        "balances": [
            {"account_id": tfsa,  "cents": 16_100_00},
            {"account_id": joint, "cents": 30_000_01},
            {"account_id": chq,   "cents": 9_000_00},
        ],
        "movements": [{"account_id": tfsa, "kind": "contribution", "cents": 6_000_00}]
    }))).await;
    let flags = r["flags"].as_array().unwrap();
    assert_eq!(flags.len(), 1, "{flags:?}");
    assert_eq!(flags[0]["code"], "large_change");
    assert_eq!(flags[0]["account_id"], joint);
    assert_eq!(
        flags[0]["message"],
        "Joint went from $20,000.01 to $30,000.01 with no money in or out recorded. Check the balance, or record the contribution or withdrawal."
    );

    // Save only the TFSA part.
    let (s, r) = call(&app, "POST", "/api/check-ins", Some(json!({
        "date": "2026-02-28",
        "balances": [{"account_id": tfsa, "cents": 16_100_00}],
        "movements": [{"account_id": tfsa, "kind": "contribution", "cents": 6_000_00}]
    }))).await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(r["flags"], json!([]));

    // A second balance for an account on the same date is flagged, not refused.
    // Chequing has none on Feb 28, so only the TFSA is flagged.
    let (_, r) = call(&app, "POST", "/api/check-ins?preview=true", Some(json!({
        "date": "2026-02-28",
        "balances": [{"account_id": tfsa, "cents": 16_200_00}, {"account_id": chq, "cents": 3_100_00}]
    }))).await;
    assert_eq!(r["flags"], json!([{
        "code": "duplicate_date",
        "account_id": tfsa,
        "message": "TFSA already has a balance on 2026-02-28 ($16,100.00). Both are kept; this one counts."
    }]));

    // Refused, with the reason.
    let refused = [
        (json!({"date": "2026-03-31", "balances": [{"account_id": chq, "cents": 1}],
                "movements": [{"account_id": chq, "kind": "contribution", "cents": 1}]}),
         "Money in and out is recorded only for investment and registered accounts; Chequing isn't one."),
        (json!({"date": "2026-03-31", "balances": [{"account_id": chq, "cents": 1}],
                "movements": [{"account_id": tfsa, "kind": "contribution", "cents": 1}]}),
         "Record TFSA's balance in this check-in along with the money moved."),
        (json!({"date": "2026-03-31", "balances": [{"account_id": tfsa, "cents": 1}],
                "movements": [{"account_id": tfsa, "kind": "withdrawal", "cents": -5}]}),
         "Amounts moved must be positive; the kind gives the direction (TFSA)."),
        (json!({"date": "2026-03-31", "balances": [{"account_id": tfsa, "cents": 1}],
                "movements": [{"account_id": tfsa, "kind": "contribution", "cents": 5, "counterpart_account_id": joint}]}),
         "Only a transfer can name another account."),
    ];
    for (body, msg) in refused {
        let (s, e) = call(&app, "POST", "/api/check-ins", Some(body)).await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
        assert_eq!(e["error"], msg);
    }
    let (s, e) = call(&app, "POST", "/api/accounts", Some(json!({"name": "X", "kind": "cash", "share_pct": 0}))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(e["error"], "Ownership share must be between 1 and 100 percent.");

    // Mar 31: the TFSA moves to another institution by direct transfer. No flags.
    let tfsa2 = add_account(&app, json!({"name": "TFSA (new bank)", "kind": "tfsa"})).await;
    let (s, r) = call(&app, "POST", "/api/check-ins", Some(json!({
        "date": "2026-03-31",
        "balances": [{"account_id": tfsa, "cents": 0}, {"account_id": tfsa2, "cents": 16_100_00}],
        "movements": [
            {"account_id": tfsa,  "kind": "transfer_out", "cents": 16_100_00, "counterpart_account_id": tfsa2},
            {"account_id": tfsa2, "kind": "transfer_in",  "cents": 16_100_00, "counterpart_account_id": tfsa},
        ]
    }))).await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(r["flags"], json!([]));
    // 0 + 10,000.01 (joint half) + 3,000.00 + 16,100.00 = 29,100.01
    assert_eq!(cents(&r["after"], "net_worth"), 29_100_01);

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn upgrades_a_format_1_data_file() {
    let dir = temp_dir();
    std::fs::create_dir_all(dir.join("data")).unwrap();
    {
        let db = rusqlite::Connection::open(dir.join("data").join(storage::DB_FILE)).unwrap();
        db.execute_batch(include_str!("../../storage/migrations/0001_init.sql")).unwrap();
        db.execute_batch(
            "PRAGMA user_version = 1;
             INSERT INTO accounts (id, name, kind) VALUES (1, 'RRSP', 'rrsp');
             INSERT INTO check_ins (id, date) VALUES (1, '2026-01-31');
             INSERT INTO balances VALUES (1, 1, 5000000);",
        )
        .unwrap();
    }

    let app = server::app(open(&dir).unwrap());
    let (_, accounts) = call(&app, "GET", "/api/accounts", None).await;
    assert_eq!(accounts, json!([{"id": 1, "name": "RRSP", "kind": "rrsp", "share_pct": 100}]));
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2026-01-31", None).await;
    assert_eq!(cents(&nw, "net_worth"), 50_000_00);
    // Backed up before migrating.
    assert_eq!(std::fs::read_dir(dir.join("backups")).unwrap().count(), 1);

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
