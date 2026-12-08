//! docs/openapi.json is what agents and the UI's types read; it must match the code.

#[test]
fn committed_openapi_matches_code() {
    let committed = include_str!("../../../docs/openapi.json");
    assert!(
        committed == server::openapi_json(),
        "docs/openapi.json is out of date: run `cargo run -p server -- openapi > docs/openapi.json`"
    );
}
