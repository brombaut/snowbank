//! The data folder: SQLite file, lock, backups, migrations.

mod bank;
mod bills;
mod expenses;
mod pay;

use chrono::NaiveDate;
use engine::loans::{Compounding, Frequency, LoanDetails};
use engine::pace::{AssetMix, SavedAssumptions};
use rust_decimal::Decimal;
use engine::room::{Pool, RoomStart, RoomYear};
use engine::{Account, AccountBalance, AccountColour, AccountKind, Cents, CheckIn, EarnedIncome, ImportBatch, Movement, MovementKind, NewCheckIn, Profile};
use rusqlite::{Connection, params};
use std::fs::{self, File};
use std::path::{Path, PathBuf};

pub use bank::{BankFile, BankSave};
pub use rusqlite::Error;
pub type Result<T> = rusqlite::Result<T>;

pub const DB_FILE: &str = "snowbank.sqlite";
const LOCK_FILE: &str = ".lock";
const KEEP_BACKUPS: usize = 20;

/// The data file's format version: the number of migrations.
pub const FORMAT_VERSION: usize = MIGRATIONS.len();

/// Numbered migrations. Entry n brings the schema to version n + 1.
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_init.sql"),
    include_str!("../migrations/0002_movements_and_share.sql"),
    include_str!("../migrations/0003_imports_and_property.sql"),
    include_str!("../migrations/0004_profile_and_room.sql"),
    include_str!("../migrations/0005_loan_details.sql"),
    include_str!("../migrations/0006_employer_contributions.sql"),
    include_str!("../migrations/0007_account_colour.sql"),
    include_str!("../migrations/0008_pace_assumptions.sql"),
    include_str!("../migrations/0009_open_check_in.sql"),
    include_str!("../migrations/0010_colour_grid.sql"),
    include_str!("../migrations/0011_drop_room_source.sql"),
    include_str!("../migrations/0012_earned_income.sql"),
    include_str!("../migrations/0013_pace_years.sql"),
    include_str!("../migrations/0014_expenses.sql"),
    include_str!("../migrations/0015_expense_imports.sql"),
    include_str!("../migrations/0016_pay.sql"),
    include_str!("../migrations/0017_bills.sql"),
    include_str!("../migrations/0018_one_off.sql"),
    include_str!("../migrations/0019_room_years.sql"),
    include_str!("../migrations/0020_bank_files.sql"),
];

pub struct Store {
    conn: Connection,
    _lock: File,
    /// Set when the data folder looks like it is inside a synced folder.
    pub sync_warning: Option<String>,
    pub data_dir: PathBuf,
    pub backups_dir: PathBuf,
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

        // Foreign keys are off while migrating so tables can be rebuilt, then checked.
        conn.execute_batch("PRAGMA foreign_keys = OFF;").map_err(|e| e.to_string())?;
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version) {
            let failed = |e: String| format!("Migration {} failed: {e}", i + 1);
            let tx = conn.unchecked_transaction().map_err(|e| failed(e.to_string()))?;
            tx.execute_batch(sql).map_err(|e| failed(e.to_string()))?;
            let broken: i64 = tx
                .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| r.get(0))
                .map_err(|e| failed(e.to_string()))?;
            if broken > 0 {
                return Err(failed(format!("{broken} broken references")));
            }
            tx.pragma_update(None, "user_version", i + 1)
                .and_then(|_| tx.commit())
                .map_err(|e| failed(e.to_string()))?;
        }
        conn.execute_batch("PRAGMA foreign_keys = ON;").map_err(|e| e.to_string())?;

        Ok(Store {
            conn,
            _lock: lock,
            sync_warning: sync_warning(data_dir),
            data_dir: data_dir.to_owned(),
            backups_dir: backups_dir.to_owned(),
        })
    }

    pub fn accounts(&self) -> Result<Vec<Account>> {
        let mut stmt = self.conn.prepare("SELECT id, name, kind, share_pct, colour FROM accounts ORDER BY id")?;
        stmt.query_map([], |r| {
            let kind: String = r.get(2)?;
            let colour: String = r.get(4)?;
            Ok(Account {
                id: r.get(0)?,
                name: r.get(1)?,
                // The CHECK constraint keeps kind to known values.
                kind: AccountKind::parse(&kind).expect("unknown account kind in database"),
                share_pct: r.get(3)?,
                colour: AccountColour::parse(&colour).expect("unknown account colour in database"),
            })
        })?
        .collect()
    }

    pub fn add_account(&self, name: &str, kind: AccountKind, share_pct: u8, colour: AccountColour) -> Result<Account> {
        self.daily_backup()?;
        self.conn.execute(
            "INSERT INTO accounts (name, kind, share_pct, colour) VALUES (?1, ?2, ?3, ?4)",
            params![name, kind.as_str(), share_pct, colour.as_str()],
        )?;
        Ok(Account {
            id: self.conn.last_insert_rowid(),
            name: name.to_owned(),
            kind,
            share_pct,
            colour,
        })
    }

    /// Saves a check-in; `batch` names the import it comes from, if any.
    pub fn add_check_in(
        &mut self,
        date: NaiveDate,
        batch: Option<i64>,
        balances: &[AccountBalance],
        movements: &[Movement],
    ) -> Result<i64> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        let id = insert_check_in(&tx, date, batch, balances, movements)?;
        tx.commit()?;
        Ok(id)
    }

    /// Saves a history import as one batch of check-ins. Returns the batch id.
    pub fn add_import(&mut self, name: &str, layout: &str, check_ins: &[NewCheckIn]) -> Result<i64> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        let batch = insert_batch(&tx, name, layout)?;
        for c in check_ins {
            insert_check_in(&tx, c.date, Some(batch), &c.balances, &c.movements)?;
        }
        tx.commit()?;
        Ok(batch)
    }

    /// History imports, newest first, without bank files still being sorted.
    pub fn imports(&self) -> Result<Vec<ImportBatch>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, imported_at, name, layout,
                    (SELECT count(*) FROM check_ins WHERE import_batch_id = b.id),
                    (SELECT count(*) FROM expenses WHERE import_batch_id = b.id),
                    (SELECT count(*) FROM pay WHERE import_batch_id = b.id),
                    (SELECT count(*) FROM room_years WHERE import_batch_id = b.id)
             FROM import_batches b WHERE NOT open ORDER BY id DESC",
        )?;
        stmt.query_map([], |r| {
            Ok(ImportBatch { id: r.get(0)?, imported_at: r.get(1)?, name: r.get(2)?, layout: r.get(3)?, check_ins: r.get(4)?, expenses: r.get(5)?, pay: r.get(6)?, room_years: r.get(7)? })
        })?
        .collect()
    }

    /// Undoes an import: deletes its check-ins, expenses, pay or room years, the categories it
    /// added that no other expense or bill uses, and the batch. Bills' expenses that a
    /// bank file changed go back to what they were. Returns false if there
    /// is no such import.
    pub fn delete_import(&mut self, id: i64) -> Result<bool> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        bank::undo_bank_file(&tx, id)?;
        let owned = "SELECT id FROM check_ins WHERE import_batch_id = ?1";
        tx.execute(&format!("DELETE FROM movements WHERE check_in_id IN ({owned})"), [id])?;
        tx.execute(&format!("DELETE FROM balances WHERE check_in_id IN ({owned})"), [id])?;
        tx.execute("DELETE FROM check_ins WHERE import_batch_id = ?1", [id])?;
        tx.execute("DELETE FROM pay WHERE import_batch_id = ?1", [id])?;
        tx.execute("DELETE FROM room_years WHERE import_batch_id = ?1", [id])?;
        tx.execute("DELETE FROM expenses WHERE import_batch_id = ?1", [id])?;
        tx.execute("DELETE FROM categories WHERE import_batch_id = ?1 AND id NOT IN (SELECT category_id FROM expenses UNION SELECT category_id FROM bills)", [id])?;
        tx.execute("UPDATE categories SET import_batch_id = NULL WHERE import_batch_id = ?1", [id])?;
        let n = tx.execute("DELETE FROM import_batches WHERE id = ?1", [id])?;
        tx.commit()?;
        Ok(n == 1)
    }

    pub fn profile(&self) -> Result<Profile> {
        self.conn.query_row("SELECT birth_year, province, first_fhsa_year FROM profile WHERE id = 1", [], |r| {
            Ok(Profile { birth_year: r.get(0)?, province: r.get(1)?, first_fhsa_year: r.get(2)?, earned_income: vec![] })
        })
        .and_then(|mut p| {
            let mut stmt = self.conn.prepare("SELECT year, cents FROM earned_income ORDER BY year")?;
            p.earned_income = stmt.query_map([], |r| Ok(EarnedIncome { year: r.get(0)?, cents: Cents(r.get(1)?) }))?.collect::<Result<_>>()?;
            Ok(p)
        })
    }

    pub fn pace_assumptions(&self) -> Result<SavedAssumptions> {
        self.conn.query_row(
            "SELECT mix, return_pct, fees_pct, inflation_pct, monthly_savings_cents, years FROM pace_assumptions WHERE id = 1",
            [],
            |r| {
                let mix: Option<String> = r.get(0)?;
                // Stored by set_pace_assumptions from valid values.
                let pct = |i| -> rusqlite::Result<Option<Decimal>> { Ok(r.get::<_, Option<String>>(i)?.map(|s| s.parse().expect("decimal in database"))) };
                Ok(SavedAssumptions {
                    mix: mix.map(|m| AssetMix::parse(&m).expect("known mix")),
                    return_pct: pct(1)?,
                    fees_pct: pct(2)?,
                    inflation_pct: pct(3)?,
                    monthly_savings: r.get::<_, Option<i64>>(4)?.map(Cents),
                    years: r.get(5)?,
                })
            },
        )
    }

    pub fn set_pace_assumptions(&self, a: &SavedAssumptions) -> Result<()> {
        self.daily_backup()?;
        self.conn.execute(
            "UPDATE pace_assumptions SET mix = ?1, return_pct = ?2, fees_pct = ?3, inflation_pct = ?4, monthly_savings_cents = ?5, years = ?6 WHERE id = 1",
            params![
                a.mix.map(|m| m.as_str()),
                a.return_pct.map(|d| d.to_string()),
                a.fees_pct.map(|d| d.to_string()),
                a.inflation_pct.map(|d| d.to_string()),
                a.monthly_savings.map(|c| c.0),
                a.years
            ],
        )?;
        Ok(())
    }

    pub fn set_profile(&self, p: &Profile) -> Result<()> {
        self.daily_backup()?;
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE profile SET birth_year = ?1, province = ?2, first_fhsa_year = ?3 WHERE id = 1",
            params![p.birth_year, p.province, p.first_fhsa_year],
        )?;
        tx.execute("DELETE FROM earned_income", [])?;
        for e in &p.earned_income {
            tx.execute("INSERT INTO earned_income (year, cents) VALUES (?1, ?2)", params![e.year, e.cents.0])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Room starting points, oldest first.
    pub fn room_starts(&self) -> Result<Vec<RoomStart>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, pool, year, room_cents, unused_cents, lifetime_before_cents, unrecorded_contributions_cents,
                    unrecorded_withdrawals_cents, entered_on FROM room_starts ORDER BY year, id",
        )?;
        stmt.query_map([], |r| {
            let pool: String = r.get(1)?;
            Ok(RoomStart {
                id: r.get(0)?,
                pool: Pool::parse(&pool).expect("known pool"),
                year: r.get(2)?,
                room: Cents(r.get(3)?),
                unused: Cents(r.get(4)?),
                lifetime_before: Cents(r.get(5)?),
                unrecorded_contributions: Cents(r.get(6)?),
                unrecorded_withdrawals: Cents(r.get(7)?),
                entered_on: r.get(8)?,
            })
        })?
        .collect()
    }

    pub fn add_room_start(&self, s: &RoomStart, entered_on: NaiveDate) -> Result<i64> {
        self.daily_backup()?;
        self.conn.execute(
            "INSERT INTO room_starts (pool, year, room_cents, unused_cents, lifetime_before_cents,
                 unrecorded_contributions_cents, unrecorded_withdrawals_cents, entered_on)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                s.pool.as_str(), s.year, s.room.0, s.unused.0, s.lifetime_before.0,
                s.unrecorded_contributions.0, s.unrecorded_withdrawals.0, entered_on
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Room in years before the starting points, oldest first.
    pub fn room_years(&self) -> Result<Vec<RoomYear>> {
        let mut stmt = self.conn.prepare("SELECT pool, year, room_cents, contributions_cents FROM room_years ORDER BY year, pool")?;
        stmt.query_map([], |r| {
            let pool: String = r.get(0)?;
            Ok(RoomYear { pool: Pool::parse(&pool).expect("unknown pool in database"), year: r.get(1)?, room: Cents(r.get(2)?), contributions: Cents(r.get(3)?) })
        })?
        .collect()
    }

    /// Saves a room import as one batch. Returns the batch id.
    pub fn add_room_import(&mut self, name: &str, years: &[RoomYear]) -> Result<i64> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        let batch = insert_batch(&tx, name, "room")?;
        for y in years {
            tx.execute(
                "INSERT INTO room_years (pool, year, room_cents, contributions_cents, import_batch_id) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![y.pool.as_str(), y.year, y.room.0, y.contributions.0, batch],
            )?;
        }
        tx.commit()?;
        Ok(batch)
    }

    pub fn delete_room_start(&self, id: i64) -> Result<bool> {
        self.daily_backup()?;
        Ok(self.conn.execute("DELETE FROM room_starts WHERE id = ?1", [id])? == 1)
    }

    /// Loan details by account.
    pub fn loans(&self) -> Result<Vec<(i64, LoanDetails)>> {
        let mut stmt = self.conn.prepare("SELECT account_id, rate_pct, payment_cents, frequency, compounding FROM loan_details ORDER BY account_id")?;
        stmt.query_map([], |r| {
            let (rate, frequency, compounding): (String, String, String) = (r.get(1)?, r.get(3)?, r.get(4)?);
            Ok((
                r.get(0)?,
                LoanDetails {
                    rate_pct: rate.parse().expect("decimal rate in database"),
                    payment: Cents(r.get(2)?),
                    frequency: Frequency::parse(&frequency).expect("known frequency"),
                    compounding: Compounding::parse(&compounding).expect("known compounding"),
                },
            ))
        })?
        .collect()
    }

    pub fn set_loan(&self, account_id: i64, d: &LoanDetails) -> Result<()> {
        self.daily_backup()?;
        self.conn.execute(
            "INSERT INTO loan_details (account_id, rate_pct, payment_cents, frequency, compounding) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (account_id) DO UPDATE SET rate_pct = ?2, payment_cents = ?3, frequency = ?4, compounding = ?5",
            params![account_id, d.rate_pct.to_string(), d.payment.0, d.frequency.as_str(), d.compounding.as_str()],
        )?;
        Ok(())
    }

    /// Records a new account's opening balance: added to the latest check-in on
    /// `date` if there is one, so setting up several accounts makes one check-in.
    pub fn add_opening_balance(&mut self, account_id: i64, date: NaiveDate, cents: Cents) -> Result<()> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        let existing: Option<i64> = tx
            .query_row("SELECT max(id) FROM check_ins WHERE date = ?1", params![date], |r| r.get(0))?;
        let check_in = match existing {
            Some(id) => id,
            None => {
                tx.execute("INSERT INTO check_ins (date) VALUES (?1)", params![date])?;
                tx.last_insert_rowid()
            }
        };
        tx.execute(
            "INSERT INTO balances (check_in_id, account_id, cents) VALUES (?1, ?2, ?3)",
            params![check_in, account_id, cents.0],
        )?;
        tx.commit()
    }

    /// Changes an account's name, share and colour. Returns false if there is no such account.
    pub fn update_account(&self, account: &Account) -> Result<bool> {
        self.daily_backup()?;
        let n = self.conn.execute(
            "UPDATE accounts SET name = ?2, share_pct = ?3, colour = ?4 WHERE id = ?1",
            params![account.id, account.name, account.share_pct, account.colour.as_str()],
        )?;
        Ok(n == 1)
    }

    /// Deletes a check-in with its balances and movements. Returns false if
    /// there is no such check-in.
    pub fn delete_check_in(&mut self, id: i64) -> Result<bool> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM movements WHERE check_in_id = ?1", [id])?;
        tx.execute("DELETE FROM balances WHERE check_in_id = ?1", [id])?;
        let n = tx.execute("DELETE FROM check_ins WHERE id = ?1", [id])?;
        tx.commit()?;
        Ok(n == 1)
    }

    /// All check-ins, oldest first.
    pub fn check_ins(&self) -> Result<Vec<CheckIn>> {
        let mut out: Vec<CheckIn> = self
            .conn
            .prepare("SELECT id, date, import_batch_id FROM check_ins ORDER BY date, id")?
            .query_map([], |r| {
                Ok(CheckIn { id: r.get(0)?, date: r.get(1)?, import_batch_id: r.get(2)?, balances: vec![], movements: vec![] })
            })?
            .collect::<Result<_>>()?;
        let index: std::collections::HashMap<i64, usize> =
            out.iter().enumerate().map(|(i, c)| (c.id, i)).collect();

        let mut stmt = self
            .conn
            .prepare("SELECT check_in_id, account_id, cents, movements_recorded FROM balances ORDER BY account_id")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                AccountBalance { account_id: r.get(1)?, cents: Cents(r.get(2)?), movements_recorded: r.get(3)? },
            ))
        })?;
        for row in rows {
            let (c, b) = row?;
            out[index[&c]].balances.push(b);
        }

        let mut stmt = self.conn.prepare(
            "SELECT check_in_id, account_id, kind, cents, counterpart_account_id, employer, date FROM movements ORDER BY id",
        )?;
        let rows = stmt.query_map([], |r| {
            let kind: String = r.get(2)?;
            Ok((
                r.get::<_, i64>(0)?,
                Movement {
                    account_id: r.get(1)?,
                    kind: MovementKind::parse(&kind).expect("unknown movement kind in database"),
                    cents: Cents(r.get(3)?),
                    counterpart_account_id: r.get(4)?,
                    employer: r.get(5)?,
                    date: r.get(6)?,
                },
            ))
        })?;
        for row in rows {
            let (c, m) = row?;
            out[index[&c]].movements.push(m);
        }
        Ok(out)
    }

    /// The open check-in's draft, as JSON.
    pub fn draft(&self) -> Result<Option<String>> {
        self.conn
            .query_row("SELECT body FROM check_in_draft WHERE id = 1", [], |r| r.get(0))
            .map(Some)
            .or_else(|e| if e == Error::QueryReturnedNoRows { Ok(None) } else { Err(e) })
    }

    pub fn set_draft(&self, body: &str) -> Result<()> {
        self.daily_backup()?;
        self.conn.execute(
            "INSERT INTO check_in_draft (id, body) VALUES (1, ?1) ON CONFLICT (id) DO UPDATE SET body = ?1",
            [body],
        )?;
        Ok(())
    }

    pub fn delete_draft(&self) -> Result<()> {
        self.conn.execute("DELETE FROM check_in_draft", [])?;
        Ok(())
    }

    /// Saves a check-in and clears the draft, in one transaction.
    pub fn finish_draft(&mut self, date: NaiveDate, balances: &[AccountBalance], movements: &[Movement]) -> Result<i64> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        let id = insert_check_in(&tx, date, None, balances, movements)?;
        tx.execute("DELETE FROM check_in_draft", [])?;
        tx.commit()?;
        Ok(id)
    }

    /// Backs up before the first change of each day, so a server left running
    /// keeps a daily copy (on top of the backup on every start).
    fn daily_backup(&self) -> Result<()> {
        let today = chrono::Local::now().date_naive();
        if self.last_backup().is_some_and(|t| t.date_naive() == today) {
            return Ok(());
        }
        backup(&self.conn, &self.backups_dir).map_err(|e| {
            rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_IOERR), Some(format!("Backup failed: {e}")))
        })
    }

    /// When the newest backup was written.
    pub fn last_backup(&self) -> Option<chrono::DateTime<chrono::Local>> {
        backup_files(&self.backups_dir).ok()?.last().and_then(|p| p.metadata().ok()?.modified().ok()).map(Into::into)
    }
}

fn backup(conn: &Connection, dir: &Path) -> std::result::Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S%.3f");
    let path = dir.join(format!("snowbank-{stamp}.sqlite"));
    conn.execute("VACUUM INTO ?1", params![path.to_string_lossy()])
        .map_err(|e| e.to_string())?;

    // Keep the newest.
    let mut old = backup_files(dir).map_err(|e| e.to_string())?;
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

/// Records a history import. Returns its id.
fn insert_batch(tx: &rusqlite::Transaction, name: &str, layout: &str) -> Result<i64> {
    tx.execute(
        "INSERT INTO import_batches (imported_at, name, layout) VALUES (?1, ?2, ?3)",
        params![chrono::Local::now().to_rfc3339(), name, layout],
    )?;
    Ok(tx.last_insert_rowid())
}

fn insert_check_in(
    tx: &rusqlite::Transaction,
    date: NaiveDate,
    batch: Option<i64>,
    balances: &[AccountBalance],
    movements: &[Movement],
) -> Result<i64> {
    tx.execute("INSERT INTO check_ins (date, import_batch_id) VALUES (?1, ?2)", params![date, batch])?;
    let id = tx.last_insert_rowid();
    for b in balances {
        tx.execute(
            "INSERT INTO balances (check_in_id, account_id, cents, movements_recorded) VALUES (?1, ?2, ?3, ?4)",
            params![id, b.account_id, b.cents.0, b.movements_recorded],
        )?;
    }
    for m in movements {
        tx.execute(
            "INSERT INTO movements (check_in_id, account_id, kind, cents, counterpart_account_id, employer, date)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, m.account_id, m.kind.as_str(), m.cents.0, m.counterpart_account_id, m.employer, m.date],
        )?;
    }
    Ok(id)
}

/// Backup files, oldest first (their names sort by time).
fn backup_files(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("snowbank-") && n.ends_with(".sqlite"))
        })
        .collect();
    files.sort();
    Ok(files)
}
