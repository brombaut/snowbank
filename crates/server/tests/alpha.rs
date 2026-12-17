//! Scenario: the roadmap's Alpha "done when" check, start to finish. A new
//! user sets up, imports a year of wide-format history, does two check-ins,
//! and every figure is checked against the hand calculation in the comments.
//! All data is synthetic. Amounts are whole-account unless "your share".

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;
use storage::Store;
use tower::ServiceExt;

fn temp_dir() -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    std::env::temp_dir().join(format!("snowbank-alpha-test-{}-{nanos}", std::process::id()))
}

async fn send(app: &Router, method: &str, uri: &str, content_type: &str, body: String) -> (StatusCode, Value) {
    let req = Request::builder().method(method).uri(uri).header("content-type", content_type).body(Body::from(body)).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn get(app: &Router, uri: &str) -> Value {
    let (s, v) = send(app, "GET", uri, "application/json", String::new()).await;
    assert_eq!(s, StatusCode::OK, "{uri}: {v}");
    v
}

async fn post(app: &Router, uri: &str, body: Value) -> Value {
    let (s, v) = send(app, "POST", uri, "application/json", body.to_string()).await;
    assert!(s.is_success(), "{uri}: {v}");
    v
}

fn n(v: &Value) -> i64 {
    v.as_i64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn codes(r: &Value) -> Vec<&str> {
    r["flags"].as_array().unwrap().iter().map(|f| f["code"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn alpha_done_when() {
    let dir = temp_dir();
    let app = server::app(Store::open(&dir.join("data"), &dir.join("backups")).unwrap());

    // Setup: accounts, profile, and room starting points from CRA.
    let mut id = HashMap::new();
    for (name, kind, share) in [
        ("Chequing joint", "cash", 50),
        ("TFSA", "tfsa", 100),
        ("TFSA old bank", "tfsa", 100),
        ("TFSA new bank", "tfsa", 100),
        ("RRSP", "rrsp", 100),
        ("Group RRSP", "rrsp", 100),
    ] {
        let a = post(&app, "/api/accounts", json!({"name": name, "kind": kind, "share_pct": share})).await;
        id.insert(name, n(&a["id"]));
    }
    post(&app, "/api/room-starts", json!({"pool": "tfsa", "year": 2026, "room": 10_000_00})).await;
    post(&app, "/api/room-starts", json!({"pool": "rrsp", "year": 2026, "room": 25_000_00})).await;
    let (s, _) = send(&app, "PUT", "/api/profile", "application/json", json!({"province": "qc", "birth_year": 1990}).to_string()).await;
    assert_eq!(s, StatusCode::OK);

    // A year of wide-format history, month ends 31 Mar 2025 (m = 0) to 28 Feb 2026 (m = 11):
    //   Chequing joint  4,000 + 1,000·m (cash: the whole change is saved; your share is half)
    //   TFSA            20,000 + 600·m: 500 put in and 100 growth a month
    //   TFSA old bank   5,000, nothing moved
    //   RRSP            40,000 + 200·m growth, plus 3,000 put in on 28 Feb 2026 (first 60 days of 2026)
    //   Group RRSP      10,000, nothing moved
    let mut csv = String::from("date,Chequing joint,TFSA,TFSA [in],TFSA old bank,TFSA old bank [in],RRSP,RRSP [in],Group RRSP,Group RRSP [in]\n");
    let dates = ["2025-03-31", "2025-04-30", "2025-05-31", "2025-06-30", "2025-07-31", "2025-08-31", "2025-09-30", "2025-10-31", "2025-11-30", "2025-12-31", "2026-01-31", "2026-02-28"];
    for (m, date) in dates.iter().enumerate() {
        let m = m as i64;
        let tfsa_in = if m > 0 { "500.00" } else { "" };
        let (rrsp, rrsp_in) = if m == 11 { (40_000 + 200 * m + 3_000, "3000.00") } else { (40_000 + 200 * m, "") };
        csv += &format!("{date},{}.00,{}.00,{tfsa_in},5000.00,,{rrsp}.00,{rrsp_in},10000.00,\n", 4_000 + 1_000 * m, 20_000 + 600 * m);
    }
    let (s, r) = send(&app, "POST", "/api/imports?layout=wide&name=history.csv", "text/csv", csv).await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    assert_eq!(n(&r["check_ins"]), 12);

    // Net worth on 28 Feb 2026, your share:
    //   7,500 (half of 15,000) + 26,600 + 5,000 + 45,200 + 10,000 = 94,300.00
    let nw = get(&app, "/api/net-worth?as_of=2026-02-28").await;
    assert_eq!(n(&nw["net_worth"]["cents"]), 94_300_00);

    let b = |name: &str, cents: i64| json!({"account_id": id[name], "cents": cents});
    let m = |name: &str, kind: &str, cents: i64| json!({"account_id": id[name], "kind": kind, "cents": cents});

    // Check-in 1, 31 Mar 2026:
    //   Chequing joint  15,000 -> 15,600
    //   TFSA            2,000 withdrawn, 100 growth: 26,600 -> 24,700
    //   TFSA old bank   all 5,000 moved directly to TFSA new bank: 5,000 -> 0, and 0 -> 5,000
    //   RRSP            4,000 put in, 200 growth: 45,200 -> 49,400
    //   Group RRSP      1,000 from pay plus 1,000 from the employer: 10,000 -> 12,000
    let r = post(&app, "/api/check-ins", json!({
        "date": "2026-03-31",
        "balances": [b("Chequing joint", 15_600_00), b("TFSA", 24_700_00), b("TFSA old bank", 0), b("TFSA new bank", 5_000_00),
                     b("RRSP", 49_400_00), b("Group RRSP", 12_000_00)],
        "movements": [
            m("TFSA", "withdrawal", 2_000_00),
            {"account_id": id["TFSA old bank"], "kind": "transfer_out", "cents": 5_000_00, "counterpart_account_id": id["TFSA new bank"]},
            {"account_id": id["TFSA new bank"], "kind": "transfer_in", "cents": 5_000_00, "counterpart_account_id": id["TFSA old bank"]},
            m("RRSP", "contribution", 4_000_00),
            m("Group RRSP", "contribution", 1_000_00),
            {"account_id": id["Group RRSP"], "kind": "contribution", "cents": 1_000_00, "employer": true},
        ],
    })).await;
    // The direct transfer is not a withdrawal and redeposit: no flag.
    assert!(!codes(&r).contains(&"withdraw_redeposit"), "{r}");

    // Check-in 2, 30 Apr 2026: 1,500 put into TFSA new bank after the March
    // TFSA withdrawal (flagged), and chequing 15,600 -> 15,000.
    let r = post(&app, "/api/check-ins", json!({
        "date": "2026-04-30",
        "balances": [b("Chequing joint", 15_000_00), b("TFSA new bank", 6_500_00)],
        "movements": [m("TFSA new bank", "contribution", 1_500_00)],
    })).await;
    assert_eq!(codes(&r), vec!["withdraw_redeposit"]);

    // Net worth on 30 Apr 2026, your share:
    //   7,500 + 24,700 + 0 + 6,500 + 49,400 + 12,000 = 100,100.00
    let nw = get(&app, "/api/net-worth?as_of=2026-04-30").await;
    assert_eq!(n(&nw["net_worth"]["cents"]), 100_100_00);

    // Saved vs. market growth, 28 Feb to 30 Apr 2026, your share:
    //   March saved: 300 chequing - 2,000 TFSA + 4,000 RRSP + 2,000 group RRSP = 4,300; growth 100 + 200 = 300
    //   April saved: -300 chequing + 1,500 TFSA new bank = 1,200; growth 0
    //   Saved 5,500.00, growth 300.00, change 5,800.00 (94,300 -> 100,100), employer 1,000.00
    let c = get(&app, "/api/change?from=2026-02-28&to=2026-04-30").await;
    assert_eq!((n(&c["change"]), n(&c["put_in"]), n(&c["growth"]), n(&c["unsplit"]), n(&c["employer"])), (5_800_00, 5_500_00, 300_00, 0, 1_000_00));

    // Savings pace on 30 Apr 2026 counts investment contributions only (no
    // chequing), last 12 months (May 2025 to Apr 2026):
    //   May 2025 to Jan 2026: 9 months x 500 TFSA = 4,500
    //   Feb 2026: 500 + 3,000 RRSP = 3,500; Mar -2,000 + 4,000 + 2,000 = 4,000; Apr 1,500
    //   13,500 / 12 = 1,125.00; employer 1,000 / 12 = 83.33
    //   Invested in 2026: 500 + 3,500 + 4,000 + 1,500 = 9,500.00
    let p = get(&app, "/api/pace?as_of=2026-04-30").await;
    assert_eq!((n(&p["average"]), p["average_months"].as_i64(), n(&p["average_employer"])), (1_125_00, Some(12), 83_33));
    // Five years by default: born 1990, age 41 in 2031.
    assert_eq!((p["age_at_end"].as_i64(), p["projection"].as_array().unwrap().last().unwrap()["date"].as_str().map(|d| &d[..4])), (Some(41), Some("2031")));

    // TFSA room on 30 Apr 2026: 10,000 on 1 Jan; contributions 500 (Jan) + 500 (Feb)
    // + 1,500 (new bank) = 2,500; the 5,000 direct transfer uses none; 7,500.00 available.
    // 1 Jan 2027: 7,500 + 2,000 withdrawn + 7,500 limit = 17,000.00.
    let room = get(&app, "/api/room?as_of=2026-04-30").await;
    let t = &room["tfsa"];
    assert_eq!((n(&t["room"]), n(&t["contributions"]), n(&t["available"]), n(&t["transfers_in"])), (10_000_00, 2_500_00, 7_500_00, 5_000_00));
    let next: Vec<_> = t["next"].as_array().unwrap().iter().map(|l| (l["item"].as_str().unwrap(), n(&l["cents"]))).collect();
    assert_eq!(next, vec![("withdrawals_back", 2_000_00), ("limit", 7_500_00), ("room_jan1", 17_000_00)]);

    // RRSP room, one pool for the RRSP and the group RRSP: 25,000 for 2026; the
    // 3,000 put in on 28 Feb (first 60 days) counts for 2025, not 2026;
    // 4,000 + 2,000 = 6,000 contributed; 19,000.00 available.
    let r2 = &room["rrsp"];
    assert_eq!((n(&r2["room"]), n(&r2["contributions"]), n(&r2["available"])), (25_000_00, 6_000_00, 19_000_00));
    let by: Vec<_> = r2["by_account"].as_array().unwrap().iter().map(|a| (n(&a["account_id"]), n(&a["contributions"]), n(&a["employer"]))).collect();
    assert_eq!(by, vec![(id["RRSP"], 4_000_00, 0), (id["Group RRSP"], 2_000_00, 1_000_00)]);
    // The contributions sheet: the 28 Feb RRSP 3,000 counts for 2025.
    let feb = room["contributions"].as_array().unwrap().iter().find(|c| c["pool"] == "rrsp" && c["month"] == "2026-02").unwrap();
    assert_eq!((feb["year"].as_i64(), n(&feb["cents"])), (Some(2025), 3_000_00));

    // Earned income 2026 of 100,000 adds 18% = 18,000 for 2027 (under the
    // 35,390 limit): 19,000 + 18,000 = 37,000.00. Until 1 Mar 2027 the card
    // stays on 2026; after it, it rolls over to 2027.
    let (s, _) = send(&app, "PUT", "/api/profile", "application/json",
        json!({"province": "QC", "birth_year": 1990, "earned_income": [{"year": 2026, "cents": 100_000_00}]}).to_string()).await;
    assert_eq!(s, StatusCode::OK);
    let room = get(&app, "/api/room?as_of=2026-04-30").await;
    let next: Vec<_> = room["rrsp"]["next"].as_array().unwrap().iter().map(|l| (l["item"].as_str().unwrap(), n(&l["cents"]))).collect();
    assert_eq!(next, vec![("allowance", 2_000_00), ("new_room", 18_000_00), ("room_next", 37_000_00)]);
    // Room runway at 3,000 a month from 30 Apr 2026: 7,500 TFSA + 19,000 RRSP =
    // 26,500 unused; new room each year 7,500 TFSA + 18,000 RRSP = 25,500.
    //   May to Dec: 8 x 3,000 = 24,000 -> 2,500 left
    //   1 Jan 2027: + 25,500 + 2,000 TFSA withdrawn = 30,000; Jan to Oct uses it all; short in Nov
    // At 2,000 a month (24,000 a year) new room keeps up.
    let p = get(&app, "/api/pace?as_of=2026-04-30&monthly_savings=300000").await;
    assert_eq!((n(&p["runway"]["available"]), n(&p["runway"]["yearly"]), p["runway"]["runs_out"].as_str()), (26_500_00, 25_500_00, Some("2027-11-01")));
    let p = get(&app, "/api/pace?as_of=2026-04-30&monthly_savings=200000").await;
    assert!(p["runway"]["runs_out"].is_null());
    assert_eq!(get(&app, "/api/room?as_of=2027-02-15").await["rrsp"]["year"].as_i64(), Some(2026));
    let r2 = &get(&app, "/api/room?as_of=2027-03-15").await["rrsp"];
    assert_eq!((r2["year"].as_i64(), n(&r2["room"]), n(&r2["available"])), (Some(2027), 37_000_00, 37_000_00));

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
