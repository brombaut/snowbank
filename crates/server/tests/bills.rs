//! Scenario: recurring bills fill themselves in, without doubling what is
//! entered or imported. All data is synthetic.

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
async fn recurring_bills() {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("snowbank-bills-test-{}-{nanos}", std::process::id()));
    let app = server::app(Store::open(&dir.join("data"), &dir.join("backups")).unwrap());
    let call = async |method: &str, uri: &str, body: Value| send(&app, method, uri, "application/json", body.to_string()).await;
    let get = async |uri: &str| send(&app, "GET", uri, "", String::new()).await.1;
    let fill = async |today: &str| call("POST", &format!("/api/bills/fill?as_of={today}"), json!({})).await.1["filled"].clone();
    // Date, amount and whether confirmed, newest first.
    let of = async |category: &Value| -> Vec<(String, i64, bool)> {
        let all = get(&format!("/api/expenses?category_id={category}")).await;
        all.as_array().unwrap().iter().map(|e| (e["date"].as_str().unwrap().into(), e["cents"].as_i64().unwrap(), e["confirmed"].as_bool().unwrap())).collect()
    };
    let row = |date: &str, cents: i64, confirmed: bool| (date.to_owned(), cents, confirmed);

    // Rent and a phone each month from October to December 2025. The gym stopped
    // in September, groceries vary, and internet was recorded twice in November.
    let history = "date,amount,group,category,note\n\
        2025-10-01,1400,Home,Rent or mortgage,\n2025-11-01,1400,Home,Rent or mortgage,\n2025-12-01,1400,Home,Rent or mortgage,\n\
        2025-10-31,50,Home,Phone,Acme\n2025-11-30,52,Home,Phone,acme\n2025-12-31,51,Home,Phone,Acme\n\
        2025-07-02,40,Health,Gym,\n2025-08-02,40,Health,Gym,\n2025-09-02,40,Health,Gym,\n\
        2025-10-05,60,Home,Internet,\n2025-11-05,60,Home,Internet,\n2025-11-06,60,Home,Internet,\n2025-12-05,60,Home,Internet,\n\
        2025-10-04,90,Food,Groceries,\n2025-11-04,90,Food,Groceries,\n2025-12-04,90,Food,Groceries,\n";
    let import = async |text: &str, preview: bool| send(&app, "POST", &format!("/api/imports?layout=expenses&preview={preview}"), "text/csv", text.into()).await.1;
    import(history, false).await;
    let categories = get("/api/categories").await;
    let id = |name: &str| categories.as_array().unwrap().iter().find(|c| c["name"] == name).unwrap()["id"].clone();
    let (rent, phone, insurance) = (id("Rent or mortgage"), id("Phone"), id("Home insurance"));

    // Only rent and the phone are suggested, a month after the last of each.
    let suggested = get("/api/bills?as_of=2026-01-15").await["suggested"].clone();
    assert_eq!(suggested, json!([
        {"category_id": phone, "note": "Acme", "account_id": null, "cents": 51_00, "months": 1, "next": "2026-01-31"},
        {"category_id": rent, "note": null, "account_id": null, "cents": 1_400_00, "months": 1, "next": "2026-01-01"},
    ]));
    for b in suggested.as_array().unwrap() {
        assert_eq!(call("POST", "/api/bills?as_of=2026-01-15", b.clone()).await.0, StatusCode::CREATED);
    }
    // A yearly bill, and entries that make no sense.
    let yearly = json!({"category_id": insurance, "cents": 300_00, "months": 12, "next": "2026-02-10"});
    assert_eq!(call("POST", "/api/bills?as_of=2026-01-15", yearly.clone()).await.0, StatusCode::CREATED);
    for (field, value) in [("cents", json!(0)), ("months", json!(13)), ("next", json!("2006-02-10")), ("category_id", json!(9999))] {
        let mut wrong = yearly.clone();
        wrong[field] = value;
        assert_eq!(call("POST", "/api/bills?as_of=2026-01-15", wrong).await.0, StatusCode::BAD_REQUEST, "{field}");
    }
    let bills = get("/api/bills?as_of=2026-01-15").await;
    assert_eq!((bills["bills"].as_array().unwrap().len(), &bills["suggested"]), (3, &json!([])));

    // On 15 January only rent is due, once however often it is asked. It counts
    // as spent before it is confirmed.
    assert_eq!((fill("2026-01-15").await, fill("2026-01-15").await), (json!(1), json!(0)));
    assert_eq!(of(&rent).await[0], row("2026-01-01", 1_400_00, false));
    assert_eq!(get("/api/spending?period=2026-01&as_of=2026-01-15").await["total"]["amount"], json!(1_400_00));

    // Confirmed at a new amount, which the next ones use.
    let first = get(&format!("/api/expenses?category_id={rent}")).await[0].clone();
    let (s, e) = call("POST", &format!("/api/expenses/{}/confirm", first["id"]), json!({"cents": 1_450_00})).await;
    assert_eq!((s, &e["cents"], &e["confirmed"], &e["bill_id"]), (StatusCode::OK, &json!(1_450_00), &json!(true), &first["bill_id"]));

    // February's rent is entered by hand first, on another day: it isn't doubled.
    // The phone falls on 31 January, 28 February and again 31 March. By 31 March:
    // rent for March, the phone three times, the insurance once.
    call("POST", "/api/expenses", json!({"date": "2026-02-03", "cents": 1_450_00, "category_id": rent})).await;
    assert_eq!(fill("2026-03-31").await, json!(5));
    assert_eq!(of(&rent).await[..3], [row("2026-03-01", 1_450_00, false), row("2026-02-03", 1_450_00, true), row("2026-01-01", 1_450_00, true)]);
    assert_eq!(of(&phone).await[..3], [row("2026-03-31", 51_00, false), row("2026-02-28", 51_00, false), row("2026-01-31", 51_00, false)]);
    assert_eq!(of(&insurance).await, [row("2026-02-10", 300_00, false)]);
    let next: Vec<Value> = get("/api/bills").await["bills"].as_array().unwrap().iter().map(|b| b["next"].clone()).collect();
    assert_eq!(next, [json!("2026-04-01"), json!("2026-04-30"), json!("2027-02-10")]);

    // Editing confirms too. An earlier one doesn't change the bill's amount.
    let phones = get(&format!("/api/expenses?category_id={phone}")).await;
    call("PUT", &format!("/api/expenses/{}", phones[2]["id"]), json!({"date": "2026-01-31", "cents": 70_00, "category_id": phone, "note": "Acme"})).await;
    assert_eq!(of(&phone).await[2], row("2026-01-31", 70_00, true));
    let phone_bill = || async { get("/api/bills").await["bills"].as_array().unwrap().iter().find(|b| b["category_id"] == phone).unwrap().clone() };
    assert_eq!(phone_bill().await["cents"], json!(51_00));

    // One that is deleted doesn't come back.
    call("DELETE", &format!("/api/expenses/{}", phones[0]["id"]), json!({})).await;
    assert_eq!(fill("2026-03-31").await, json!(0));

    // Importing March flags the row a bill filled in, though the amount differs.
    let file = "date,amount,group,category,note\n2026-03-02,1500,Home,Rent or mortgage,\n2026-03-02,30,Food,Groceries,\n";
    let rows = import(file, true).await["expenses"]["rows"].clone();
    assert_eq!((rows.as_array().unwrap().len(), &rows[0]["row"], &rows[0]["reasons"]), (1, &json!(2), &json!(["bill"])));

    // A category's bills move with it. A deleted bill leaves its expenses.
    let (_, e) = call("DELETE", &format!("/api/categories/{insurance}"), json!({})).await;
    assert_eq!(e["error"], "Home insurance has 1 expense and 1 bill. Choose a category to move them to.");
    assert_eq!(call("DELETE", &format!("/api/categories/{insurance}?move_to={rent}"), json!({})).await.0, StatusCode::NO_CONTENT);
    let bill = phone_bill().await;
    let mut entry = json!({"category_id": phone, "note": "Acme", "cents": 55_00, "months": 1, "next": bill["next"]});
    let uri = format!("/api/bills/{}?as_of=2026-03-31", bill["id"]);
    assert_eq!(call("PUT", &uri, entry.clone()).await.0, StatusCode::OK);
    // The 31st is still its day: 30 April, then 31 May.
    assert_eq!(fill("2026-05-31").await, json!(4));
    assert_eq!(of(&phone).await[..2], [row("2026-05-31", 55_00, false), row("2026-04-30", 55_00, false)]);
    entry["next"] = json!("2026-06-15");
    assert_eq!(call("PUT", &uri, entry).await.1["next"], json!("2026-06-15"));
    let kept = of(&phone).await;
    assert_eq!(call("DELETE", &uri, json!({})).await.0, StatusCode::NO_CONTENT);
    assert_eq!(call("DELETE", &uri, json!({})).await.0, StatusCode::NOT_FOUND);
    assert_eq!((fill("2026-06-30").await, of(&phone).await), (json!(1), kept));
    assert_eq!(get("/api/export").await["bills"].as_array().unwrap().len(), 2);

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
