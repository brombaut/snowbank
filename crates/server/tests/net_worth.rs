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

    // Restart: data persists. Backups: one before the day's first change, one on start.
    drop(app);
    let app = server::app(open(&dir).unwrap());
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2026-02-28", None).await;
    assert_eq!(cents(&nw, "net_worth"), 12_450_25);
    assert_eq!(std::fs::read_dir(dir.join("backups")).unwrap().count(), 2);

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
         "Money in and out is recorded only for investment, registered and property accounts; Chequing isn't one."),
        (json!({"date": "2026-03-31", "balances": [{"account_id": chq, "cents": 1}],
                "movements": [{"account_id": tfsa, "kind": "contribution", "cents": 1}]}),
         "Record TFSA's balance in this check-in along with the money moved."),
        (json!({"date": "2026-03-31", "balances": [{"account_id": tfsa, "cents": 1}],
                "movements": [{"account_id": tfsa, "kind": "withdrawal", "cents": -5}]}),
         "Amounts moved must be positive; the kind gives the direction (TFSA)."),
        (json!({"date": "2026-03-31", "balances": [{"account_id": tfsa, "cents": 1}],
                "movements": [{"account_id": tfsa, "kind": "contribution", "cents": 5, "date": "2026-04-02"}]}),
         "Money moved on 2026-04-02 is after the check-in's date (2026-03-31) (TFSA)."),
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

    // An opening balance given with a new account joins the check-in already on its date.
    let (_, before) = call(&app, "GET", "/api/check-ins", None).await;
    let savings = add_account(&app, json!({"name": "Savings", "kind": "cash", "balance": 500_00, "as_of": "2026-03-31"})).await;
    let (_, after) = call(&app, "GET", "/api/check-ins", None).await;
    assert_eq!(after.as_array().unwrap().len(), before.as_array().unwrap().len());
    let march = after.as_array().unwrap().last().unwrap();
    assert!(march["balances"].as_array().unwrap().iter().any(|b| b["account_id"] == savings && b["cents"] == 500_00));
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2026-03-31", None).await;
    assert_eq!(cents(&nw, "net_worth"), 29_600_01);

    // Fixing mistakes: rename and change share; list and delete a check-in.
    // Accounts take unused colours in turn; one can be changed.
    let (_, list) = call(&app, "GET", "/api/accounts", None).await;
    let colours: Vec<_> = list.as_array().unwrap().iter().map(|a| a["colour"].as_str().unwrap()).collect();
    assert_eq!(colours, ["blue-3", "green-3", "orange-3", "purple-3", "teal-3"]);
    let (s, a) = call(&app, "PATCH", &format!("/api/accounts/{joint}"), Some(json!({"share_pct": 100, "colour": "pink-1"}))).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(a["name"], "Joint");
    assert_eq!(a["share_pct"], 100);
    assert_eq!(a["colour"], "pink-1");
    let (s, _) = call(&app, "PATCH", &format!("/api/accounts/{joint}"), Some(json!({"colour": "neon"}))).await;
    assert!(s.is_client_error());
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2026-03-31", None).await;
    // Joint now counts in full: 29,600.01 - 10,000.01 + 20,000.01 = 39,600.01
    assert_eq!(cents(&nw, "net_worth"), 39_600_01);

    let (_, list) = call(&app, "GET", "/api/check-ins", None).await;
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 3);
    let march = &list[2];
    assert_eq!(march["date"], "2026-03-31");
    assert_eq!(march["movements"].as_array().unwrap().len(), 2);
    assert_eq!(march["balances"].as_array().unwrap().len(), 3); // TFSA, new TFSA, Savings
    let (s, _) = call(&app, "DELETE", &format!("/api/check-ins/{}", march["id"]), None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    // Without March, the old TFSA is back at 16,100.00 and the new TFSA and
    // Savings have nothing: 16,100.00 + 20,000.01 + 3,000.00 = 39,100.01
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2026-03-31", None).await;
    assert_eq!(cents(&nw, "net_worth"), 39_100_01);
    assert!(nw["accounts"][3]["balance"].is_null());
    let (s, e) = call(&app, "DELETE", "/api/check-ins/999", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(e["error"], "No check-in with id 999.");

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
    assert_eq!(accounts, json!([{"id": 1, "name": "RRSP", "kind": "rrsp", "share_pct": 100, "colour": "teal-3"}]));
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2026-01-31", None).await;
    assert_eq!(cents(&nw, "net_worth"), 50_000_00);
    // Backed up before migrating.
    assert_eq!(std::fs::read_dir(dir.join("backups")).unwrap().count(), 1);

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn contributions_vs_growth() {
    let dir = temp_dir();
    let app = server::app(open(&dir).unwrap());
    let tfsa = add_account(&app, json!({"name": "TFSA", "kind": "tfsa"})).await;
    let old = add_account(&app, json!({"name": "TFSA old bank", "kind": "tfsa"})).await;
    let chq = add_account(&app, json!({"name": "Chequing joint", "kind": "cash", "share_pct": 50})).await;
    let visa = add_account(&app, json!({"name": "Visa", "kind": "credit_card"})).await;

    // Jan 31: 10,000.00 + 5,000.00 + 2,000.00 (half of 4,000.00) - 500.00 = 16,500.00
    let (_, r) = call(&app, "POST", "/api/check-ins", Some(json!({
        "date": "2026-01-31",
        "balances": [
            {"account_id": tfsa, "cents": 10_000_00}, {"account_id": old, "cents": 5_000_00},
            {"account_id": chq, "cents": 4_000_00}, {"account_id": visa, "cents": 500_00},
        ]
    }))).await;
    assert_eq!(cents(&r["after"], "net_worth"), 16_500_00);

    // Feb 28: TFSA +1,250.00 with 1,000.00 contributed; the old TFSA moves to a
    // new one by direct transfer; chequing 3,000.00; Visa owes 800.00; a
    // brokerage account is recorded for the first time at 20,000.00.
    let new = add_account(&app, json!({"name": "TFSA new bank", "kind": "tfsa"})).await;
    let brokerage = add_account(&app, json!({"name": "Brokerage", "kind": "non_registered"})).await;
    let (s, r) = call(&app, "POST", "/api/check-ins", Some(json!({
        "date": "2026-02-28",
        "balances": [
            {"account_id": tfsa, "cents": 11_250_00}, {"account_id": old, "cents": 0},
            {"account_id": new, "cents": 5_000_00}, {"account_id": chq, "cents": 3_000_00},
            {"account_id": visa, "cents": 800_00}, {"account_id": brokerage, "cents": 20_000_00},
        ],
        "movements": [
            {"account_id": tfsa, "kind": "contribution", "cents": 1_000_00},
            {"account_id": old, "kind": "transfer_out", "cents": 5_000_00, "counterpart_account_id": new},
            {"account_id": new, "kind": "transfer_in", "cents": 5_000_00, "counterpart_account_id": old},
        ]
    }))).await;
    assert_eq!(s, StatusCode::CREATED);
    // Net worth: 11,250.00 + 0 + 5,000.00 + 1,500.00 - 800.00 + 20,000.00 = 36,950.00
    assert_eq!(cents(&r["after"], "net_worth"), 36_950_00);

    // Per account (change, put in, growth), at the user's share:
    //   TFSA            1,250.00   1,000.00   250.00
    //   TFSA old bank  -5,000.00  -5,000.00     0      (transfer out)
    //   TFSA new bank   5,000.00   5,000.00     0      (transfer in on its first check-in)
    //   Chequing joint   -500.00    -500.00     0      (cash: whole change is put in)
    //   Visa             -300.00    -300.00     0      (debt: whole change is put in)
    //   Brokerage      20,000.00  20,000.00     0      (first recorded: its opening balance is put in)
    // Totals: change 20,450.00 = 36,950.00 - 16,500.00; put in 20,200.00; growth 250.00.
    let (_, c) = call(&app, "GET", "/api/change?to=2026-02-28", None).await;
    assert_eq!(c, r["change"], "the check-in result reports the same change");
    assert_eq!(c["from"], "2026-01-31");
    assert_eq!((c["change"].as_i64(), c["put_in"].as_i64(), c["growth"].as_i64()),
               (Some(20_450_00), Some(20_200_00), Some(250_00)));
    let line = |id: i64| {
        let l = c["accounts"].as_array().unwrap().iter().find(|l| l["account_id"] == id).unwrap().clone();
        (l["change"].as_i64().unwrap(), l["put_in"].as_i64().unwrap(), l["growth"].as_i64().unwrap())
    };
    assert_eq!(line(tfsa), (1_250_00, 1_000_00, 250_00));
    assert_eq!(line(old), (-5_000_00, -5_000_00, 0));
    assert_eq!(line(new), (5_000_00, 5_000_00, 0));
    assert_eq!(line(chq), (-500_00, -500_00, 0));
    assert_eq!(line(visa), (-300_00, -300_00, 0));
    assert_eq!(line(brokerage), (20_000_00, 20_000_00, 0));

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A move between investment accounts over a year end: 6,000.00 leaves the TFSA
/// on 30 December and reaches the RRSP on 2 January, between two check-ins.
#[tokio::test]
async fn a_move_over_the_year_end() {
    // December and January as (put in, growth), and whether the records keep the
    // withdrawal's day, for a withdrawal of `out` and a contribution on `arrived`.
    async fn months(out: i64, arrived: &str) -> (Vec<(i64, i64)>, Value) {
        let dir = temp_dir();
        let app = server::app(open(&dir).unwrap());
        let tfsa = add_account(&app, json!({"name": "TFSA", "kind": "tfsa"})).await;
        let rrsp = add_account(&app, json!({"name": "RRSP", "kind": "rrsp"})).await;
        for (date, t, f, movements) in [
            ("2025-11-30", 30_000_00, 1_000_00, json!([])),
            ("2025-12-20", 30_500_00, 1_010_00, json!([])),
            ("2026-01-31", 30_500_00 - out + 300_00, 7_020_00, json!([
                {"account_id": tfsa, "kind": "withdrawal", "cents": out, "date": "2025-12-30"},
                {"account_id": rrsp, "kind": "contribution", "cents": 6_000_00, "date": arrived},
            ])),
        ] {
            let (s, r) = call(&app, "POST", "/api/check-ins", Some(json!({
                "date": date, "balances": [{"account_id": tfsa, "cents": t}, {"account_id": rrsp, "cents": f}], "movements": movements,
            }))).await;
            assert_eq!(s, StatusCode::CREATED, "{r}");
        }
        let (s, h) = call(&app, "GET", "/api/history?from=2025-11-30&to=2026-01-31", None).await;
        assert_eq!(s, StatusCode::OK, "{h}");
        let of = |to: &str| {
            let p = h.as_array().unwrap().iter().find(|p| p["to"] == to).unwrap();
            (p["put_in"].as_i64().unwrap(), p["growth"].as_i64().unwrap())
        };
        let shown = vec![of("2025-12-31"), of("2026-01-31")];
        let (_, export) = call(&app, "GET", "/api/export", None).await;
        let kept = export.to_string().contains("2025-12-30");
        drop(app);
        std::fs::remove_dir_all(&dir).unwrap();
        (shown, json!(kept))
    }

    // One move: nothing new was invested in either month. Growth: 510.00 in
    // December (500.00 + 10.00), 310.00 in January (300.00 + 10.00).
    let (shown, kept) = months(6_000_00, "2026-01-02").await;
    assert_eq!(shown, [(0, 510_00), (0, 310_00)]);
    assert_eq!(kept, true, "the withdrawal keeps its real day in the records");

    // Another amount, or over a week later: a withdrawal, and a contribution.
    assert_eq!(months(5_900_00, "2026-01-02").await.0, [(-5_900_00, 6_410_00), (6_000_00, -5_590_00)]);
    assert_eq!(months(6_000_00, "2026-01-07").await.0, [(-6_000_00, 6_510_00), (6_000_00, -5_690_00)]);
}

#[tokio::test]
async fn savings_pace() {
    let dir = temp_dir();
    let app = server::app(open(&dir).unwrap());
    let tfsa = add_account(&app, json!({"name": "TFSA", "kind": "tfsa"})).await;
    let chq = add_account(&app, json!({"name": "Chequing", "kind": "cash"})).await;
    for (date, t, c, put) in [
        ("2026-01-31", 10_000_00, 2_000_00, 0),     // opening balances: not savings
        ("2026-02-28", 10_550_00, 2_100_00, 500_00), // invested 500.00 (chequing +100.00 isn't counted)
        ("2026-03-31", 11_000_00, 2_000_00, 400_00), // invested 400.00
    ] {
        let mut movements = vec![];
        if put > 0 {
            movements.push(json!({"account_id": tfsa, "kind": "contribution", "cents": put}));
        }
        let (s, _) = call(&app, "POST", "/api/check-ins", Some(json!({
            "date": date,
            "balances": [{"account_id": tfsa, "cents": t}, {"account_id": chq, "cents": c}],
            "movements": movements,
        }))).await;
        assert_eq!(s, StatusCode::CREATED);
    }

    // As of Jun 30: Feb and Mar have contributions; Jan is opening balances, and
    // Apr to Jun come after the last check-in, so they have no data yet.
    let (s, p) = call(&app, "GET", "/api/pace?as_of=2026-06-30&return_pct=5&fees_pct=0&inflation_pct=0&monthly_savings=45000&years=1", None).await;
    assert_eq!(s, StatusCode::OK, "{p}");
    let invested: Vec<_> = p["months"].as_array().unwrap().iter().rev().take(6).rev()
        .map(|m| (m["to"].as_str().unwrap().to_owned(), m["invested"].as_i64())).collect();
    assert_eq!(invested, vec![
        ("2026-01-31".into(), None), ("2026-02-28".into(), Some(500_00)), ("2026-03-31".into(), Some(400_00)),
        ("2026-04-30".into(), None), ("2026-05-31".into(), None), ("2026-06-30".into(), None),
    ]);
    assert_eq!((p["average"].as_i64(), p["average_months"].as_i64()), (Some(450_00), Some(2)));

    // Defaults: balanced 60/40 from the 2026 guidelines:
    // equities (6.3 + 6.4 + 6.6) / 3 = 6.4333...; 0.6 x 6.4333 + 0.4 x 3.2 = 5.14
    assert_eq!(p["defaults"]["return_pct"], "5.14");
    assert_eq!(p["defaults"]["inflation_pct"], "2.1");
    assert_eq!(p["defaults"]["monthly_savings"], 450_00);
    assert_eq!(p["guidelines"]["status"], "official");

    // Projection, one year at 5% real (no fees, no inflation), 450.00 a month:
    // TFSA 11,000.00 grows monthly at 1.05^(1/12) - 1 with 450.00 added each
    // month: 17,072.66. Chequing isn't an investment. Put in today: the
    // 10,000.00 TFSA at the first check-in + 500.00 + 400.00 = 10,900.00 (the
    // other 100.00 is growth); a year on, + 12 x 450.00 = 16,300.00.
    let proj = p["projection"].as_array().unwrap();
    assert_eq!((proj[0]["date"].as_str(), proj[0]["investments"].as_i64(), proj[0]["put_in"].as_i64()), (Some("2026-06-30"), Some(11_000_00), Some(10_900_00)));
    assert_eq!((&proj[1]["date"], &proj[1]["put_in"]), (&json!("2027-06-30"), &json!(16_300_00)));
    // Next milestones, $25,000 apart under $100,000: 11,000 x 1.05^(m/12) plus
    // the 450.00s passes 25,000 in month 27 (25,092.23; 24,542.24 in month 26).
    // They don't stop at the projection's one year.
    let ahead = p["ahead"].as_array().unwrap();
    assert_eq!(ahead.iter().map(|m| m["amount"].as_i64().unwrap()).collect::<Vec<_>>(), [25_000_00, 50_000_00, 75_000_00]);
    assert_eq!(ahead[0], json!({"amount": 25_000_00, "date": "2028-09-30", "months": 27}));
    // Nothing put in and no growth: never reached.
    let (_, flat) = call(&app, "GET", "/api/pace?as_of=2026-06-30&return_pct=0&fees_pct=0&inflation_pct=0&monthly_savings=0", None).await;
    assert_eq!(flat["ahead"], json!([]));
    assert_eq!(p["past"], json!([]), "no year end since the first check-in");
    // Returns, investments only: Feb 50.00 growth / (10,000.00 + 500.00 / 2) =
    // 0.488%; Mar 50.00 / (10,550.00 + 400.00 / 2) = 0.465%; Apr to Jun 0.
    // 2026: 1.00488 x 1.00465 - 1 = 0.955% -> 1.0. Under a year: no annual figure.
    assert_eq!(p["returns"], json!({"years": [{"year": 2026, "pct": "1.0"}], "annual_pct": null, "since": "2026-01-31", "five_year_pct": null}));
    // Five years to 28 Feb 2031 start after February's return: only March's
    // 0.465% over 1,826 days, a year at a time: 1.00465^(365/1826) - 1 = 0.09%.
    let (_, p5) = call(&app, "GET", "/api/pace?as_of=2031-02-28", None).await;
    assert_eq!(p5["returns"]["five_year_pct"], "0.1");
    // A year later, 31 Dec 2026 is a past year end.
    let (_, later) = call(&app, "GET", "/api/pace?as_of=2027-06-30", None).await;
    // Each investment account is split the same way; projected years aren't.
    assert_eq!(later["past"], json!([{"date": "2026-12-31", "investments": 11_000_00, "put_in": 10_900_00, "accounts": [{"account_id": 1, "investments": 11_000_00, "put_in": 10_900_00}]}]));
    assert_eq!((&proj[0]["accounts"], &proj[1]["accounts"]), (&json!([{"account_id": 1, "investments": 11_000_00, "put_in": 10_900_00}]), &json!([])));
    // 0.955% over 515 days, a year at a time: 1.00955^(365/515) - 1 = 0.68%.
    assert_eq!((&later["returns"]["annual_pct"], &later["returns"]["years"][1]), (&json!("0.7"), &json!({"year": 2027, "pct": "0"})));
    let end = proj[1]["investments"].as_i64().unwrap();
    assert!((end - 17_072_66).abs() <= 1, "{end}"); // within a cent: powd is approximate

    // Edited assumptions are kept in the data folder and used in place of the
    // defaults; the query still wins, and nulls go back to the defaults.
    let (s, _) = call(&app, "PUT", "/api/pace/assumptions", Some(json!({"mix": "growth", "fees_pct": "0.25", "monthly_savings": 1_000_00, "years": 12}))).await;
    assert_eq!(s, StatusCode::OK);
    let (_, p) = call(&app, "GET", "/api/pace?as_of=2026-06-30", None).await;
    let a = &p["assumptions"];
    assert_eq!((&a["mix"], &a["fees_pct"], &a["monthly_savings"], &a["inflation_pct"], &a["years"]), (&json!("growth"), &json!("0.25"), &json!(1_000_00), &json!("2.1"), &json!(12)));
    assert_eq!(p["projection"].as_array().unwrap().len(), 13);
    let (s, _) = call(&app, "PUT", "/api/pace/assumptions", Some(json!({"years": 61}))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (_, p) = call(&app, "GET", "/api/pace?as_of=2026-06-30&fees_pct=1", None).await;
    assert_eq!(p["assumptions"]["fees_pct"], "1");
    let (s, _) = call(&app, "PUT", "/api/pace/assumptions", Some(json!({"fees_pct": "9"}))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    call(&app, "PUT", "/api/pace/assumptions", Some(json!({}))).await;
    let (_, p) = call(&app, "GET", "/api/pace?as_of=2026-06-30", None).await;
    assert_eq!((&p["assumptions"]["mix"], &p["assumptions"]["monthly_savings"]), (&json!("balanced"), &json!(450_00)));

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn milestones() {
    let dir = temp_dir();
    let app = server::app(open(&dir).unwrap());
    let get = async |as_of: &str| call(&app, "GET", &format!("/api/milestones?as_of={as_of}"), None).await.1;
    assert_eq!(get("2025-01-31").await, Value::Null, "nothing recorded");
    let tfsa = add_account(&app, json!({"name": "TFSA", "kind": "tfsa"})).await;
    let chq = add_account(&app, json!({"name": "Chequing", "kind": "cash"})).await;
    for (date, t, put) in [
        ("2025-01-31", 80_000_00, 0),
        ("2025-02-28", 101_000_00, 10_000_00), // passes 100,000
        ("2025-03-31", 95_000_00, 0),          // a dip doesn't undo it
        ("2025-04-30", 106_000_00, 10_000_00), // nor count it twice
        ("2025-06-30", 210_000_00, 90_000_00), // passes 200,000
    ] {
        let movements = if put > 0 { json!([{"account_id": tfsa, "kind": "contribution", "cents": put}]) } else { json!([]) };
        // Chequing is never invested, however large.
        let balances = json!([{"account_id": tfsa, "cents": t}, {"account_id": chq, "cents": 500_000_00}]);
        let (s, r) = call(&app, "POST", "/api/check-ins", Some(json!({"date": date, "balances": balances, "movements": movements}))).await;
        assert_eq!(s, StatusCode::CREATED, "{r}");
    }

    // To 200,000: +109,000 since February, 100,000 of it put in. Then nothing
    // since; months after the last check-in don't count.
    let m = get("2025-07-31").await;
    assert_eq!(m["reached"], json!([
        {"amount": 100_000_00, "stretch": {"from": "2025-01-31", "to": "2025-02-28", "months": 1, "start": 80_000_00, "end": 101_000_00, "put_in": 10_000_00, "growth": 11_000_00}},
        {"amount": 200_000_00, "stretch": {"from": "2025-02-28", "to": "2025-06-30", "months": 4, "start": 101_000_00, "end": 210_000_00, "put_in": 100_000_00, "growth": 9_000_00}},
    ]));
    assert_eq!((&m["since"]["from"], &m["since"]["to"], &m["since"]["end"]), (&json!("2025-06-30"), &json!("2025-06-30"), &json!(210_000_00)));
    let points = m["points"].as_array().unwrap();
    assert_eq!((points.len(), &points[2]), (6, &json!({"date": "2025-03-31", "investments": 95_000_00, "accounts": [{"account_id": tfsa, "investments": 95_000_00, "put_in": 90_000_00}]})));

    // A check-in on 1 August is July's end, not a point of its own.
    let balances = json!([{"account_id": tfsa, "cents": 220_000_00}]);
    call(&app, "POST", "/api/check-ins", Some(json!({"date": "2025-08-01", "balances": balances}))).await;
    let m = get("2025-12-31").await;
    assert_eq!(m["points"].as_array().unwrap()[6..], [json!({"date": "2025-07-31", "investments": 220_000_00, "accounts": [{"account_id": tfsa, "investments": 220_000_00, "put_in": 190_000_00}]})]);
    assert_eq!((&m["since"]["months"], &m["since"]["growth"]), (&json!(1), &json!(10_000_00)));

    // As of April: 100,000 reached, and 5,000 more since, with 10,000 put in.
    let m = get("2025-04-30").await;
    assert_eq!(m["reached"].as_array().unwrap().len(), 1);
    assert_eq!(m["since"], json!({"from": "2025-02-28", "to": "2025-04-30", "months": 2, "start": 101_000_00, "end": 106_000_00, "put_in": 10_000_00, "growth": -5_000_00}));

    // One check-in under 100,000: nothing reached yet.
    let m = get("2025-02-01").await;
    assert_eq!((&m["reached"], &m["since"]["months"], &m["since"]["end"]), (&json!([]), &json!(0), &json!(80_000_00)));

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn loan_payoff() {
    let dir = temp_dir();
    let app = server::app(open(&dir).unwrap());
    let loan = add_account(&app, json!({"name": "Car loan", "kind": "loan", "balance": 12_000_00, "as_of": "2025-07-31"})).await;
    let visa = add_account(&app, json!({"name": "Visa", "kind": "credit_card"})).await;
    call(&app, "POST", "/api/check-ins", Some(json!({"date": "2026-01-31", "balances": [{"account_id": loan, "cents": 10_000_00}]}))).await;

    // 10,000.00 at 12% compounded monthly is 1% a month. Paying 1,000.00 a
    // month: 11 payments, the last one partial, 589.85 interest in all; the
    // 11th payment is 11 months after 31 Jan 2026.
    let details = json!({"rate_pct": "12", "payment": 1_000_00, "frequency": "monthly", "compounding": "monthly"});
    let (s, _) = call(&app, "PUT", &format!("/api/accounts/{loan}/loan"), Some(details)).await;
    assert_eq!(s, StatusCode::OK);
    let (_, loans) = call(&app, "GET", "/api/loans", None).await;
    let l = &loans[0];
    assert_eq!((l["balance"].as_i64(), l["first_balance"].as_i64(), l["first_as_of"].as_str()), (Some(10_000_00), Some(12_000_00), Some("2025-07-31")));
    assert_eq!((l["payoff_date"].as_str(), l["payments_left"].as_i64()), (Some("2026-12-31"), Some(11)));
    let interest = l["interest_left"].as_i64().unwrap();
    assert!((interest - 589_85).abs() <= 1, "{interest}"); // within a cent: powd is approximate

    // A payment below the interest never pays the loan off.
    let low = json!({"rate_pct": "12", "payment": 50_00, "frequency": "monthly", "compounding": "monthly"});
    call(&app, "PUT", &format!("/api/accounts/{loan}/loan"), Some(low)).await;
    let (_, loans) = call(&app, "GET", "/api/loans", None).await;
    assert!(loans[0]["payoff_date"].is_null());

    let (s, e) = call(&app, "PUT", &format!("/api/accounts/{visa}/loan"), Some(json!({"rate_pct": "20", "payment": 1, "frequency": "monthly", "compounding": "monthly"}))).await;
    assert_eq!((s, e["error"].as_str()), (StatusCode::BAD_REQUEST, Some("Visa isn't a loan.")));

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
