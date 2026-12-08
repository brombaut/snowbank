use std::env;
use std::path::PathBuf;

/// Settings come from environment variables:
/// SNOWBANK_DATA (data folder), SNOWBANK_BACKUPS (backups folder), SNOWBANK_PORT.
/// `snowbank openapi` prints the API description and exits.
#[tokio::main]
async fn main() {
    if env::args().nth(1).as_deref() == Some("openapi") {
        print!("{}", server::openapi_json());
        return;
    }
    let data = env::var_os("SNOWBANK_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(default_data_dir);
    let backups = env::var_os("SNOWBANK_BACKUPS")
        .map(PathBuf::from)
        .unwrap_or_else(|| data.join("backups"));
    let port: u16 = env::var("SNOWBANK_PORT")
        .ok()
        .map(|p| p.parse().expect("SNOWBANK_PORT must be a port number"))
        .unwrap_or(4310);

    let store = storage::Store::open(&data, &backups).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });

    if let Some(w) = &store.sync_warning {
        eprintln!("Warning: {w}");
    }

    // Alpha: localhost only, no authentication.
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port))
        .await
        .unwrap_or_else(|e| {
            eprintln!("Can't listen on 127.0.0.1:{port}: {e}");
            std::process::exit(1);
        });
    println!("Snowbank: http://127.0.0.1:{port}  (data: {})", data.display());
    axum::serve(listener, server::app(store)).await.unwrap();
}

fn default_data_dir() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .expect("Set SNOWBANK_DATA or HOME")
        .join("snowbank")
}
