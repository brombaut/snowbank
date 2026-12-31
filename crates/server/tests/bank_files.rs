//! Scenario: bank files are read, sorted over more than one sitting, saved as
//! expenses and undone. All data is synthetic.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use storage::Store;
use tower::ServiceExt;

async fn call(app: &Router, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder().method(method).uri(uri).header("content-type", "application/json").body(Body::from(body.to_string())).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    (status, serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap_or(Value::Null))
}

fn app(name: &str) -> Router {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("snowbank-{name}-test-{}-{nanos}", std::process::id()));
    server::app(Store::open(&dir.join("data"), &dir.join("backups")).unwrap())
}

#[tokio::test]
async fn reads_the_ways_banks_write_files() {
    let app = app("bank-read");
    let read = async |text: &str| call(&app, "POST", "/api/bank-files?preview=true", json!({"name": "f.csv", "text": text})).await;
    let rows = |r: &Value| -> Vec<(String, i64, String)> {
        assert_eq!(r["problem"], Value::Null, "{r}");
        r["rows"].as_array().unwrap().iter().map(|r| (r["date"].as_str().unwrap().into(), r["cents"].as_i64().unwrap(), r["label"].as_str().unwrap().into())).collect()
    };
    let expected = vec![("2026-12-03".to_owned(), 45_67, "CORNER SHOP 12".to_owned()), ("2026-12-14".to_owned(), -1_200_50, "PAYMENT".to_owned())];

    for (what, text) in [
        ("spending positive", "Date,Description,Amount\n2026-12-03,CORNER  SHOP 12,45.67\n2026-12-14,PAYMENT,\"-1,200.50\"\n"),
        ("two columns, no header, a balance", "12/03/2026,CORNER SHOP 12,45.67,,500.00\n12/14/2026,PAYMENT,,1200.50,1700.50\n"),
        ("two named columns, another order", "Transaction Date,Posted Date,Card No.,Description,Debit,Credit\n2026-12-03,2026-12-04,1234,CORNER SHOP 12,45.67,\n2026-12-14,2026-12-15,1234,PAYMENT,,1200.50\n"),
        ("lines above the header", "Following data is valid as of 2026-12-31\n\nDate,Amount,Description\n20261203,45.67,CORNER SHOP 12\n20261214,-1200.50,PAYMENT\n"),
        ("French, semicolons and decimal commas", "\u{feff}Date;Libellé;Montant\n2026/12/03;CORNER SHOP 12;45,67\n2026/12/14;PAYMENT;-1\u{a0}200,50 $\n"),
        ("months in words", "Date,Description,Amount\n\"December 3, 2026\",CORNER SHOP 12,$45.67\n\"Dec 14, 2026\",PAYMENT,($1200.50)\n"),
    ] {
        let (status, r) = read(text).await;
        assert_eq!(status, StatusCode::OK, "{what}: {r}");
        assert_eq!(rows(&r), expected, "{what}");
    }

    // Mostly negative amounts are spending.
    let (_, r) = read("Date,Description,Amount\n2026-12-01,A,-1.00\n2026-12-02,B,-2.00\n2026-12-03,C,3.00\n").await;
    assert_eq!((&r["columns"]["spent_negative"], rows(&r)[0].1), (&json!(true), 1_00));

    // Dates that can be read two ways offer both.
    let text = "Date,Description,Amount\n03/12/2026,A,1.00\n04/12/2026,B,2.00\n";
    let (_, r) = read(text).await;
    assert_eq!(r["date_formats"], json!(["%m/%d/%Y", "%d/%m/%Y"]));
    let mut columns = r["columns"].clone();
    columns["date_format"] = json!("%d/%m/%Y");
    let (_, r) = call(&app, "POST", "/api/bank-files?preview=true", json!({"name": "f.csv", "text": text, "columns": columns})).await;
    assert_eq!(r["from"], "2026-12-03");
    // Saved, that choice is used for the next file with this header.
    assert_eq!(call(&app, "POST", "/api/bank-files", json!({"name": "f.csv", "text": text, "columns": columns})).await.0, StatusCode::CREATED);
    assert_eq!(read("Date,Description,Amount\n05/12/2026,C,1.00\n").await.1["from"], "2026-12-05");

    // A label can join columns, in the order given.
    let two = "Date,Description,City,Amount\n2026-12-03,SHOP  1,Montreal QC ,1.00\n2026-12-04,SHOP 2,,2.00\n";
    let mut joined = read(two).await.1["columns"].clone();
    assert_eq!(joined["labels"], json!([1]));
    joined["labels"] = json!([2, 1]);
    let (_, r) = call(&app, "POST", "/api/bank-files?preview=true", json!({"name": "f.csv", "text": two, "columns": joined})).await;
    assert_eq!((rows(&r)[0].2.as_str(), rows(&r)[1].2.as_str()), ("Montreal QC SHOP 1", "SHOP 2"));
    for (labels, problem) in [(json!([]), "Choose a column for the label."), (json!([1, 1]), "Choose a different column for each.")] {
        joined["labels"] = labels;
        let (_, r) = call(&app, "POST", "/api/bank-files?preview=true", json!({"name": "f.csv", "text": two, "columns": joined})).await;
        assert_eq!(r["problem"], problem);
    }

    // Columns that don't work say why, and can't be saved.
    columns["amount"] = json!(1);
    columns["labels"] = json!([2]);
    let wrong = json!({"name": "f.csv", "text": text, "columns": columns});
    let (status, r) = call(&app, "POST", "/api/bank-files?preview=true", wrong.clone()).await;
    assert_eq!((status, &r["problem"], &r["count"]), (StatusCode::OK, &json!("Row 2: “A” isn't an amount."), &json!(0)));
    assert_eq!(call(&app, "POST", "/api/bank-files", wrong).await.0, StatusCode::BAD_REQUEST);
    let (_, r) = read("Date,Description,Amount\n2026-12-01,A,1.00\nsoon,B,2.00\n").await;
    assert!(r["problem"].as_str().unwrap().contains("Row 3: “soon”"), "{r}");
    for text in ["", "Date,Amount\n2026-12-01,1.00\n", "Date,Description,Amount\n"] {
        assert_eq!(read(text).await.0, StatusCode::BAD_REQUEST, "{text}");
    }
}

#[tokio::test]
async fn sorts_saves_and_undoes() {
    let app = app("bank-sort");
    let get = async |uri: &str| call(&app, "GET", uri, Value::Null).await.1;
    let post = async |uri: &str, body: Value| call(&app, "POST", uri, body).await;
    let categories = get("/api/categories").await;
    let id = |name: &str| categories.as_array().unwrap().iter().find(|c| c["name"] == name).unwrap()["id"].clone();
    let (groceries, phone, internet, rent) = (id("Groceries"), id("Phone"), id("Internet"), id("Rent or mortgage"));
    let card = post("/api/accounts", json!({"name": "Card", "kind": "credit_card"})).await.1["id"].clone();

    // By 28 December: a phone bill filled in at 50.00, an internet bill due on the 30th,
    // rent confirmed by hand, and a shop entered by hand.
    let bill = async |category: &Value, note: Value, cents: i64, next: &str| {
        let (status, b) = post("/api/bills?as_of=2026-12-28", json!({"category_id": category, "note": note, "cents": cents, "months": 1, "next": next})).await;
        assert_eq!(status, StatusCode::CREATED, "{b}");
        b["id"].clone()
    };
    let phone_bill = bill(&phone, json!("Acme"), 50_00, "2026-12-01").await;
    let internet_bill = bill(&internet, json!(null), 60_00, "2026-12-30").await;
    let rent_bill = bill(&rent, json!(null), 1_000_00, "2026-12-01").await;
    post("/api/bills/fill?as_of=2026-12-28", json!({})).await;
    let find = |all: &Value, category: &Value| all.as_array().unwrap().iter().find(|e| &e["category_id"] == category).unwrap().clone();
    let rent_id = find(&get("/api/expenses").await, &rent)["id"].clone();
    post(&format!("/api/expenses/{rent_id}/confirm"), json!({})).await;
    post("/api/expenses", json!({"date": "2026-12-09", "cents": 25_00, "category_id": groceries})).await;
    let before = (get("/api/expenses").await, get("/api/bills?as_of=2026-12-28").await);

    let text = "Date,Description,Amount\n\
        2026-12-02,ACME MOBILE,53.10\n2026-12-03,LANDLORD,1000.00\n2026-12-10,SHOP 1,25.00\n2026-12-11,SHOP 2,31.00\n\
        2026-12-12,CARD PAYMENT,-500.00\n2026-12-13,SHOP 2,-4.00\n2026-12-20,FIBRE CO,61.00\n2026-12-21,UNKNOWN,9.00\n";
    let (status, added) = post("/api/bank-files", json!({"name": "december.csv", "text": text, "account_id": card})).await;
    assert_eq!((status, &added["count"]), (StatusCode::CREATED, &json!(8)));
    let file = added["id"].as_i64().unwrap();

    // Nothing is an expense or a past import yet. Look-alikes are marked.
    assert_eq!((get("/api/expenses").await, get("/api/imports").await), (before.0.clone(), json!([])));
    let open = get("/api/bank-files").await;
    let rows = open[0]["rows"].as_array().unwrap().clone();
    let kinds: Vec<&Value> = rows.iter().map(|r| &r["repeats"]["kind"]).collect();
    let none = &Value::Null;
    assert_eq!(kinds, [none, &json!("bill"), &json!("expense"), none, none, none, none, none]);
    assert_eq!(rows[0]["account_id"], card);

    let choice = |row: &Value, change: Value| {
        let mut c = json!({"id": row["id"], "account_id": row["account_id"]});
        c.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        c
    };
    let sort = async |choices: Vec<Value>| call(&app, "PUT", "/api/bank-files/rows", json!(choices)).await.0;
    for wrong in [json!({"category_id": 9999}), json!({"bill_id": 9999}), json!({"account_id": 9999}), json!({"category_id": groceries, "bill_id": phone_bill})] {
        assert_eq!(sort(vec![choice(&rows[3], wrong.clone())]).await, StatusCode::BAD_REQUEST, "{wrong}");
    }
    assert_eq!(sort(vec![json!({"id": 9999})]).await, StatusCode::NOT_FOUND);

    // First sitting: two shops at once, and one row skipped. The choices stay.
    assert_eq!(sort(vec![
        choice(&rows[3], json!({"category_id": groceries, "note": " Party ", "one_off": true})),
        choice(&rows[5], json!({"category_id": groceries})),
        choice(&rows[4], json!({"skipped": true})),
        choice(&rows[2], json!({"skipped": true})),
    ]).await, StatusCode::NO_CONTENT);
    assert_eq!(get("/api/bank-files").await[0]["rows"][3]["note"], "Party");
    let save = async || post(&format!("/api/bank-files/{file}/save?as_of=2026-12-28"), json!({})).await;
    assert_eq!(save().await, (StatusCode::OK, json!({"saved": 2, "left": 4})));
    let shops = get(&format!("/api/expenses?category_id={groceries}")).await;
    assert_eq!(shops.as_array().unwrap().len(), 3);
    let party = shops.as_array().unwrap().iter().find(|e| e["note"] == "Party").unwrap();
    assert_eq!((&party["label"], &party["one_off"], &party["account_id"], &party["cents"]), (&json!("SHOP 2"), &json!(true), &card, &json!(31_00)));
    // A saved row can't be sorted again.
    assert_eq!(sort(vec![choice(&rows[3], json!({}))]).await, StatusCode::NOT_FOUND);

    // Second sitting. Two rows for one bill in a month are refused, and nothing is saved.
    let bills = vec![
        choice(&rows[0], json!({"bill_id": phone_bill})),
        choice(&rows[1], json!({"bill_id": rent_bill})),
        choice(&rows[6], json!({"bill_id": internet_bill})),
    ];
    sort(bills).await;
    sort(vec![choice(&rows[7], json!({"bill_id": phone_bill}))]).await;
    let (status, r) = save().await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(r["error"].as_str().unwrap().starts_with("The Phone bill has more than one row in December 2026"), "{r}");
    sort(vec![choice(&rows[7], json!({"category_id": groceries}))]).await;
    assert_eq!(save().await.1, json!({"saved": 4, "left": 0}));

    // The file is finished: it is a past import, with nothing left open.
    assert_eq!(get("/api/bank-files").await, json!([]));
    let imports = get("/api/imports").await;
    assert_eq!((&imports[0]["layout"], &imports[0]["name"]), (&json!("bank"), &json!("december.csv")));

    // One expense per bill, at the bank's date and amount, also once internet comes due.
    post("/api/bills/fill?as_of=2026-12-31", json!({})).await;
    for (category, cents, date) in [(&phone, 53_10, "2026-12-02"), (&rent, 1_000_00, "2026-12-03"), (&internet, 61_00, "2026-12-20")] {
        let of = get(&format!("/api/expenses?category_id={category}")).await;
        assert_eq!(of.as_array().unwrap().len(), 1, "{of}");
        assert_eq!((&of[0]["cents"], &of[0]["date"], &of[0]["confirmed"]), (&json!(cents), &json!(date), &json!(true)));
        assert!(of[0]["bill_id"].is_i64());
    }
    // The next ones use the new amounts.
    let amount = |bills: &Value, id: &Value| bills["bills"].as_array().unwrap().iter().find(|b| &b["id"] == id).unwrap()["cents"].clone();
    let now = get("/api/bills?as_of=2026-12-31").await;
    assert_eq!((amount(&now, &phone_bill), amount(&now, &internet_bill)), (json!(53_10), json!(61_00)));

    // Editing one keeps the bank's label.
    let shop = find(&get("/api/expenses").await, &phone);
    let (_, edited) = call(&app, "PUT", &format!("/api/expenses/{}", shop["id"]), json!({"date": "2026-12-02", "cents": 53_10, "category_id": phone, "note": "Acme"})).await;
    assert_eq!(edited["label"], "ACME MOBILE");

    // An overlapping file: every row of the first is recognized and skipped, only the new one is to sort.
    let (_, second) = post("/api/bank-files", json!({"name": "again.csv", "text": format!("{text}2026-12-29,NEW,7.00\n")})).await;
    let rows = get("/api/bank-files").await[0]["rows"].as_array().unwrap().clone();
    assert_eq!(rows.iter().filter(|r| r["repeats"]["kind"] == "file").count(), 8);
    assert_eq!(rows[8]["repeats"], Value::Null);
    assert_eq!(rows.iter().map(|r| r["skipped"] == true).collect::<Vec<_>>(), [true, true, true, true, true, true, true, true, false]);
    // Also when the label has another column in it.
    let more = "Date,Description,City,Amount\n2026-12-11,SHOP 2,Montreal,31.00\n2026-12-11,OTHER,Montreal,31.00\n";
    let columns = json!({"date": 0, "labels": [1, 2], "amount": 3});
    let (_, third) = post("/api/bank-files", json!({"name": "city.csv", "text": more, "columns": columns})).await;
    let kinds: Vec<Value> = get("/api/bank-files").await[0]["rows"].as_array().unwrap().iter().map(|r| r["repeats"]["kind"].clone()).collect();
    assert_eq!(kinds, [json!("file"), json!("expense")]);
    // A look-alike expense is only marked.
    assert_eq!(get("/api/bank-files").await[0]["rows"][1]["skipped"], false);
    call(&app, "DELETE", &format!("/api/imports/{}", third["id"]), Value::Null).await;
    // Its phone row can't be saved onto the expense the first file already paid.
    sort(vec![choice(&rows[0], json!({"bill_id": phone_bill}))]).await;
    assert_eq!(post(&format!("/api/bank-files/{}/save?as_of=2026-12-31", second["id"]), json!({})).await.0, StatusCode::BAD_REQUEST);
    // Discarding it changes nothing else.
    assert_eq!(call(&app, "DELETE", &format!("/api/imports/{}", second["id"]), Value::Null).await.0, StatusCode::NO_CONTENT);
    assert_eq!(get("/api/bank-files").await, json!([]));

    // Undo: what it added is gone, and the bills are as they were.
    assert_eq!(call(&app, "DELETE", &format!("/api/imports/{file}"), Value::Null).await.0, StatusCode::NO_CONTENT);
    let after = (get("/api/expenses").await, get("/api/bills?as_of=2026-12-28").await);
    assert_eq!(after.0, before.0);
    assert_eq!((amount(&after.1, &phone_bill), amount(&after.1, &internet_bill)), (json!(50_00), json!(60_00)));
}

#[tokio::test]
async fn skips_rows_of_an_earlier_file() {
    let app = app("bank-repeats");
    let add = async |rows: &str| call(&app, "POST", "/api/bank-files", json!({"name": "f.csv", "text": format!("Date,Description,Amount\n{rows}")})).await.1["id"].clone();
    let skipped = async || -> Vec<bool> { call(&app, "GET", "/api/bank-files", Value::Null).await.1[0]["rows"].as_array().unwrap().iter().map(|r| r["skipped"] == true).collect() };

    // Identical rows of one file are all kept.
    let first = add("2026-12-03,CAFE,4.00\n2026-12-04,CAFE,4.00\n2026-12-04,CAFE,4.00\n").await;
    assert_eq!(skipped().await, [false, false, false]);
    // A second coffee on the 3rd, bought after the first file, is new.
    add("2026-12-03,CAFE,4.00\n2026-12-03,CAFE,4.00\n2026-12-04,CAFE,4.00\n2026-12-04,CAFE,4.00\n").await;
    assert_eq!(skipped().await, [true, false, true, true]);
    // Without the first file, they are all to sort.
    assert_eq!(call(&app, "DELETE", &format!("/api/imports/{first}"), Value::Null).await.0, StatusCode::NO_CONTENT);
    assert_eq!(skipped().await, [false, false, false, false]);
}
