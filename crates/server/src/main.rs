use std::env;

/// Settings come from environment variables: SNOWBANK_DATA (data folder;
/// otherwise the folder chosen in the app, else ~/.local/share/snowbank),
/// SNOWBANK_BACKUPS (backups folder), SNOWBANK_PORT.
/// `snowbank openapi` prints the API description and exits.
#[tokio::main]
async fn main() {
    if env::args().nth(1).as_deref() == Some("openapi") {
        print!("{}", server::openapi_json());
        return;
    }
    let data = server::settings::data_dir();
    let backups = server::settings::backups_dir(&data);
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
