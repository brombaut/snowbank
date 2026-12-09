//! Scenario: contribution room for the TFSA, RRSP and FHSA, covering the
//! roadmap's Alpha cases. All data is synthetic.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::path::PathBuf;
use storage::Store;
use tower::ServiceExt;

fn temp_dir() -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    std::env::temp_dir().join(format!("snowbank-room-test-{}-{nanos}", std::process::id()))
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

async fn check_in(app: &Router, preview: bool, date: &str, balances: Value, movements: Value) -> Value {
    let uri = if preview { "/api/check-ins?preview=true" } else { "/api/check-ins" };
    let (s, r) = call(app, "POST", uri, Some(json!({"date": date, "balances": balances, "movements": movements}))).await;
    assert!(s.is_success(), "{r}");
    r
}

fn codes(r: &Value) -> Vec<String> {
    r["flags"].as_array().unwrap().iter().map(|f| f["code"].as_str().unwrap().to_owned()).collect()
}

fn n(v: &Value) -> i64 {
    v.as_i64().unwrap_or_else(|| panic!("not a number: {v}"))
}

#[tokio::test]
async fn contribution_room() {
    let dir = temp_dir();
    let app = server::app(Store::open(&dir.join("data"), &dir.join("backups")).unwrap());
    let mut id = std::collections::HashMap::new();
    for (name, kind) in [("TFSA", "tfsa"), ("TFSA old bank", "tfsa"), ("TFSA new bank", "tfsa"), ("RRSP", "rrsp"), ("Group RRSP", "rrsp"), ("FHSA", "fhsa")] {
        let (_, a) = call(&app, "POST", "/api/accounts", Some(json!({"name": name, "kind": kind}))).await;
        id.insert(name, n(&a["id"]));
    }
    let b = |name: &str, cents: i64| json!({"account_id": id[name], "cents": cents});
    let m = |name: &str, kind: &str, cents: i64| json!({"account_id": id[name], "kind": kind, "cents": cents});

    // Starting points: TFSA room on 1 Jan 2026 from My Account; the 2025 NOA's
    // RRSP deduction limit for 2026 with unused contributions; first FHSA in 2025.
    call(&app, "POST", "/api/room-starts", Some(json!({"pool": "tfsa", "year": 2026, "room": 9_880_00, "source": "my_account"}))).await;
    call(&app, "POST", "/api/room-starts", Some(json!({"pool": "rrsp", "year": 2026, "room": 31_240_00, "unused": 2_000_00, "source": "noa"}))).await;
    let (s, p) = call(&app, "PUT", "/api/profile", Some(json!({"province": "qc", "birth_year": 1990, "first_fhsa_year": 2025}))).await;
    assert_eq!((s, &p["province"]), (StatusCode::OK, &json!("QC")));

    check_in(&app, false, "2025-06-30",
        json!([b("TFSA", 20_000_00), b("TFSA old bank", 8_120_00), b("RRSP", 50_000_00), b("Group RRSP", 10_000_00), b("FHSA", 3_000_00)]),
        json!([m("FHSA", "contribution", 3_000_00)])).await;
    // An RRSP contribution in the first 60 days of 2026: already in the 2025 NOA.
    check_in(&app, false, "2026-02-15", json!([b("RRSP", 52_000_00)]), json!([m("RRSP", "contribution", 1_500_00)])).await;
    // RRSP and group RRSP share one room.
    check_in(&app, false, "2026-04-30",
        json!([b("TFSA", 25_500_00), b("RRSP", 58_500_00), b("Group RRSP", 22_600_00), b("FHSA", 7_100_00)]),
        json!([m("TFSA", "contribution", 5_000_00), m("RRSP", "contribution", 6_000_00),
               m("Group RRSP", "contribution", 7_200_00),
               {"account_id": id["Group RRSP"], "kind": "contribution", "cents": 5_400_00, "employer": true},
               m("FHSA", "contribution", 4_000_00)])).await;
    // A TFSA withdrawal: the room comes back on 1 January.
    check_in(&app, false, "2026-06-30", json!([b("TFSA", 23_000_00)]), json!([m("TFSA", "withdrawal", 2_500_00)])).await;
    // A direct transfer between two TFSAs uses no room and raises no flag.
    let r = check_in(&app, false, "2026-09-30",
        json!([b("TFSA old bank", 0), b("TFSA new bank", 8_120_00)]),
        json!([{"account_id": id["TFSA old bank"], "kind": "transfer_out", "cents": 8_120_00, "counterpart_account_id": id["TFSA new bank"]},
               {"account_id": id["TFSA new bank"], "kind": "transfer_in", "cents": 8_120_00, "counterpart_account_id": id["TFSA old bank"]}])).await;
    assert_eq!(codes(&r), Vec::<String>::new());

    // A contribution to another TFSA after the June withdrawal: flagged.
    let r = check_in(&app, false, "2026-10-31", json!([b("TFSA new bank", 9_120_00)]), json!([m("TFSA new bank", "contribution", 1_000_00)])).await;
    assert_eq!(codes(&r), vec!["withdraw_redeposit"]);
    assert_eq!(r["flags"][0]["message"],
        "TFSA had $2,500.00 withdrawn on 2026-06-30, and TFSA new bank received a contribution of $1,000.00 on 2026-10-31. If the money moved directly between them, record it as one entry from TFSA to TFSA new bank: a direct transfer uses no room. As entered, the contribution uses room. The withdrawal comes back as room on 1 January 2027.");

    // TFSA on 31 Dec 2026: 9,880.00 - (5,000.00 + 1,000.00) = 3,880.00 available.
    // 1 Jan 2027: 3,880.00 + 2,500.00 withdrawn + 7,500.00 limit (published) = 13,880.00.
    let (_, room) = call(&app, "GET", "/api/room?as_of=2026-12-31", None).await;
    let t = &room["tfsa"];
    assert_eq!((n(&t["room"]), n(&t["contributions"]), n(&t["available"]), t["state"].as_str()), (9_880_00, 6_000_00, 3_880_00, Some("ok")));
    let next: Vec<_> = t["next"].as_array().unwrap().iter().map(|l| (l["item"].as_str().unwrap().to_owned(), n(&l["cents"]), l["projected"].as_bool().unwrap())).collect();
    assert_eq!(next, vec![("withdrawals_back".into(), 2_500_00, true), ("limit".into(), 7_500_00, false), ("room_jan1".into(), 13_880_00, true)]);

    // RRSP: 31,240.00 - 2,000.00 unused = 29,240.00; after the first 60 days,
    // 6,000.00 + 12,600.00 = 18,600.00 contributed (the 15 Feb 1,500.00 isn't
    // counted); 10,640.00 available.
    let r2 = &room["rrsp"];
    assert_eq!((n(&r2["room"]), n(&r2["contributions"]), n(&r2["available"])), (29_240_00, 18_600_00, 10_640_00));
    assert_eq!(r2["accounts"].as_array().unwrap().len(), 2);
    // By account: RRSP 6,000.00; group RRSP 12,600.00, of which the employer's 5,400.00.
    let by: Vec<_> = r2["by_account"].as_array().unwrap().iter().map(|a| (n(&a["account_id"]), n(&a["contributions"]), n(&a["employer"]))).collect();
    assert_eq!(by, vec![(id["RRSP"], 6_000_00, 0), (id["Group RRSP"], 12_600_00, 5_400_00)]);

    // TFSA: the September direct transfer in, 8,120.00, uses no room. The start
    // year's 9,880.00 room on 1 January is 7,000.00 limit + 2,880.00 carried in.
    assert_eq!((n(&t["transfers_in"]), n(&t["transfers_in_count"])), (8_120_00, 1));
    let y = &t["years"][0];
    assert_eq!((n(&y["carried_in"]), n(&y["restored"]), n(&y["limit"]["cents"])), (2_880_00, 0, 7_000_00));

    // Savings in April 2026 include the employer's 5,400.00.
    let (_, pace) = call(&app, "GET", "/api/pace?as_of=2026-12-31", None).await;
    let april = pace["months"].as_array().unwrap().iter().find(|m| m["to"] == "2026-04-30").unwrap();
    assert_eq!(n(&april["employer"]), 5_400_00);

    // FHSA: 2025 room 8,000.00, 3,000.00 used, so 5,000.00 carries into 2026:
    // 8,000.00 + 5,000.00 = 13,000.00; 4,000.00 contributed, 9,000.00 available.
    // Lifetime 7,000.00 used, 33,000.00 left; 2027 room 8,000.00 + 8,000.00 (carry capped) = 16,000.00.
    let f = &room["fhsa"];
    assert_eq!((n(&f["room"]), n(&f["contributions"]), n(&f["available"])), (13_000_00, 4_000_00, 9_000_00));
    let next: Vec<_> = f["next"].as_array().unwrap().iter().map(|l| (l["item"].as_str().unwrap().to_owned(), n(&l["cents"]))).collect();
    assert_eq!(next, vec![("lifetime_used".into(), 7_000_00), ("lifetime_left".into(), 33_000_00), ("room_next".into(), 16_000_00)]);

    // Over-contribution: 12,000.00 more into the RRSP is 1,360.00 over, within
    // the 2,000.00 allowance; 5,000.00 more into a TFSA is 1,120.00 over.
    let r = check_in(&app, true, "2026-11-30", json!([b("RRSP", 70_500_00)]), json!([m("RRSP", "contribution", 12_000_00)])).await;
    assert_eq!(codes(&r), vec!["over_contribution"]);
    assert!(r["flags"][0]["message"].as_str().unwrap().starts_with("These contributions put you $1,360.00 over your RRSP room for 2026. That is within the $2,000 allowance"));
    let r = check_in(&app, true, "2026-11-30", json!([b("TFSA", 28_000_00)]), json!([m("TFSA", "contribution", 5_000_00)])).await;
    assert!(codes(&r).contains(&"over_contribution".to_owned()));
    // The room line: 5,000.00 against 3,880.00 available, leaving (1,120.00).
    let e = &r["room"][0];
    assert_eq!((e["pool"].as_str(), n(&e["contributions"]), n(&e["available_before"]), n(&e["available_after"])), (Some("tfsa"), 5_000_00, 3_880_00, -1_120_00));
    assert!(r["flags"].as_array().unwrap().iter().any(|f| f["message"].as_str().unwrap().starts_with("These contributions put you $1,120.00 over your TFSA room for 2026.")));

    // Confirming room against CRA: 13,500.00 for 1 Jan 2027, against 13,880.00 projected.
    let (s, c) = call(&app, "POST", "/api/room-starts", Some(json!({"pool": "tfsa", "year": 2027, "room": 13_500_00, "source": "my_account"}))).await;
    assert_eq!(s, StatusCode::CREATED, "{c}");
    assert_eq!((n(&c["projected"]), n(&c["difference"])), (13_880_00, -380_00));
    let (_, room) = call(&app, "GET", "/api/room?as_of=2027-01-15", None).await;
    assert_eq!((n(&room["tfsa"]["room"]), room["tfsa"]["start"]["year"].as_i64()), (13_500_00, Some(2027)));

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
