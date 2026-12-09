//! Scenario: the open check-in. Balances and dated money moved are entered
//! through the month into a draft, then finished as one check-in. All data
//! is synthetic.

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
    std::env::temp_dir().join(format!("snowbank-draft-test-{}-{nanos}", std::process::id()))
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

fn n(v: &Value) -> i64 {
    v.as_i64().unwrap_or_else(|| panic!("not a number: {v}"))
}

#[tokio::test]
async fn open_check_in() {
    let dir = temp_dir();
    let app = server::app(Store::open(&dir.join("data"), &dir.join("backups")).unwrap());
    let mut id = std::collections::HashMap::new();
    for (name, kind) in [("Chequing", "cash"), ("TFSA", "tfsa"), ("TFSA old bank", "tfsa"), ("RRSP", "rrsp"), ("Brokerage", "non_registered"), ("FHSA", "fhsa")] {
        let (_, a) = call(&app, "POST", "/api/accounts", Some(json!({"name": name, "kind": kind}))).await;
        id.insert(name, n(&a["id"]));
    }
    let b = |name: &str, cents: i64| json!({"account_id": id[name], "cents": cents});
    call(&app, "POST", "/api/room-starts", Some(json!({"pool": "tfsa", "year": 2026, "room": 7_000_00, "source": "my_account"}))).await;
    let (s, _) = call(&app, "POST", "/api/check-ins", Some(json!({"date": "2026-11-30", "balances": [
        b("Chequing", 5_000_00), b("TFSA", 20_000_00), b("TFSA old bank", 3_000_00), b("RRSP", 10_000_00), b("Brokerage", 8_000_00)
    ]}))).await;
    assert_eq!(s, StatusCode::CREATED);

    // No open check-in yet.
    assert_eq!(call(&app, "GET", "/api/check-ins/draft", None).await, (StatusCode::OK, Value::Null));

    // Through the month: 500 from chequing to the TFSA on 20 Dec; on 10 Jan the
    // old-bank TFSA moves over by direct transfer; on 15 Jan 1,000 comes from
    // the brokerage account. Balances are entered as they stand on 31 Jan; the
    // RRSP is unchanged.
    let draft = json!({
        "date": "2027-01-31",
        "balances": [b("Chequing", 4_500_00), b("TFSA", 24_600_00), b("TFSA old bank", 0), b("RRSP", 10_000_00), b("Brokerage", 7_000_00)],
        "moves": [
            {"date": "2026-12-20", "account_id": id["TFSA"], "kind": "contribution", "cents": 500_00, "other_account_id": id["Chequing"]},
            {"date": "2027-01-10", "account_id": id["TFSA"], "kind": "contribution", "cents": 3_000_00, "other_account_id": id["TFSA old bank"]},
            {"date": "2027-01-15", "account_id": id["TFSA"], "kind": "contribution", "cents": 1_000_00, "other_account_id": id["Brokerage"]},
        ],
    });
    let (s, _) = call(&app, "PUT", "/api/check-ins/draft", Some(draft.clone())).await;
    assert_eq!(s, StatusCode::OK);
    let (_, saved) = call(&app, "GET", "/api/check-ins/draft", None).await;
    assert_eq!(saved["moves"].as_array().unwrap().len(), 3);
    assert_eq!(saved["balances"], draft["balances"]);

    // The preview: net worth up 100.00, all of it growth (24,600 - 20,000 -
    // 4,500 moved in). Moving money between accounts isn't saving: chequing
    // -500, TFSA +4,500, old bank -3,000, brokerage -1,000; saved 0.
    let (s, p) = call(&app, "POST", "/api/check-ins/draft/finish?preview=true", None).await;
    assert_eq!(s, StatusCode::OK, "{p}");
    assert_eq!((n(&p["change"]["change"]), n(&p["change"]["put_in"]), n(&p["change"]["growth"])), (100_00, 0, 100_00));
    assert_eq!(p["flags"], json!([]));
    assert_ne!(call(&app, "GET", "/api/check-ins/draft", None).await.1, Value::Null);

    // Finish: one check-in; the draft is gone.
    let (s, r) = call(&app, "POST", "/api/check-ins/draft/finish", None).await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    assert_eq!(call(&app, "GET", "/api/check-ins/draft", None).await.1, Value::Null);
    let (_, all) = call(&app, "GET", "/api/check-ins", None).await;
    let last = all.as_array().unwrap().last().unwrap();
    // Only what changed or had money moved; the RRSP is left out.
    let mut updated: Vec<i64> = last["balances"].as_array().unwrap().iter().map(|b| n(&b["account_id"])).collect();
    updated.sort();
    assert_eq!(updated, vec![id["Chequing"], id["TFSA"], id["TFSA old bank"], id["Brokerage"]]);
    // The chequing source is a note on the contribution; the old bank's side is
    // a transfer out, the brokerage's a withdrawal; each keeps its day.
    let moves: Vec<(i64, &str, i64, Option<i64>, &str)> = last["movements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| (n(&m["account_id"]), m["kind"].as_str().unwrap(), n(&m["cents"]), m["counterpart_account_id"].as_i64(), m["date"].as_str().unwrap()))
        .collect();
    assert_eq!(moves, vec![
        (id["TFSA"], "contribution", 500_00, Some(id["Chequing"]), "2026-12-20"),
        (id["TFSA"], "transfer_in", 3_000_00, Some(id["TFSA old bank"]), "2027-01-10"),
        (id["TFSA old bank"], "transfer_out", 3_000_00, Some(id["TFSA"]), "2027-01-10"),
        (id["TFSA"], "contribution", 1_000_00, Some(id["Brokerage"]), "2027-01-15"),
        (id["Brokerage"], "withdrawal", 1_000_00, Some(id["TFSA"]), "2027-01-15"),
    ]);

    // Room counts each contribution in the year it was made: the 20 Dec 500.00
    // in 2026, though it was recorded in the January check-in.
    let (_, room) = call(&app, "GET", "/api/room?as_of=2026-12-31", None).await;
    assert_eq!((n(&room["tfsa"]["contributions"]), n(&room["tfsa"]["available"])), (500_00, 6_500_00));
    // 2027: 6,500 left + the 7,500 limit = 14,000; 1,000 from the brokerage
    // uses room, the 3,000 direct transfer doesn't; 13,000.00 available.
    let (_, room) = call(&app, "GET", "/api/room?as_of=2027-01-31", None).await;
    let t = &room["tfsa"];
    assert_eq!((n(&t["contributions"]), n(&t["transfers_in"]), n(&t["available"])), (1_000_00, 3_000_00, 13_000_00));

    // The CSV export keeps the day each amount moved, so it imports back as is.
    let req = Request::builder().uri("/api/export/records.csv").body(Body::empty()).unwrap();
    let csv = String::from_utf8(app.clone().oneshot(req).await.unwrap().into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    assert!(csv.contains("\n2027-01-31,TFSA,contribution,500.00,Chequing,2026-12-20\n"), "{csv}");

    // Refused, with the reason.
    let mv = |extra: Value| {
        let mut m = json!({"date": "2027-02-10", "account_id": id["RRSP"], "kind": "contribution", "cents": 100_00});
        m.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        json!({"date": "2027-02-28", "balances": [b("RRSP", 10_100_00)], "moves": [m]})
    };
    let refused = [
        (mv(json!({"employer": true, "other_account_id": id["Chequing"]})), "An employer contribution to RRSP comes from the employer, not from another account."),
        (mv(json!({"account_id": id["FHSA"]})), "Enter FHSA's balance: money moved in or out of it needs one."),
        (mv(json!({"date": "2027-03-02"})), "Money moved on 2027-03-02 is after the check-in's date (2027-02-28) (RRSP)."),
        (mv(json!({"account_id": id["Brokerage"], "other_institution": true})), "Only a registered account takes a direct transfer from another institution; Brokerage isn't one."),
        (mv(json!({"account_id": id["Chequing"]})), "Money in and out is recorded only for investment, registered and property accounts; Chequing isn't one."),
    ];
    for (body, msg) in refused {
        call(&app, "PUT", "/api/check-ins/draft", Some(body)).await;
        let (s, e) = call(&app, "POST", "/api/check-ins/draft/finish?preview=true", None).await;
        assert_eq!((s, e["error"].as_str().unwrap()), (StatusCode::BAD_REQUEST, msg));
    }

    // Discarded: nothing to finish.
    assert_eq!(call(&app, "DELETE", "/api/check-ins/draft", None).await.0, StatusCode::NO_CONTENT);
    let (s, e) = call(&app, "POST", "/api/check-ins/draft/finish", None).await;
    assert_eq!((s, e["error"].as_str().unwrap()), (StatusCode::BAD_REQUEST, "There is no open check-in."));
}
