//! Where the data folder is: SNOWBANK_DATA, else the folder chosen in the app
//! (saved in the config file), else ~/.local/share/snowbank.

use std::env;
use std::path::{Path, PathBuf};

fn home() -> Option<PathBuf> {
    env::var_os("HOME").map(PathBuf::from)
}

/// `$XDG_CONFIG_HOME/snowbank/config.json`, or `~/.config/snowbank/config.json`.
fn config_file() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| home().map(|h| h.join(".config")))
        .map(|c| c.join("snowbank").join("config.json"))
}

pub fn default_data_dir() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| home().map(|h| h.join(".local/share")))
        .expect("Set SNOWBANK_DATA or HOME")
        .join("snowbank")
}

/// True when SNOWBANK_DATA fixes the folder, so a choice in the app only lasts until restart.
pub fn data_dir_from_env() -> bool {
    env::var_os("SNOWBANK_DATA").is_some()
}

pub fn data_dir() -> PathBuf {
    if let Some(d) = env::var_os("SNOWBANK_DATA") {
        return PathBuf::from(d);
    }
    config_file()
        .and_then(|f| std::fs::read_to_string(f).ok())
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v["data_folder"].as_str().map(PathBuf::from))
        .unwrap_or_else(default_data_dir)
}

pub fn backups_dir(data: &Path) -> PathBuf {
    env::var_os("SNOWBANK_BACKUPS").map(PathBuf::from).unwrap_or_else(|| data.join("backups"))
}

/// Remembers the data folder chosen in the app.
pub fn save_data_dir(data: &Path) -> std::io::Result<()> {
    let Some(f) = config_file() else { return Ok(()) };
    std::fs::create_dir_all(f.parent().expect("has a parent"))?;
    std::fs::write(f, serde_json::json!({ "data_folder": data }).to_string())
}

/// "~/..." for paths in the home folder.
pub fn display(path: &Path) -> String {
    match home().and_then(|h| path.strip_prefix(h).ok().map(Path::to_path_buf)) {
        Some(rest) if rest.as_os_str().is_empty() => "~".into(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// Expands a leading "~/".
pub fn expand(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), home()) {
        (Some(rest), Some(h)) => h.join(rest),
        _ if path == "~" => home().unwrap_or_default(),
        _ => PathBuf::from(path),
    }
}
