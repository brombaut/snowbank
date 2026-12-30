//! Scenario: the roadmap's Beta "done when" check. A user with check-ins for
//! 2025 imports that year's expenses and pay from files with mistakes in them,
//! undoes both, imports the corrected files, and every figure is checked
//! against the hand calculation in the comments. All data is synthetic.

use axum::Router;
use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use storage::Store;
use tower::ServiceExt;

async fn send(app: &Router, method: &str, uri: &str, kind: &str, body: String) -> Value {
    let req = Request::builder().method(method).uri(uri).header("content-type", kind).body(Body::from(body)).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let v = serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap_or(Value::Null);
    assert!(status.is_success(), "{method} {uri}: {status} {v}");
    v
}

#[tokio::test]
async fn a_year_of_expenses_and_pay() {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("snowbank-beta-test-{}-{nanos}", std::process::id()));
    let app = server::app(Store::open(&dir.join("data"), &dir.join("backups")).unwrap());
    let get = async |uri: &str| send(&app, "GET", uri, "", String::new()).await;
    let post = async |uri: &str, body: Value| send(&app, "POST", uri, "application/json", body.to_string()).await;
    let import = async |layout: &str, text: &str, preview: bool| send(&app, "POST", &format!("/api/imports?layout={layout}&preview={preview}"), "text/csv", text.into()).await;

    // Each month 300.00 goes to the TFSA, 1,500.00 in June, and 200.00 to the
    // group RRSP, half of it the employer's. The TFSA grows 10.00 a month.
    let mut ids = vec![];
    for (name, kind, balance) in [("Chequing", "cash", 5_000_00), ("TFSA", "tfsa", 10_000_00), ("Group RRSP", "rrsp", 20_000_00)] {
        ids.push(post("/api/accounts", json!({"name": name, "kind": kind, "balance": balance, "as_of": "2024-12-31"})).await["id"].clone());
    }
    let (mut tfsa, mut rrsp) = (10_000_00, 20_000_00);
    for (i, last) in [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31].into_iter().enumerate() {
        let (m, put) = (i + 1, if i == 5 { 1_500_00 } else { 300_00 });
        (tfsa, rrsp) = (tfsa + put + 10_00, rrsp + 200_00);
        let day = format!("2025-{m:02}-15");
        post("/api/check-ins", json!({
            "date": format!("2025-{m:02}-{last}"),
            "balances": [{"account_id": ids[0], "cents": 5_000_00}, {"account_id": ids[1], "cents": tfsa}, {"account_id": ids[2], "cents": rrsp}],
            "movements": [
                {"account_id": ids[1], "kind": "contribution", "cents": put, "date": day},
                {"account_id": ids[2], "kind": "contribution", "cents": 100_00, "date": day},
                {"account_id": ids[2], "kind": "contribution", "cents": 100_00, "date": day, "employer": true},
            ],
        })).await;
    }
    // 5,000 + (10,000 + 4,800 + 120) + (20,000 + 2,400) = 42,320.
    let worth = async || (get("/api/net-worth?as_of=2025-12-31").await, get("/api/history?months=12&to=2025-12-31").await);
    let before = worth().await;
    assert_eq!(before.0["net_worth"]["cents"], 42_320_00);
    let categories = get("/api/categories").await;

    // Every month: rent 1,500, internet 60, groceries 400, restaurants 110 and
    // climbing 40, so 2,110. A 2,000 car repair in August, 50 of groceries
    // returned in September, 500 of gifts in December.
    let mut expenses = String::from("date,amount,group,category,note,type\n");
    for m in 1..=12 {
        for (day, amount, category, kind) in [
            ("01", 1500, "Home,Rent or mortgage", ""), ("05", 60, "Home,Internet", ""), ("12", 400, "Food,Groceries", ""),
            ("20", 110, "Food,Restaurants", ""), ("22", 40, "Leisure,Climbing", "variable"),
        ] {
            expenses += &format!("2025-{m:02}-{day},{amount},{category},,{kind}\n");
        }
    }
    expenses += "2025-08-09,2000,Transport,Car maintenance,Brakes,\n2025-09-14,-50,Food,Groceries,Returned,\n2025-12-18,500,Other,Gifts,,\n";
    // Paid twice a month: 3,000 gross, 3,300 from July, with 50 of benefits; less
    // 100, 700 (790 from July) of taxes and 20: 2,180, then 2,390. One pay came
    // 10 short, and there was a tax refund of 640.
    let mut pay = String::from("date,source,gross,taxable_benefits,pre_tax,taxes,post_tax,take_home,type\n2025-04-28,Tax refund,640,,,,,,other\n");
    for m in 1..=12 {
        let (gross, taxes) = if m < 7 { (3000, 700) } else { (3300, 790) };
        for day in [14, 28] {
            let kept = if (m, day) == (2, 14) { "2170" } else { "" };
            pay += &format!("2025-{m:02}-{day},Acme,{gross},50,100,{taxes},20,{kept},\n");
        }
    }

    // The first files each have a row twice, and the expenses one of zero. The
    // expenses are 1 heading and 63 rows, so these are rows 65 and 66; the pay 1
    // and 25, so row 27. The short pay is row 5.
    let rough_expenses = format!("{expenses}2025-03-03,0,Home,Repairs,,\n2025-05-12,400,Food,Groceries,,\n");
    let rough_pay = format!("{pay}2025-10-14,Acme,3300,50,100,790,20,,\n");
    let flags = |v: &Value| v["rows"].as_array().unwrap().iter().map(|r| (r["row"].as_u64().unwrap(), r["reasons"][0].as_str().unwrap().to_owned())).collect::<Vec<_>>();
    let flag = |row: u64, reason: &str| (row, reason.to_owned());
    let preview = import("expenses", &rough_expenses, true).await["expenses"].clone();
    // 12 x 2,110 + 2,000 - 50 + 500 = 27,770, and the 400 twice.
    assert_eq!((&preview["count"], &preview["total"]), (&json!(65), &json!(28_170_00)));
    assert_eq!(flags(&preview), [flag(65, "zero"), flag(66, "repeat")]);
    assert_eq!(preview["new_categories"], json!([{"group": "Leisure", "name": "Climbing", "fixed": false, "count": 12, "total": 480_00}]));
    assert_eq!(flags(&import("pay", &rough_pay, true).await["pay"]), [flag(5, "mismatch"), flag(27, "repeat")]);

    // Imported all the same, then undone: nothing is left of either.
    for (layout, text) in [("expenses", &rough_expenses), ("pay", &rough_pay)] {
        let id = import(layout, text, false).await["id"].clone();
        assert_eq!(worth().await, before, "{layout} never change net worth");
        send(&app, "DELETE", &format!("/api/imports/{id}"), "", String::new()).await;
    }
    assert_eq!((get("/api/expenses").await, get("/api/pay").await, get("/api/categories").await), (json!([]), json!([]), categories));

    // The corrected files.
    import("expenses", &expenses, false).await;
    import("pay", &pay, false).await;
    let spending = async |period: &str| get(&format!("/api/spending?period={period}&as_of=2026-01-05")).await;
    let flow = async |period: &str| get(&format!("/api/cash-flow?period={period}&as_of=2026-01-05")).await;

    let year = spending("2025").await;
    let columns = |v: &Value, k: &str| v["columns"].as_array().unwrap().iter().map(|c| c[k].as_i64().unwrap()).collect::<Vec<_>>();
    let mut months = vec![2_110_00; 12];
    (months[7], months[8], months[11]) = (4_110_00, 2_060_00, 2_610_00);
    assert_eq!(columns(&year, "total"), months);
    assert_eq!(columns(&year, "fixed"), [1_560_00; 12]);
    // 27,770 / 12 = 2,314.17.
    assert_eq!((&year["spent"], &year["total"]["average"]), (&json!(27_770_00), &json!(2_314_17)));
    let august = spending("2025-08").await;
    assert_eq!(august["total"], json!({"amount": 4_110_00, "previous": 2_110_00, "average": 2_314_17}));

    // Without the car repair, August is a month like July, and the average is
    // 25,770 / 12 = 2,147.50. The year's total stays.
    let repair = get("/api/expenses?from=2025-08-09&to=2025-08-09").await[0]["id"].clone();
    post("/api/expenses/one-off", json!({"ids": [repair], "one_off": true})).await;
    let august = spending("2025-08").await;
    assert_eq!((&august["spent"], &august["one_off"]), (&json!(4_110_00), &json!(2_000_00)));
    assert_eq!(august["total"], json!({"amount": 2_110_00, "previous": 2_110_00, "average": 2_147_50}));
    let year = spending("2025").await;
    assert_eq!((&year["spent"], &year["total"]["amount"], columns(&year, "total")), (&json!(27_770_00), &json!(25_770_00), months));

    // The year's gross, with benefits: 12 x 3,050 + 12 x 3,350 = 76,800. Take-home:
    // 12 x 2,180 + 12 x 2,390 - 10 = 54,830. The group RRSP's 100.00 a month came off
    // pay, the TFSA's 4,800 didn't: 54,830 + 640 - 27,770 - 4,800 = 22,900 left.
    // Income is 76,800 - 1,200 of benefits + 640 = 76,240; taxes 12 x 700 + 12 x 790 =
    // 17,880; other deductions 2,400 - 1,200 + 480 and the 10 short = 1,690.
    // Invested: 11 x 300 + 1,500 = 4,800 and 12 x 200 = 2,400, so 7,200, or
    // 9.375% of gross. The one-off counts as spent.
    let cash = flow("2025").await;
    let total = json!({
        "gross": 76_800_00, "take_home": 54_830_00, "other": 640_00, "spent": 27_770_00, "invested": 7_200_00, "employer": 1_200_00,
        "income": 76_240_00, "taxes": 17_880_00, "deductions": 1_690_00, "own": 6_000_00, "payroll": 1_200_00, "left": 22_900_00,
        "by_kind": [{"kind": "tfsa", "cents": 4_800_00}, {"kind": "rrsp", "cents": 2_400_00}], "rate": 9.4,
    });
    assert_eq!(cash["total"], total);
    // 500 of 6,100 is 8.2%, 1,700 of 6,100 in June 27.9%, 500 of 6,700 from July 7.5%.
    let rates: Vec<f64> = cash["columns"].as_array().unwrap().iter().map(|m| m["flow"]["rate"].as_f64().unwrap()).collect();
    assert_eq!(rates, [8.2, 8.2, 8.2, 8.2, 8.2, 27.9, 7.5, 7.5, 7.5, 7.5, 7.5, 7.5]);
    // June against May: 2 x 2,180 = 4,360 taken home and 2,110 spent, in both,
    // less 1,500 and 300 to the TFSA.
    let june = flow("2025-06").await;
    let part = |f: &Value| ["take_home", "spent", "left", "invested"].map(|k| f[k].as_i64().unwrap());
    assert_eq!((part(&june["total"]), part(&june["previous"])), ([4_360_00, 2_110_00, 750_00, 1_700_00], [4_360_00, 2_110_00, 1_950_00, 500_00]));

    assert_eq!(worth().await, before, "expenses and pay never change net worth");
    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
