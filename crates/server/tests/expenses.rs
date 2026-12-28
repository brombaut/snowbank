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

async fn csv(app: &Router, uri: &str, text: &str) -> (StatusCode, Value) {
    let req = Request::builder().method("POST").uri(uri).header("content-type", "text/csv").body(Body::from(text.to_owned())).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

const HISTORY: &str = "\
Date,Amount,Group,Category,Note,Type,Account
2025-01-01,\"1,400.00\",home,rent or mortgage,,variable,Chequing
2025-01-04,82.35,Food,Groceries,\"Weekly shop,
and bread\",,
2025-01-05,4.50,Food,Café,,,
2025-01-05,4.50,food,CAFÉ,,variable,
2025-01-09,0,Music,Lessons,,fixed,
2025-02-09,60.00,music,Lessons,,,
2025-02-10,-12.00,Food,Groceries,Refund,,
";

#[tokio::test]
async fn import_expense_history() {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("snowbank-expense-import-test-{}-{nanos}", std::process::id()));
    let new = |name: &str| server::app(Store::open(&dir.join(name), &dir.join(format!("{name}-backups"))).unwrap());
    let app = new("data");
    call(&app, "POST", "/api/accounts", Some(json!({"name": "Chequing", "kind": "cash", "balance": 5_000_00, "as_of": "2025-01-31"}))).await;
    let defaults = categories(&app).await;

    // Preview: 1,400.00 + 82.35 + 4.50 + 4.50 + 0 + 60.00 - 12.00 = 1,539.35.
    // Rows are lines of the file: the note on line 3 runs onto line 4.
    let (s, p) = csv(&app, "/api/imports?layout=expenses&preview=true", HISTORY).await;
    assert_eq!(s, StatusCode::OK, "{p}");
    assert_eq!((&p["from"], &p["to"], &p["saved"]), (&json!("2025-01-01"), &json!("2025-02-10"), &json!(false)));
    let e = &p["expenses"];
    assert_eq!((&e["count"], &e["total"]), (&json!(7), &json!(1_539_35)));
    assert_eq!(e["new_categories"], json!([
        {"group": "Food", "name": "Café", "fixed": false, "count": 2, "total": 9_00},
        {"group": "Music", "name": "Lessons", "fixed": true, "count": 2, "total": 60_00},
    ]));
    let flagged = |e: &Value| e["rows"].as_array().unwrap().iter().map(|r| (r["row"].as_u64().unwrap(), r["reasons"].clone())).collect::<Vec<_>>();
    assert_eq!(flagged(e), vec![(6, json!(["repeat"])), (7, json!(["zero"]))]);
    // The same rows with Windows line endings, and one further on after a blank line.
    let windows = format!("\u{feff}{}", HISTORY.replace('\n', "\r\n"));
    let (_, p) = csv(&app, "/api/imports?layout=expenses&preview=true", &windows).await;
    assert_eq!(flagged(&p["expenses"]), vec![(6, json!(["repeat"])), (7, json!(["zero"]))]);
    let (_, p) = csv(&app, "/api/imports?layout=expenses&preview=true", &windows.replace("2025-01-09", "\r\n2025-01-09")).await;
    assert_eq!(flagged(&p["expenses"]), vec![(6, json!(["repeat"])), (8, json!(["zero"]))]);
    assert_eq!(cents(&app, "").await, Vec::<i64>::new(), "a preview saves nothing");
    assert_eq!(categories(&app).await, defaults);

    // Import: every row, flagged or not. Rent keeps its own type.
    let (s, r) = csv(&app, "/api/imports?layout=expenses&name=old.csv", HISTORY).await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    assert_eq!(cents(&app, "").await, vec![-12_00, 60_00, 0, 4_50, 4_50, 82_35, 1_400_00]);
    let rent = categories(&app).await.into_iter().find(|c| c["name"] == "Rent or mortgage").unwrap();
    assert_eq!(rent["fixed"], true);
    let (_, list) = call(&app, "GET", "/api/imports", None).await;
    assert_eq!((&list[0]["layout"], &list[0]["check_ins"], &list[0]["expenses"]), (&json!("expenses"), &json!(0), &json!(7)));
    let (_, nw) = call(&app, "GET", "/api/net-worth?as_of=2025-03-31", None).await;
    assert_eq!(nw["net_worth"]["cents"], 5_000_00);

    // The same file again: every row is already recorded, none a new category.
    let (_, again) = csv(&app, "/api/imports?layout=expenses&preview=true", HISTORY).await;
    assert_eq!(again["expenses"]["new_categories"], json!([]));
    let flags = flagged(&again["expenses"]);
    assert_eq!((flags.len(), &flags[0].1, &flags[3].1), (7, &json!(["recorded"]), &json!(["recorded", "repeat"])));

    // The CSV export imports into a fresh data folder with the same expenses and types.
    let req = Request::builder().uri("/api/export/expenses.csv").body(Body::empty()).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let exported = String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    assert!(exported.starts_with("date,amount,group,category,note,type,account,one_off\n2025-01-01,1400.00,Home,Rent or mortgage,,fixed,Chequing,\n"), "{exported}");
    let copy = new("copy");
    call(&copy, "POST", "/api/accounts", Some(json!({"name": "Chequing", "kind": "cash"}))).await;
    let (s, _) = csv(&copy, "/api/imports?layout=expenses", &exported).await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(cents(&copy, "").await, cents(&app, "").await);
    assert_eq!(category(&copy, "Food", "Café").await > 0, true);

    // Undo: its expenses go, and the category nothing else uses. The café one
    // has an expense entered by hand, so both stay.
    let cafe = category(&app, "Food", "Café").await;
    call(&app, "POST", "/api/expenses", Some(json!({"date": "2025-03-01", "cents": 5_00, "category_id": cafe}))).await;
    assert_eq!(call(&app, "DELETE", &format!("/api/imports/{}", r["id"]), None).await.0, StatusCode::NO_CONTENT);
    assert_eq!(cents(&app, "").await, vec![5_00]);
    assert_eq!(category(&app, "Food", "Café").await, cafe);
    assert_eq!(categories(&app).await.len(), defaults.len() + 1);

    // Refused, with the reason and the row; nothing is saved.
    for (text, msg) in [
        ("date,amount,group\n", "The header must have the columns date, amount, group and category."),
        ("date,amount,group,category,notes\n", "“notes” is not a column of this layout (date, amount, group, category, note, type, account, one_off)."),
        ("date,amount,group,category\n", "The file has no expenses."),
        ("date,amount,group,category\n2025-01,5,Food,Groceries\n", "Row 2: “2025-01” is not a date (use YYYY-MM-DD)."),
        ("date,amount,group,category\n2025-01-01,5,Food,Groceries\n2025-01-01,five,Food,Groceries\n", "Row 3: “five” is not an amount."),
        ("date,amount,group,category\n2025-01-01,5,Food,\n", "Row 2: an expense needs a group and a category."),
        ("date,amount,group,category,type\n2025-01-01,5,Food,Tea,fixed\n2025-01-02,5,Food,Tea,variable\n",
         "Row 3: Food → Tea is variable here but fixed on row 2. A category is one or the other."),
        ("date,amount,group,category,account\n2025-01-01,5,Food,Groceries,Visa\n",
         "These accounts aren't in Snowbank: Visa. Add them first, or leave the account blank."),
    ] {
        let (s, e) = csv(&app, "/api/imports?layout=expenses", text).await;
        assert_eq!((s, &e["error"]), (StatusCode::BAD_REQUEST, &json!(msg)), "{text}");
    }
    assert_eq!(cents(&app, "").await, vec![5_00]);

    drop((app, copy));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// November 2024 to 15 March 2026: rent of 1,000.00 on the 1st of each month,
/// groceries of 100.00 on the 10th and 200.00 on the 20th, and one 600.00
/// flight on 5 February 2026.
#[tokio::test]
async fn spending_compared_with_earlier_months() {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("snowbank-spending-test-{}-{nanos}", std::process::id()));
    let app = server::app(Store::open(&dir.join("data"), &dir.join("backups")).unwrap());
    assert_eq!(call(&app, "GET", "/api/spending", None).await, (StatusCode::OK, Value::Null));

    let mut text = String::from("date,amount,group,category\n2026-02-05,600,Travel,Flights and trains\n");
    for (y, m) in (11..=12).map(|m| (2024, m)).chain((1..=12).map(|m| (2025, m))).chain((1..=3).map(|m| (2026, m))) {
        text += &format!("{y}-{m:02}-01,1000,Home,Rent or mortgage\n{y}-{m:02}-10,100,Food,Groceries\n");
        if (y, m) != (2026, 3) {
            text += &format!("{y}-{m:02}-20,200,Food,Groceries\n");
        }
    }
    assert_eq!(csv(&app, "/api/imports?layout=expenses", &text).await.0, StatusCode::CREATED);
    let get = async |q: &str| {
        let (s, r) = call(&app, "GET", &format!("/api/spending?as_of=2026-03-15&{q}"), None).await;
        assert_eq!(s, StatusCode::OK, "{r}");
        r
    };
    let f = |v: &Value| (v["amount"].as_i64().unwrap(), v["previous"].as_i64(), v["average"].as_i64());

    // February: 1,900.00, against 1,300.00 in January. The average is over the
    // full months on the chart, April 2025 to February 2026:
    // (10 x 1,300.00 + 1,900.00) / 11 = 1,354.55.
    let feb = get("period=2026-02").await;
    assert_eq!(f(&feb["total"]), (1_900_00, Some(1_300_00), Some(1_354_55)));
    assert_eq!(f(&feb["fixed"]), (1_000_00, Some(1_000_00), Some(1_000_00)));
    assert_eq!(f(&feb["variable"]), (900_00, Some(300_00), Some(354_55)));
    assert_eq!((&feb["partial"], &feb["average_from"], &feb["average_to"]), (&json!(false), &json!("2025-04-01"), &json!("2026-02-28")));
    let groups: Vec<_> = feb["groups"].as_array().unwrap().iter().map(|g| (g["group"].as_str().unwrap(), f(&g["figures"]))).collect();
    assert_eq!(groups, vec![
        ("Home", (1_000_00, Some(1_000_00), Some(1_000_00))),
        ("Travel", (600_00, Some(0), Some(54_55))),
        ("Food", (300_00, Some(300_00), Some(300_00))),
    ]);
    // The chart keeps the latest 12 months: April 2025 to March 2026.
    let columns = feb["columns"].as_array().unwrap();
    assert_eq!((columns.len(), &columns[0]["from"], &columns[11]["from"]), (12, &json!("2025-04-01"), &json!("2026-03-01")));
    assert_eq!((&columns[10]["fixed"], &columns[10]["variable"], &columns[10]["total"]), (&json!(1_000_00), &json!(900_00), &json!(1_900_00)));

    // March so far, to the 15th, against the first 15 days of the months before:
    // 1,000.00 + 100.00 each, and February's flight: 1,700.00.
    // Average: (10 x 1,100.00 + 1,700.00) / 11 = 1,154.55. The chart's line
    // is the same whichever month is chosen.
    let march = get("").await;
    assert_eq!((&march["from"], &march["to"], &march["partial"]), (&json!("2026-03-01"), &json!("2026-03-15"), &json!(true)));
    assert_eq!(f(&march["total"]), (1_100_00, Some(1_700_00), Some(1_154_55)));
    for month in ["2025-06", "2026-01", "2026-02", "2026-03"] {
        assert_eq!(get(&format!("period={month}")).await["month_average"], 1_354_55, "{month}");
    }
    // Two years by month: all 17 recorded, November 2024 to March 2026. The
    // average is (15 x 1,300.00 + 1,900.00) / 16 = 1,337.50.
    let long = get("period=2026-02&months=24").await;
    let columns = long["columns"].as_array().unwrap();
    assert_eq!((columns.len(), &columns[0]["from"], &columns[16]["from"]), (17, &json!("2024-11-01"), &json!("2026-03-01")));
    assert_eq!((&long["month_average"], &long["total"]["amount"]), (&json!(1_337_50), &json!(1_900_00)));
    assert_eq!(march["previous_to"], "2026-02-15");

    // An older month shows its own year. The first month has none before it.
    assert_eq!(f(&get("period=2024-11").await["total"]), (1_300_00, None, Some(1_300_00)));
    assert_eq!(f(&get("period=2024-12").await["total"]), (1_300_00, Some(1_300_00), Some(1_300_00)));

    // 2026 to 15 March: 1,300.00 + 1,900.00 + 1,100.00 = 4,300.00, against
    // 1,300.00 + 1,300.00 + 1,100.00 = 3,700.00 to 15 March 2025. The average
    // leaves March out: 3,200.00 / 2.
    let year = get("period=2026").await;
    assert_eq!(f(&year["total"]), (4_300_00, Some(3_700_00), Some(1_600_00)));
    assert_eq!(year["columns"].as_array().unwrap().iter().filter(|c| c["recorded"] == true).count(), 3);
    // 2024 wasn't recorded in full, so 2025 isn't compared with it.
    assert_eq!(f(&get("period=2025").await["total"]), (15_600_00, None, Some(1_300_00)));

    // All dates, by year. A year read later, with nothing recorded after
    // March, is compared to the end of March.
    let all = get("period=all").await;
    let years: Vec<_> = all["columns"].as_array().unwrap().iter().map(|c| c["total"].as_i64().unwrap()).collect();
    assert_eq!(years, vec![2_600_00, 15_600_00, 4_300_00]);
    let (_, later) = call(&app, "GET", "/api/spending?period=2026&as_of=2026-07-10", None).await;
    assert_eq!((&later["to"], f(&later["total"])), (&json!("2026-03-31"), (4_300_00, Some(3_900_00), Some(1_433_33))));

    // One group, or one category.
    assert_eq!(f(&get("period=2026-02&group=food").await["total"]), (300_00, Some(300_00), Some(300_00)));
    let rent = category(&app, "Home", "Rent or mortgage").await;
    assert_eq!(f(&get(&format!("period=2026-02&category_id={rent}")).await["total"]), (1_000_00, Some(1_000_00), Some(1_000_00)));
    assert_eq!(call(&app, "GET", "/api/spending?period=spring", None).await.0, StatusCode::BAD_REQUEST);

    // The flight marked as one-off: February still says 1,900.00 was spent, but
    // it is compared, and averaged, as the 1,300.00 of a normal month.
    let (_, flights) = call(&app, "GET", "/api/expenses?from=2026-02-05&to=2026-02-05", None).await;
    let mark = async |ids: Value, one_off: bool| call(&app, "POST", "/api/expenses/one-off", Some(json!({"ids": ids, "one_off": one_off}))).await.0;
    assert_eq!(mark(json!([flights[0]["id"], 9999]), true).await, StatusCode::NOT_FOUND);
    assert_eq!(get("period=2026-02").await, feb);
    assert_eq!(mark(json!([flights[0]["id"]]), true).await, StatusCode::NO_CONTENT);
    let normal = get("period=2026-02").await;
    assert_eq!((&normal["spent"], &normal["one_off"], f(&normal["total"])), (&json!(1_900_00), &json!(600_00), (1_300_00, Some(1_300_00), Some(1_300_00))));
    assert_eq!((&normal["month_average"], &normal["one_offs_left_out"], normal["groups"].as_array().unwrap().len()), (&json!(1_300_00), &json!(true), 2));
    let c = &normal["columns"][10];
    assert_eq!((&c["variable"], &c["one_off"], &c["total"]), (&json!(300_00), &json!(600_00), &json!(1_900_00)));
    // March to the 15th against 1,100.00 for the same days of February. 2026:
    // 4,300.00 spent, 3,700.00 of it normal, as much as in 2025.
    assert_eq!(f(&get("period=2026-03").await["total"]), (1_100_00, Some(1_100_00), Some(1_100_00)));
    let year = get("period=2026").await;
    assert_eq!((&year["spent"], f(&year["total"])), (&json!(4_300_00), (3_700_00, Some(3_700_00), Some(1_300_00))));
    assert_eq!(get("period=2025-12").await["one_off"], 0);

    // It is kept in the export, reads back, and can be taken off.
    let req = Request::builder().uri("/api/export/expenses.csv").body(Body::empty()).unwrap();
    let file = app.clone().oneshot(req).await.unwrap().into_body().collect().await.unwrap().to_bytes();
    let file = String::from_utf8(file.to_vec()).unwrap();
    assert!(file.contains("\n2026-02-05,600.00,Travel,Flights and trains,,variable,,yes\n"), "{file}");
    let copy = server::app(Store::open(&dir.join("copy"), &dir.join("copy-backups")).unwrap());
    assert_eq!(csv(&copy, "/api/imports?layout=expenses", &file).await.0, StatusCode::CREATED);
    assert_eq!(call(&copy, "GET", "/api/spending?period=2026-02&as_of=2026-03-15", None).await.1["one_off"], 600_00);
    drop(copy);
    assert_eq!(mark(json!([flights[0]["id"]]), false).await, StatusCode::NO_CONTENT);
    assert_eq!(get("period=2026-02").await, feb);

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
