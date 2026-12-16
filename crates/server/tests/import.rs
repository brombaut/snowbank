//! Scenario: importing history in the wide and long layouts, then undoing it.
//! All data is synthetic.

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
    std::env::temp_dir().join(format!("snowbank-import-test-{}-{nanos}", std::process::id()))
}

async fn send(app: &Router, method: &str, uri: &str, content_type: &str, body: String) -> (StatusCode, Value) {
    let req = Request::builder().method(method).uri(uri).header("content-type", content_type).body(Body::from(body)).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn json_call(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    send(app, method, uri, "application/json", body.map_or(String::new(), |b| b.to_string())).await
}

async fn csv(app: &Router, uri: &str, text: &str) -> (StatusCode, Value) {
    send(app, "POST", uri, "text/csv", text.to_owned()).await
}

const WIDE: &str = "\
date,TFSA,TFSA [in],Chequing,Brokerage
2025-01-31,\"10,000.00\",,\"2,000.00\",\"5,000.00\"
2025-02-28,\"10,600.00\",500,\"1,800.00\",
2025-03-31,\"10,900.00\",,\"2,100.00\",\"5,600.00\"
";

#[tokio::test]
async fn import_history() {
    let dir = temp_dir();
    let app = server::app(Store::open(&dir.join("data"), &dir.join("backups")).unwrap());
    for (name, kind) in [("TFSA", "tfsa"), ("Chequing", "cash"), ("Brokerage", "non_registered")] {
        json_call(&app, "POST", "/api/accounts", Some(json!({"name": name, "kind": kind}))).await;
    }

    // Preview: counts and no flags (TFSA +600.00 with 500.00 in is not large).
    let (s, p) = csv(&app, "/api/imports?layout=wide&preview=true", WIDE).await;
    assert_eq!(s, StatusCode::OK, "{p}");
    assert_eq!((p["check_ins"].as_i64(), p["balances"].as_i64(), p["movements"].as_i64()), (Some(3), Some(8), Some(1)));
    assert_eq!((&p["from"], &p["to"]), (&json!("2025-01-31"), &json!("2025-03-31")));
    assert_eq!(p["flags"], json!([]));
    let (_, list) = json_call(&app, "GET", "/api/check-ins", None).await;
    assert_eq!(list, json!([]), "a preview saves nothing");

    let (s, r) = csv(&app, "/api/imports?layout=wide&name=history.csv", WIDE).await;
    assert_eq!(s, StatusCode::CREATED);
    let batch = r["id"].as_i64().unwrap();

    // Feb 28: 10,600.00 + 1,800.00 + 5,000.00 (carried from Jan) = 17,400.00
    let (_, nw) = json_call(&app, "GET", "/api/net-worth?as_of=2025-02-28", None).await;
    assert_eq!(nw["net_worth"]["cents"], 17_400_00);

    // Jan 31 to Mar 31:
    //   TFSA       change 900.00, put in 500.00 (the [in] column), growth 400.00
    //   Chequing   change 100.00, all put in (cash)
    //   Brokerage  change 600.00, unsplit: the file has no in/out columns for it
    // Totals: change 1,600.00 = put in 600.00 + growth 400.00 + unsplit 600.00
    let (_, c) = json_call(&app, "GET", "/api/change?from=2025-01-31&to=2025-03-31", None).await;
    assert_eq!(
        (c["change"].as_i64(), c["put_in"].as_i64(), c["growth"].as_i64(), c["unsplit"].as_i64()),
        (Some(1_600_00), Some(600_00), Some(400_00), Some(600_00))
    );
    let brokerage = c["accounts"].as_array().unwrap().iter().find(|l| l["change"] == 600_00).unwrap();
    assert!(brokerage["put_in"].is_null() && brokerage["growth"].is_null());

    // Month by month (net worth; change = put in + growth + unsplit):
    //   Jan  17,000.00   no change: the first balances are the starting point
    //   Feb  17,400.00   +400.00 = 300.00 put in (TFSA 500.00, chequing -200.00) + 100.00 growth
    //   Mar  18,600.00   +1,200.00 = 300.00 put in (chequing) + 300.00 growth (TFSA) + 600.00 unsplit (brokerage)
    let (s, h) = json_call(&app, "GET", "/api/history?months=3&to=2025-03-31", None).await;
    assert_eq!(s, StatusCode::OK, "{h}");
    let rows: Vec<_> = h.as_array().unwrap().iter().map(|p| {
        let n = |k: &str| p[k].as_i64().unwrap();
        (p["to"].as_str().unwrap().to_owned(), n("net_worth"), n("change"), n("put_in"), n("growth"), n("unsplit"))
    }).collect();
    assert_eq!(rows, vec![
        ("2025-01-31".into(), 17_000_00, 0, 0, 0, 0),
        ("2025-02-28".into(), 17_400_00, 400_00, 300_00, 100_00, 0),
        ("2025-03-31".into(), 18_600_00, 1_200_00, 300_00, 300_00, 600_00),
    ]);
    // Savings pace: Saved in 2025 counts what was split in March, like the
    // sheet (300.00 + 300.00); the average skips March for its unsplit part.
    let (s, p) = json_call(&app, "GET", "/api/pace?as_of=2025-03-31", None).await;
    assert_eq!(s, StatusCode::OK, "{p}");
    assert_eq!((p["saved_this_year"].as_i64(), p["average"].as_i64(), p["average_months"].as_i64()), (Some(600_00), Some(300_00), Some(1)));

    // Long layout, the app's record format: April adds to the history.
    let long = "date,account,record,amount,counterpart\n\
                2025-04-30,TFSA,balance,11500.00,\n\
                2025-04-30,TFSA,contribution,400.00,\n\
                2025-04-30,chequing,balance,1700.00,\n";
    let (s, r2) = csv(&app, "/api/imports?layout=long&name=april.csv", long).await;
    assert_eq!(s, StatusCode::CREATED, "{r2}");
    // Mar 31 to Apr 30: TFSA +600.00 (400.00 in, 200.00 growth); Chequing -400.00 put in.
    let (_, c) = json_call(&app, "GET", "/api/change?from=2025-03-31&to=2025-04-30", None).await;
    assert_eq!((c["change"].as_i64(), c["put_in"].as_i64(), c["growth"].as_i64()), (Some(200_00), Some(0), Some(200_00)));

    // Each month reads the check-in closest to its last day: 3 June is
    // closer to 31 May than to 30 June, so May shows TFSA +300.00 and June
    // nothing yet.
    let (s, _) = csv(&app, "/api/imports?layout=long&name=may.csv", "date,account,record,amount\n2025-06-03,TFSA,balance,11800.00\n").await;
    assert_eq!(s, StatusCode::CREATED);
    let (_, h) = json_call(&app, "GET", "/api/history?months=2&to=2025-06-30", None).await;
    let months: Vec<_> = h.as_array().unwrap().iter().map(|p| (p["to"].as_str().unwrap().to_owned(), p["change"].as_i64().unwrap())).collect();
    assert_eq!(months, vec![("2025-05-31".into(), 300_00), ("2025-06-30".into(), 0)]);
    // No check-in near 31 July, then one on 5 August: it is closer to
    // 31 July than to 31 August, so July shows TFSA +200.00 and August nothing.
    let (s, _) = csv(&app, "/api/imports?layout=long&name=july.csv", "date,account,record,amount\n2025-08-05,TFSA,balance,12000.00\n").await;
    assert_eq!(s, StatusCode::CREATED);
    let (_, h) = json_call(&app, "GET", "/api/history?months=3&to=2025-08-31", None).await;
    let months: Vec<_> = h.as_array().unwrap().iter().map(|p| (p["to"].as_str().unwrap().to_owned(), p["change"].as_i64().unwrap())).collect();
    assert_eq!(months, vec![("2025-06-30".into(), 0), ("2025-07-31".into(), 200_00), ("2025-08-31".into(), 0)]);
    // Money moved counts in the month of the day it moved. September reads
    // the 27 September check-in; the 300.00 contributed on 29 September is
    // recorded with October's check-in but is September's, so September has
    // 500.00 in (TFSA +500.00, no growth) and October none (+500.00 growth).
    let fall = "date,account,record,amount,moved_on\n\
                2025-09-27,TFSA,balance,12500.00,\n\
                2025-09-27,TFSA,contribution,200.00,2025-09-15\n\
                2025-10-31,TFSA,balance,13000.00,\n\
                2025-10-31,TFSA,contribution,300.00,2025-09-29\n";
    let (s, r3) = csv(&app, "/api/imports?layout=long&name=fall.csv", fall).await;
    assert_eq!(s, StatusCode::CREATED, "{r3}");
    let (_, h) = json_call(&app, "GET", "/api/history?months=2&to=2025-10-31", None).await;
    let months: Vec<_> = h.as_array().unwrap().iter().map(|p| {
        let n = |k: &str| p[k].as_i64().unwrap();
        (p["to"].as_str().unwrap().to_owned(), n("change"), n("put_in"), n("growth"))
    }).collect();
    assert_eq!(months, vec![("2025-09-30".into(), 500_00, 500_00, 0), ("2025-10-31".into(), 500_00, 0, 500_00)]);

    // Refused, with the reason and the row.
    let refused = [
        ("wide", "date,TFSA,Savings,Old account\n2025-05-31,1,2,3\n",
         "These columns don't match an account: Savings, Old account. Add the accounts first, or rename the columns to match."),
        ("wide", "date,TFSA\n2025-05-31,100\n2025-06-30,\"12,34x\"\n",
         "Row 3, column “TFSA”: “12,34x” is not an amount."),
        ("wide", "date,TFSA\n31/05/2025,100\n", "Row 2: “31/05/2025” is not a date (use YYYY-MM-DD)."),
        ("wide", "date,Chequing,Chequing [in]\n2025-05-31,100,5\n",
         "Money in and out columns are only for investment, registered and property accounts; Chequing isn't one."),
        ("long", "date,account,record,amount\n2025-05-31,TFSA,deposit,5\n",
         "Row 2: “deposit” is not a record type (balance, contribution, employer_contribution, withdrawal, transfer_in, transfer_out)."),
        ("long", "date,account,record,amount\n2025-05-31,TFSA,contribution,5\n",
         "Row 2 (2025-05-31): Record TFSA's balance in this check-in along with the money moved."),
    ];
    for (layout, text, msg) in refused {
        let (s, e) = csv(&app, &format!("/api/imports?layout={layout}"), text).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{text}");
        assert_eq!(e["error"], msg);
    }

    // Export: every record as long-layout CSV, which imports into a fresh
    // data folder with the same figures.
    let req = Request::builder().uri("/api/export/records.csv").body(Body::empty()).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let exported = String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    assert!(exported.starts_with("date,account,record,amount,counterpart,moved_on\n2025-01-31,TFSA,balance,10000.00,,\n"), "{exported}");
    let dir2 = temp_dir().with_extension("copy");
    let copy = server::app(Store::open(&dir2.join("data"), &dir2.join("backups")).unwrap());
    for (name, kind) in [("TFSA", "tfsa"), ("Chequing", "cash"), ("Brokerage", "non_registered")] {
        json_call(&copy, "POST", "/api/accounts", Some(json!({"name": name, "kind": kind}))).await;
    }
    let (s, _) = csv(&copy, "/api/imports?layout=long&name=export.csv", &exported).await;
    assert_eq!(s, StatusCode::CREATED);
    for date in ["2025-02-28", "2025-04-30"] {
        let (_, a) = json_call(&app, "GET", &format!("/api/net-worth?as_of={date}"), None).await;
        let (_, b) = json_call(&copy, "GET", &format!("/api/net-worth?as_of={date}"), None).await;
        assert_eq!(a["net_worth"], b["net_worth"]);
    }
    let (_, all) = json_call(&app, "GET", "/api/export", None).await;
    assert_eq!((all["format"].as_i64(), all["accounts"].as_array().unwrap().len(), all["check_ins"].as_array().unwrap().len()), (Some(12), 3, 8));
    drop(copy);
    std::fs::remove_dir_all(&dir2).unwrap();

    // Imports are listed and can be undone as a whole.
    let (_, imports) = json_call(&app, "GET", "/api/imports", None).await;
    assert_eq!(imports.as_array().unwrap().iter().map(|i| (i["name"].clone(), i["check_ins"].clone())).collect::<Vec<_>>(),
               vec![(json!("fall.csv"), json!(2)), (json!("july.csv"), json!(1)), (json!("may.csv"), json!(1)), (json!("april.csv"), json!(1)), (json!("history.csv"), json!(3))]);
    let (s, _) = json_call(&app, "DELETE", &format!("/api/imports/{batch}"), None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (_, list) = json_call(&app, "GET", "/api/check-ins", None).await;
    assert_eq!(list.as_array().unwrap().len(), 5, "only April, May, July and the fall are left");

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
