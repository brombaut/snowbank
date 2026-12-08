//! The data folder: SQLite file, lock, backups, migrations.

use chrono::NaiveDate;
use engine::{Account, AccountKind, Balance, Cents, Movement};
use rusqlite::{Connection, params};
use std::fs::{self, File};
use std::path::{Path, PathBuf};

pub use rusqlite::Error;
pub type Result<T> = rusqlite::Result<T>;

pub const DB_FILE: &str = "snowbank.sqlite";
const LOCK_FILE: &str = ".lock";
const KEEP_BACKUPS: usize = 20;

/// Numbered migrations. Entry n brings the schema to version n + 1.
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_init.sql"),
    include_str!("../migrations/0002_movements_and_share.sql"),
];

pub struct Store {
    conn: Connection,
    _lock: File,
    /// Set when the data folder looks like it is inside a synced folder.
    pub sync_warning: Option<String>,
}

impl Store {
    /// Opens (or creates) the data folder: takes the lock, backs up an
    /// existing database, then migrates it.
    pub fn open(data_dir: &Path, backups_dir: &Path) -> std::result::Result<Store, String> {
        fs::create_dir_all(data_dir)
            .map_err(|e| format!("Can't create data folder {}: {e}", data_dir.display()))?;
        let lock = File::create(data_dir.join(LOCK_FILE)).map_err(|e| e.to_string())?;
        lock.try_lock().map_err(|_| {
            format!(
                "The data folder {} is already open in another Snowbank server.",
                data_dir.display()
            )
        })?;

        let db_path = data_dir.join(DB_FILE);
        let existed = db_path.exists();
        let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")
            .map_err(|e| e.to_string())?;

        let version: usize = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if version > MIGRATIONS.len() {
            return Err(format!(
                "{} was saved by a newer version of Snowbank (format {version}; this version reads up to {}). Update Snowbank to open it.",
                db_path.display(),
                MIGRATIONS.len()
            ));
        }

        // A backup on every start also covers "before every migration".
        if existed {
            backup(&conn, backups_dir).map_err(|e| format!("Backup failed: {e}"))?;
        }

        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version) {
            let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
            tx.execute_batch(sql)
                .and_then(|_| tx.pragma_update(None, "user_version", i + 1))
                .and_then(|_| tx.commit())
                .map_err(|e| format!("Migration {} failed: {e}", i + 1))?;
        }

        Ok(Store {
            conn,
            _lock: lock,
            sync_warning: sync_warning(data_dir),
        })
    }

    pub fn accounts(&self) -> Result<Vec<Account>> {
        let mut stmt = self.conn.prepare("SELECT id, name, kind, share_pct FROM accounts ORDER BY id")?;
        stmt.query_map([], |r| {
            let kind: String = r.get(2)?;
            Ok(Account {
                id: r.get(0)?,
                name: r.get(1)?,
                // The CHECK constraint keeps kind to known values.
                kind: AccountKind::parse(&kind).expect("unknown account kind in database"),
                share_pct: r.get(3)?,
            })
        })?
        .collect()
    }

    pub fn add_account(&self, name: &str, kind: AccountKind, share_pct: u8) -> Result<Account> {
        self.conn.execute(
            "INSERT INTO accounts (name, kind, share_pct) VALUES (?1, ?2, ?3)",
            params![name, kind.as_str(), share_pct],
        )?;
        Ok(Account {
            id: self.conn.last_insert_rowid(),
            name: name.to_owned(),
            kind,
            share_pct,
        })
    }

    pub fn add_check_in(
        &mut self,
        date: NaiveDate,
        balances: &[(i64, Cents)],
        movements: &[Movement],
    ) -> Result<i64> {
        let tx = self.conn.transaction()?;
        tx.execute("INSERT INTO check_ins (date) VALUES (?1)", params![date])?;
        let id = tx.last_insert_rowid();
        for (account_id, cents) in balances {
            tx.execute(
                "INSERT INTO balances (check_in_id, account_id, cents) VALUES (?1, ?2, ?3)",
                params![id, account_id, cents.0],
            )?;
        }
        for m in movements {
            tx.execute(
                "INSERT INTO movements (check_in_id, account_id, kind, cents, counterpart_account_id)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, m.account_id, m.kind.as_str(), m.cents.0, m.counterpart_account_id],
            )?;
        }
        tx.commit()?;
        Ok(id)
    }

    /// All recorded balances, in recording order.
    pub fn balances(&self) -> Result<Vec<Balance>> {
        let mut stmt = self.conn.prepare(
            "SELECT b.account_id, c.date, b.cents FROM balances b
             JOIN check_ins c ON c.id = b.check_in_id ORDER BY c.date, c.id",
        )?;
        stmt.query_map([], |r| {
            Ok(Balance {
                account_id: r.get(0)?,
                date: r.get(1)?,
                cents: Cents(r.get(2)?),
            })
        })?
        .collect()
    }
}

fn backup(conn: &Connection, dir: &Path) -> std::result::Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S%.3f");
    let path = dir.join(format!("snowbank-{stamp}.sqlite"));
    conn.execute("VACUUM INTO ?1", params![path.to_string_lossy()])
        .map_err(|e| e.to_string())?;

    // Names sort by time; keep the newest.
    let mut old: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("snowbank-") && n.ends_with(".sqlite"))
        })
        .collect();
    old.sort();
    old.truncate(old.len().saturating_sub(KEEP_BACKUPS));
    for p in old {
        fs::remove_file(p).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Folder names and marker files used by common sync tools.
const SYNC_NAMES: &[&str] = &[
    "dropbox", "google drive", "googledrive", "my drive", "onedrive", "icloud drive",
    "mobile documents", "pcloud", "pclouddrive", "mega", "nextcloud", "owncloud", "sync",
    "box", "seafile",
];
const SYNC_MARKERS: &[&str] = &[".stfolder", ".dropbox", ".dropbox.cache", ".sync"];

/// A heuristic: a sync tool copying the database mid-write can corrupt it.
fn sync_warning(data_dir: &Path) -> Option<String> {
    let dir = fs::canonicalize(data_dir).ok()?;
    let hit = dir.ancestors().find(|a| {
        let named = a
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| {
                let n = n.to_lowercase();
                SYNC_NAMES.iter().any(|s| n == *s || n.starts_with(&format!("{s} ")) || n.starts_with(&format!("{s}-")))
            });
        named || SYNC_MARKERS.iter().any(|m| a.join(m).exists())
    })?;
    Some(format!(
        "The data folder {} looks like it is inside a synced folder ({}). A sync tool copying the database while Snowbank writes to it can corrupt it. Move the data folder somewhere that isn't synced; the backups folder can stay synced.",
        dir.display(),
        hit.display()
    ))
}
