//! Scenario: pay, expenses and contributions together. All data is synthetic.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use storage::Store;
use tower::ServiceExt;

async fn send(app: &Router, method: &str, uri: &str, kind: &str, body: String) -> (StatusCode, Value) {
    let req = Request::builder().method(method).uri(uri).header("content-type", kind).body(Body::from(body)).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    (status, serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap_or(Value::Null))
}

#[tokio::test]
async fn cash_flow() {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("snowbank-cash-flow-test-{}-{nanos}", std::process::id()));
    let app = server::app(Store::open(&dir.join("data"), &dir.join("backups")).unwrap());
    let post = async |uri: &str, body: Value| {
        let (s, r) = send(&app, "POST", uri, "application/json", body.to_string()).await;
        assert!(s.is_success(), "{r}");
        r
    };
    let get = async |q: &str| send(&app, "GET", &format!("/api/cash-flow?as_of=2026-03-20&{q}"), "", String::new()).await.1;
    assert_eq!(get("").await, Value::Null);

    let mut ids = vec![];
    for (name, kind) in [("TFSA", "tfsa"), ("Group RRSP", "rrsp"), ("Chequing", "cash")] {
        ids.push(post("/api/accounts", json!({"name": name, "kind": kind, "balance": 1_000_00, "as_of": "2024-12-31"})).await["id"].clone());
    }
    // Each month of 2025 and January 2026: 300.00 to the TFSA and 200.00 to the
    // RRSP, half of it the employer's. February, checked in on 1 March: 800.00 to
    // the TFSA instead, and 100.00 taken out. Chequing doesn't count.
    let (mut tfsa, mut rrsp) = (1_000_00, 1_000_00);
    for i in 0..14 {
        let (y, m) = (2025 + i / 12, i % 12 + 1);
        let (date, day) = if i == 13 { ("2026-03-01".into(), "2026-02-10".into()) } else { (format!("{y}-{m:02}-28"), format!("{y}-{m:02}-10")) };
        let put = if i == 13 { 800_00 } else { 300_00 };
        let mut moves = vec![
            json!({"account_id": ids[0], "kind": "contribution", "cents": put, "date": day}),
            json!({"account_id": ids[1], "kind": "contribution", "cents": 100_00, "date": day}),
            json!({"account_id": ids[1], "kind": "contribution", "cents": 100_00, "date": day, "employer": true}),
        ];
        tfsa += put;
        rrsp += 200_00;
        if i == 13 {
            moves.push(json!({"account_id": ids[0], "kind": "withdrawal", "cents": 100_00, "date": day}));
            tfsa -= 100_00;
        }
        let balances = json!([{"account_id": ids[0], "cents": tfsa}, {"account_id": ids[1], "cents": rrsp}, {"account_id": ids[2], "cents": 1_000_00 + i * 50_00}]);
        post("/api/check-ins", json!({"date": date, "balances": balances, "movements": moves})).await;
    }

    // Paid 2,400.00 a month with 100.00 of benefits: 100.00 off for the RRSP,
    // 500.00 of taxes, 1,800.00 of it kept, and of March so far, 50.00 of it other deductions. 1,500.00 spent a month, 2,000.00 in February, which
    // also had a refund. An expense before the first pay is left out.
    let mut pay = String::from("date,source,gross,taxable_benefits,pre_tax,taxes,type\n2026-02-20,Refund,500,,,,other\n2026-03-15,Acme,1200,50,50,250,\n");
    let mut spent = String::from("date,amount,group,category\n2024-12-05,999,Food,Groceries\n2026-02-07,500,Travel,Hotels\n2026-03-02,400,Food,Groceries\n");
    for i in 0..14 {
        let ym = format!("{}-{:02}", 2025 + i / 12, i % 12 + 1);
        pay += &format!("{ym}-28,Acme,2400,100,100,500,\n");
        spent += &format!("{ym}-01,1500,Home,Rent or mortgage\n");
    }
    for (layout, text) in [("pay", pay), ("expenses", spent)] {
        let (s, r) = send(&app, "POST", &format!("/api/imports?layout={layout}"), "text/csv", text).await;
        assert_eq!(s, StatusCode::CREATED, "{r}");
    }

    // The last month that is over: 700.00 + 200.00 invested of 2,500.00 is 36%;
    // 100.00 of the 800.00 that isn't the employer's came off pay, so 1,800.00 +
    // 500.00 - 2,000.00 - 700.00 is 400.00 more than came in. Income of 2,900.00 =
    // 500.00 + 0.00 + 2,000.00 + 800.00 - 400.00.
    let feb = get("").await;
    assert_eq!((&feb["from"], &feb["to"], &feb["partial"]), (&json!("2026-02-01"), &json!("2026-02-28"), &json!(false)));
    assert_eq!(feb["total"], json!({
        "gross": 2_500_00, "take_home": 1_800_00, "other": 500_00, "spent": 2_000_00, "invested": 900_00, "employer": 100_00,
        "income": 2_900_00, "taxes": 500_00, "deductions": 0, "own": 800_00, "payroll": 100_00, "left": -400_00,
        "by_kind": [{"kind": "tfsa", "cents": 700_00}, {"kind": "rrsp", "cents": 200_00}], "rate": 36.0,
    }));
    // January: 500.00 of 2,500.00 is 20%; 1,800.00 - 1,500.00 - 300.00 leaves nothing.
    assert_eq!((&feb["previous"]["rate"], &feb["previous"]["left"], &feb["previous_from"]), (&json!(20.0), &json!(0), &json!("2026-01-01")));
    // The chart: April 2025 to March 2026; March isn't over, so the average is over
    // 11 months: invested (10 x 500 + 900) / 11 = 536.36, 21.5% of 2,500.00;
    // spent (10 x 1,500 + 2,000) / 11 = 1,545.45.
    let months = feb["columns"].as_array().unwrap();
    assert_eq!((months.len(), &months[0]["from"], &months[11]["partial"]), (12, &json!("2025-04-01"), &json!(true)));
    assert_eq!((&feb["average"]["invested"], &feb["average"]["rate"], &feb["average"]["spent"]), (&json!(536_36), &json!(21.5), &json!(1_545_45)));
    assert_eq!((&feb["average_from"], &feb["average_to"]), (&json!("2025-04-01"), &json!("2026-02-28")));

    // March so far has nothing fair to compare with but the average. Its 50.00
    // off pay before tax isn't matched by a contribution: a deduction.
    let march = get("period=2026-03").await;
    assert_eq!((&march["partial"], &march["total"]["take_home"], &march["total"]["deductions"], &march["previous"]), (&json!(true), &json!(900_00), &json!(50_00), &Value::Null));

    // 2026: January and February against the same two months of 2025.
    // (500 + 900) / 5,000 = 28%.
    let y = get("period=2026").await;
    assert_eq!((&y["to"], &y["total"]["invested"], &y["total"]["rate"], &y["total"]["spent"]), (&json!("2026-02-28"), &json!(1_400_00), &json!(28.0), &json!(3_500_00)));
    assert_eq!((&y["previous_to"], &y["previous"]["invested"], &y["previous"]["rate"]), (&json!("2025-02-28"), &json!(1_000_00), &json!(20.0)));
    let y = get("period=2025").await;
    assert_eq!((&y["total"]["left"], &y["previous"], y["columns"].as_array().unwrap().len()), (&json!(0), &Value::Null, 12));

    // All dates, by year: 12 x 1,500.00 spent in 2025, then 3,500.00 and 400.00 so far in March.
    let all = get("period=all").await;
    let years: Vec<_> = all["columns"].as_array().unwrap().iter().map(|c| (c["from"].clone(), c["partial"].clone(), c["flow"]["spent"].clone())).collect();
    assert_eq!(years, [(json!("2025-01-01"), json!(false), json!(18_000_00)), (json!("2026-01-01"), json!(true), json!(3_900_00))]);

    // Every month, and a month without pay.
    assert_eq!(get("months=1200").await["columns"].as_array().unwrap().len(), 15);
    assert_eq!(get("period=2024-12").await, Value::Null);

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
