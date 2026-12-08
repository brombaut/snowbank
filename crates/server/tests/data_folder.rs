//! Scenario: switching the data folder from the app, and back. Its own test
//! binary, because it points XDG_CONFIG_HOME at a temporary folder.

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

#[tokio::test]
async fn switch_data_folder() {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("snowbank-folder-test-{}-{nanos}", std::process::id()));
    // SAFETY: this test binary runs this one test, so nothing else reads the environment.
    unsafe {
        std::env::set_var("XDG_CONFIG_HOME", dir.join("config"));
        std::env::remove_var("SNOWBANK_DATA");
        std::env::remove_var("SNOWBANK_BACKUPS");
    }
    let (first, second) = (dir.join("first"), dir.join("second"));
    let app = server::app(Store::open(&first, &first.join("backups")).unwrap());
    call(&app, "POST", "/api/accounts", Some(json!({"name": "TFSA", "kind": "tfsa"}))).await;

    // A new folder: empty, and remembered in the config file.
    let (s, st) = call(&app, "PUT", "/api/data-folder", Some(json!({"path": second}))).await;
    assert_eq!(s, StatusCode::OK, "{st}");
    assert_eq!(st["folder_choice_saved"], true);
    let (_, accounts) = call(&app, "GET", "/api/accounts", None).await;
    assert_eq!(accounts, json!([]));
    let saved = std::fs::read_to_string(dir.join("config/snowbank/config.json")).unwrap();
    assert!(saved.contains("second"), "{saved}");
    assert_eq!(server::settings::data_dir(), second);

    // Back to the first folder: its account is there.
    call(&app, "PUT", "/api/data-folder", Some(json!({"path": first}))).await;
    let (_, accounts) = call(&app, "GET", "/api/accounts", None).await;
    assert_eq!(accounts[0]["name"], "TFSA");

    let (s, e) = call(&app, "PUT", "/api/data-folder", Some(json!({"path": "relative/folder"}))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert!(e["error"].as_str().unwrap().starts_with("Give the folder as a full path"));

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
