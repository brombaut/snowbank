//! Scenario: recording expenses and editing their categories. All data is synthetic.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use storage::Store;
use tower::ServiceExt;

async fn call(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let req = Request::builder().method(method).uri(uri).header("content-type", "application/json")
        .body(body.map_or(Body::empty(), |b| Body::from(b.to_string()))).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn categories(app: &Router) -> Vec<Value> {
    call(app, "GET", "/api/categories", None).await.1.as_array().unwrap().clone()
}

async fn category(app: &Router, group: &str, name: &str) -> i64 {
    categories(app).await.iter().find(|c| c["group"] == group && c["name"] == name)
        .unwrap_or_else(|| panic!("no category {group} → {name}"))["id"].as_i64().unwrap()
}

async fn cents(app: &Router, query: &str) -> Vec<i64> {
    let (s, r) = call(app, "GET", &format!("/api/expenses{query}"), None).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    r.as_array().unwrap().iter().map(|e| e["cents"].as_i64().unwrap()).collect()
}

#[tokio::test]
async fn expenses_and_categories() {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("snowbank-expenses-test-{}-{nanos}", std::process::id()));
    let open = || server::app(Store::open(&dir.join("data"), &dir.join("backups")).unwrap());
    let app = open();

    let (_, account) = call(&app, "POST", "/api/accounts", Some(json!({"name": "Chequing", "kind": "cash", "balance": 5_000_00, "as_of": "2026-01-31"}))).await;
    let (_, worth) = call(&app, "GET", "/api/net-worth?as_of=2026-03-31", None).await;

    // The starting set: rent is fixed, groceries vary.
    let (rent, groceries) = (category(&app, "Home", "Rent or mortgage").await, category(&app, "Food", "Groceries").await);
    let fixed = |all: &[Value], id: i64| all.iter().find(|c| c["id"] == id).unwrap()["fixed"].clone();
    let all = categories(&app).await;
    assert_eq!((fixed(&all, rent), fixed(&all, groceries)), (json!(true), json!(false)));

    // A new category joins the existing group whatever its capitals; a second one alike is refused.
    let (s, bakery) = call(&app, "POST", "/api/categories", Some(json!({"group": "food ", "name": " Bakery"}))).await;
    assert_eq!((s, &bakery["group"], &bakery["name"], &bakery["fixed"]), (StatusCode::CREATED, &json!("Food"), &json!("Bakery"), &json!(false)));
    let bakery = bakery["id"].as_i64().unwrap();
    let (s, e) = call(&app, "POST", "/api/categories", Some(json!({"group": "Food", "name": "BAKERY"}))).await;
    assert_eq!((s, &e["error"]), (StatusCode::BAD_REQUEST, &json!("Food already has a category named BAKERY.")));

    // Expenses, one of them a refund; a note and an account are optional.
    let add = |body: Value| call(&app, "POST", "/api/expenses", Some(body));
    add(json!({"date": "2026-02-01", "cents": 1_400_00, "category_id": rent, "account_id": account["id"]})).await;
    let (s, food) = add(json!({"date": "2026-02-14", "cents": 82_35, "category_id": groceries, "note": " Weekly shop "})).await;
    assert_eq!((s, &food["note"], &food["account_id"]), (StatusCode::CREATED, &json!("Weekly shop"), &Value::Null));
    add(json!({"date": "2026-02-28", "cents": -12_00, "category_id": groceries, "note": ""})).await;
    let (_, bread) = add(json!({"date": "2026-03-01", "cents": 6_50, "category_id": bakery})).await;
    for wrong in [json!({"date": "2026-03-01", "cents": 1, "category_id": 9999}), json!({"date": "2026-03-01", "cents": 1, "category_id": rent, "account_id": 9999})] {
        assert_eq!(add(wrong).await.0, StatusCode::BAD_REQUEST);
    }

    // Newest first; both ends of a period count.
    assert_eq!(cents(&app, "").await, vec![6_50, -12_00, 82_35, 1_400_00]);
    assert_eq!(cents(&app, "?from=2026-02-01&to=2026-02-28").await, vec![-12_00, 82_35, 1_400_00]);
    assert_eq!(cents(&app, &format!("?category_id={groceries}")).await, vec![-12_00, 82_35]);
    assert_eq!(call(&app, "GET", "/api/expenses?from=2026-03-01&to=2026-02-01", None).await.0, StatusCode::BAD_REQUEST);

    // Editing replaces the whole expense: the note left out is removed.
    let uri = format!("/api/expenses/{}", food["id"]);
    let (s, e) = call(&app, "PUT", &uri, Some(json!({"date": "2026-02-15", "cents": 83_35, "category_id": groceries}))).await;
    assert_eq!((s, &e["cents"], &e["note"]), (StatusCode::OK, &json!(83_35), &Value::Null));

    // A category with expenses is deleted only by moving them.
    let (s, e) = call(&app, "DELETE", &format!("/api/categories/{bakery}"), None).await;
    assert_eq!((s, &e["error"]), (StatusCode::BAD_REQUEST, &json!("Bakery has 1 expense. Choose a category to move them to.")));
    assert_eq!(call(&app, "DELETE", &format!("/api/categories/{bakery}?move_to={bakery}"), None).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call(&app, "DELETE", &format!("/api/categories/{bakery}?move_to={groceries}"), None).await.0, StatusCode::NO_CONTENT);
    assert_eq!(cents(&app, &format!("?category_id={groceries}")).await, vec![6_50, -12_00, 83_35]);

    // Editing a category, and renaming a group. Joining two groups that each
    // have a category of the same name is refused, and changes nothing.
    let (s, c) = call(&app, "PATCH", &format!("/api/categories/{groceries}"), Some(json!({"fixed": true}))).await;
    assert_eq!((s, &c["name"], &c["fixed"]), (StatusCode::OK, &json!("Groceries"), &json!(true)));
    let rename = |from: &str, to: &str| call(&app, "POST", "/api/categories/rename-group", Some(json!({"from": from, "to": to})));
    assert_eq!(rename("Food", "Eating").await.0, StatusCode::OK);
    assert_eq!(category(&app, "Eating", "Groceries").await, groceries);
    assert_eq!(rename("Food", "Eating").await.0, StatusCode::NOT_FOUND);
    assert_eq!(rename("Eating", "EATING").await.0, StatusCode::OK);
    call(&app, "POST", "/api/categories", Some(json!({"group": "Home", "name": "Groceries"}))).await;
    let before = categories(&app).await;
    assert_eq!(rename("EATING", "Home").await.0, StatusCode::BAD_REQUEST);
    assert_eq!(categories(&app).await, before);

    let uri = format!("/api/expenses/{}", bread["id"]);
    assert_eq!(call(&app, "DELETE", &uri, None).await.0, StatusCode::NO_CONTENT);
    assert_eq!(call(&app, "DELETE", &uri, None).await.0, StatusCode::NOT_FOUND);

    // Expenses never change net worth, even with an account.
    assert_eq!(call(&app, "GET", "/api/net-worth?as_of=2026-03-31", None).await.1, worth);

    // Kept after a restart, with the edited categories, and in the JSON export.
    drop(app);
    let app = open();
    assert_eq!(categories(&app).await, before);
    let (_, export) = call(&app, "GET", "/api/export", None).await;
    assert_eq!(export["categories"], json!(before));
    assert_eq!(export["expenses"].as_array().unwrap().len(), 3);

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
