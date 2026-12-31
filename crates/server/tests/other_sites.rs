//! Other websites open in the same browser can't reach the server.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

#[tokio::test]
async fn refuses_other_sites() {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("snowbank-sites-test-{}-{nanos}", std::process::id()));
    let app = server::app(storage::Store::open(&dir, &dir.join("backups")).unwrap());
    let get = async |uri: &str, host: &str, origin: Option<&str>| {
        let mut req = Request::builder().uri(uri).header("host", host);
        if let Some(o) = origin {
            req = req.header("origin", o);
        }
        app.clone().oneshot(req.body(Body::empty()).unwrap()).await.unwrap().status()
    };
    let api = "/api/accounts";

    for host in ["127.0.0.1:4310", "localhost:4310", "[::1]:4310", "localhost"] {
        assert_eq!(get(api, host, None).await, StatusCode::OK, "{host}");
        assert_eq!(get(api, host, Some(&format!("http://{host}"))).await, StatusCode::OK, "{host}");
    }
    // A site's own name pointed at this computer.
    for host in ["evil.example:4310", "evil.example", "localhost.evil.example:4310", "127.0.0.1.evil.example", ""] {
        assert_eq!(get(api, host, None).await, StatusCode::FORBIDDEN, "{host}");
        assert_eq!(get("/", host, None).await, StatusCode::FORBIDDEN, "{host}");
    }
    // Another site's page, a sandboxed one, and another app on this computer.
    for origin in ["http://evil.example", "https://127.0.0.1:4310", "null", "http://127.0.0.1:9999"] {
        assert_eq!(get(api, "127.0.0.1:4310", Some(origin)).await, StatusCode::FORBIDDEN, "{origin}");
    }

    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
