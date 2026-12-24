//! Scenario: recording and importing pay. All data is synthetic.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use storage::Store;
use tower::ServiceExt;

async fn send(app: &Router, method: &str, uri: &str, content_type: &str, body: String) -> (StatusCode, String) {
    let req = Request::builder().method(method).uri(uri).header("content-type", content_type).body(Body::from(body)).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    (status, String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap())
}

async fn call(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let (s, t) = send(app, method, uri, "application/json", body.map_or(String::new(), |b| b.to_string())).await;
    (s, serde_json::from_str(&t).unwrap_or(Value::Null))
}

async fn csv(app: &Router, uri: &str, text: &str) -> (StatusCode, Value) {
    let (s, t) = send(app, "POST", uri, "text/csv", text.to_owned()).await;
    (s, serde_json::from_str(&t).unwrap_or(Value::Null))
}

const HISTORY: &str = "\
date,source,gross,taxable_benefits,pre_tax,taxes,post_tax,take_home,type
2025-12-15,Acme pay,\"2,500.00\",40.00,125.00,650.00,15.00,1710.00,pay
2025-12-31,Acme pay,2500.00,40.00,125.00,650.00,15.00,1700.00,
2026-01-15,Acme pay,2600.00,,130.00,680.00,,,
2026-01-15,Acme pay,2600.00,,130.00,680.00,,,Pay
2026-04-28,Tax refund,820.00,,,,,,other
";

#[tokio::test]
async fn pay_records_and_import() {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("snowbank-pay-test-{}-{nanos}", std::process::id()));
    let new = |name: &str| server::app(Store::open(&dir.join(name), &dir.join(format!("{name}-backups"))).unwrap());
    let app = new("data");
    call(&app, "POST", "/api/accounts", Some(json!({"name": "Chequing", "kind": "cash", "balance": 5_000_00, "as_of": "2025-11-30"}))).await;

    // Preview: the second row's take-home is 10.00 short of
    // 2,500.00 - 125.00 - 650.00 - 15.00 = 1,710.00; the fourth repeats the third.
    let (s, p) = csv(&app, "/api/imports?layout=pay&preview=true", HISTORY).await;
    assert_eq!(s, StatusCode::OK, "{p}");
    assert_eq!((&p["pay"]["count"], &p["from"], &p["to"]), (&json!(5), &json!("2025-12-15"), &json!("2026-04-28")));
    let flagged = |p: &Value| p["pay"]["rows"].as_array().unwrap().iter().map(|r| (r["row"].as_u64().unwrap(), r["reasons"].clone())).collect::<Vec<_>>();
    assert_eq!(flagged(&p), vec![(3, json!(["mismatch"])), (5, json!(["repeat"]))]);
    assert_eq!(call(&app, "GET", "/api/pay", None).await.1, json!([]), "a preview saves nothing");

    let (s, r) = csv(&app, "/api/imports?layout=pay&name=old.csv", HISTORY).await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    let (_, list) = call(&app, "GET", "/api/imports", None).await;
    assert_eq!((&list[0]["layout"], &list[0]["pay"], &list[0]["expenses"]), (&json!("pay"), &json!(5), &json!(0)));
    let (_, again) = csv(&app, "/api/imports?layout=pay&preview=true", HISTORY).await;
    assert_eq!(flagged(&again).len(), 5);

    // By year. 2026: 2 x 2,600.00 gross, 2 x 130.00 pre-tax, 2 x 680.00 taxes,
    // 2 x 1,790.00 take-home; the refund is apart. 2025 keeps the take-home as given.
    let years = async |app: &Router| call(app, "GET", "/api/pay/years", None).await.1;
    let before = years(&app).await;
    assert_eq!(before, json!([
        {"year": 2026, "count": 2, "gross": 5_200_00, "taxable_benefits": 0, "pre_tax": 260_00, "taxes": 1_360_00, "post_tax": 0, "take_home": 3_580_00, "other": 820_00},
        {"year": 2025, "count": 2, "gross": 5_000_00, "taxable_benefits": 80_00, "pre_tax": 250_00, "taxes": 1_300_00, "post_tax": 30_00, "take_home": 3_410_00, "other": 0},
    ]));

    // The CSV export imports into a fresh data folder with the same figures.
    let (s, exported) = send(&app, "GET", "/api/export/pay.csv", "text/csv", String::new()).await;
    assert_eq!(s, StatusCode::OK);
    assert!(exported.contains("2025-12-31,Acme pay,2500.00,40.00,125.00,650.00,15.00,1700.00,pay\n"), "{exported}");
    let copy = new("copy");
    assert_eq!(csv(&copy, "/api/imports?layout=pay", &exported).await.0, StatusCode::CREATED);
    assert_eq!(years(&copy).await, before);

    // Entered by hand: take-home is worked out unless given.
    let entry = json!({"date": "2026-05-15", "source": " Acme bonus ", "gross": 1_000_00, "taxes": 400_00});
    let (s, bonus) = call(&app, "POST", "/api/pay", Some(entry)).await;
    assert_eq!((s, &bonus["source"], &bonus["kind"], &bonus["take_home"]), (StatusCode::CREATED, &json!("Acme bonus"), &json!("pay"), &json!(600_00)));
    let uri = format!("/api/pay/{}", bonus["id"]);
    let (s, e) = call(&app, "PUT", &uri, Some(json!({"date": "2026-05-15", "source": "Acme bonus", "gross": 1_000_00, "taxes": 400_00, "take_home": 595_00}))).await;
    assert_eq!((s, &e["take_home"]), (StatusCode::OK, &json!(595_00)));
    assert_eq!(call(&app, "POST", "/api/pay", Some(json!({"date": "2026-05-15", "source": " ", "gross": 1}))).await.0, StatusCode::BAD_REQUEST);

    // Undo leaves what was entered by hand. Pay never changes net worth.
    assert_eq!(call(&app, "DELETE", &format!("/api/imports/{}", r["id"]), None).await.0, StatusCode::NO_CONTENT);
    let (_, left) = call(&app, "GET", "/api/export", None).await;
    assert_eq!((left["pay"].as_array().unwrap().len(), &left["pay"][0]["id"]), (1, &bonus["id"]));
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2026-12-31", None).await;
    assert_eq!(nw["net_worth"]["cents"], 5_000_00);
    assert_eq!(call(&app, "DELETE", &uri, None).await.0, StatusCode::NO_CONTENT);
    assert_eq!(call(&app, "DELETE", &uri, None).await.0, StatusCode::NOT_FOUND);

    for (text, msg) in [
        ("date,source\n", "The header must have the columns date, source and gross."),
        ("date,source,gross,net\n", "“net” is not a column of this layout (date, source, gross, taxable_benefits, pre_tax, taxes, post_tax, take_home, type)."),
        ("date,source,gross\n", "The file has no pay."),
        ("date,source,gross\n2025-01-15,Acme,\n", "Row 2: “” is not an amount."),
        ("date,source,gross,type\n2025-01-15,Acme,5,gift\n", "Row 2: “gift” is not a type (pay or other)."),
    ] {
        let (s, e) = csv(&app, "/api/imports?layout=pay", text).await;
        assert_eq!((s, &e["error"]), (StatusCode::BAD_REQUEST, &json!(msg)), "{text}");
    }

    drop((app, copy));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn pay_compared_with_the_year_before() {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("snowbank-pay-report-test-{}-{nanos}", std::process::id()));
    let app = server::app(Store::open(&dir.join("data"), &dir.join("backups")).unwrap());
    assert_eq!(call(&app, "GET", "/api/pay/report?year=2026", None).await.1, Value::Null);

    // Paid on the 15th and 28th: 1,000.00 through 2025, 1,100.00 from January to
    // 15 March 2026. A tax refund is not pay.
    let mut text = String::from("date,source,gross,pre_tax,taxes,post_tax,type\n2026-02-20,Refund,500,,,,other\n");
    for m in 1..=12 {
        text += &format!("2025-{m:02}-15,Acme,1000,30,250,20,\n2025-{m:02}-28,Acme,1000,30,250,20,\n");
    }
    for d in ["01-15", "01-28", "02-15", "02-28", "03-15"] {
        text += &format!("2026-{d},Acme,1100,30,300,20,\n");
    }
    assert_eq!(csv(&app, "/api/imports?layout=pay", &text).await.0, StatusCode::CREATED);
    let get = async |q: &str| call(&app, "GET", &format!("/api/pay/report?{q}"), None).await.1;

    // On 20 March: 5 pays against the 5 up to 20 March 2025.
    // Kept: 5 x 750 / 5,500 = 68.2%, against 700 / 1,000 = 70%.
    let r = get("year=2026&as_of=2026-03-20").await;
    assert_eq!((&r["to"], &r["previous_to"]), (&json!("2026-03-20"), &json!("2025-03-20")));
    assert_eq!(r["total"], json!({"gross": 5_500_00, "take_home": 3_750_00, "taxes": 1_500_00, "deductions": 250_00, "kept": 68.2}));
    assert_eq!(r["previous"], json!({"gross": 5_000_00, "take_home": 3_500_00, "taxes": 1_250_00, "deductions": 250_00, "kept": 70.0}));
    let columns = r["columns"].as_array().unwrap();
    assert_eq!((columns.len(), &columns[2]["split"]["gross"], &columns[2]["recorded"]), (12, &json!(1_100_00), &json!(true)));
    assert_eq!((&columns[3]["split"]["kept"], &columns[3]["recorded"]), (&Value::Null, &json!(false)));

    // In December with nothing recorded since: through the end of March, 6 pays the year before.
    let r = get("year=2026&as_of=2026-12-24").await;
    assert_eq!((&r["to"], &r["previous"]["gross"]), (&json!("2026-03-31"), &json!(6_000_00)));

    // The first year has nothing before it. All years: a column for each.
    let r = get("year=2025&as_of=2026-12-24").await;
    assert_eq!((&r["total"]["gross"], &r["previous"]), (&json!(24_000_00), &Value::Null));
    let r = get("as_of=2026-12-24").await;
    let gross: Vec<_> = r["columns"].as_array().unwrap().iter().map(|c| c["split"]["gross"].clone()).collect();
    assert_eq!((gross, &r["total"]["gross"], &r["previous"]), (vec![json!(24_000_00), json!(5_500_00)], &json!(29_500_00), &Value::Null));

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
