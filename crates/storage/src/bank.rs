//! Bank files: their rows until sorted, and what saving them changed.

use crate::{Result, Store, insert_batch};
use engine::Cents;
use engine::bank::BankRow;
use engine::expenses::Expense;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::HashSet;

/// A bank file with rows still to sort.
pub struct BankFile {
    pub id: i64,
    pub name: String,
    /// Expenses saved from it so far.
    pub saved: i64,
    /// In the file's order.
    pub rows: Vec<BankRow>,
}

/// What a sorted row becomes.
pub struct BankSave {
    pub row_id: i64,
    /// With id 0, one to add; otherwise a bill's expense to change.
    pub expense: Expense,
    /// The bill the row was assigned to. Its next ones use this amount, if none is later.
    pub bill_id: Option<i64>,
}

impl Store {
    /// The columns last used for files with this header, as JSON.
    pub fn bank_columns(&self, header: &str) -> Result<Option<String>> {
        self.conn.query_row("SELECT columns FROM bank_columns WHERE header = ?1", [header], |r| r.get(0)).optional()
    }

    /// Saves a bank file's rows to sort, and its columns for next time. Rows an
    /// earlier file has too start skipped. Returns its import's id.
    pub fn add_bank_file(&mut self, name: &str, header: &str, columns: &str, rows: &[BankRow]) -> Result<i64> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        let batch = insert_batch(&tx, name, "bank")?;
        tx.execute("UPDATE import_batches SET open = 1 WHERE id = ?1", [batch])?;
        for r in rows {
            tx.execute(
                "INSERT INTO bank_rows (import_batch_id, date, cents, label, account_id) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![batch, r.date, r.cents.0, r.label, r.account_id],
            )?;
        }
        for id in rows_seen(&tx, batch)? {
            tx.execute("UPDATE bank_rows SET skipped = 1 WHERE id = ?1", [id])?;
        }
        tx.execute("INSERT INTO bank_columns (header, columns) VALUES (?1, ?2) ON CONFLICT (header) DO UPDATE SET columns = ?2", [header, columns])?;
        tx.commit()?;
        Ok(batch)
    }

    /// Open bank files, newest first, with their rows not saved yet.
    pub fn bank_files(&self) -> Result<Vec<BankFile>> {
        let mut files: Vec<BankFile> = self
            .conn
            .prepare("SELECT id, name, (SELECT count(*) FROM bank_rows WHERE import_batch_id = b.id AND saved) FROM import_batches b WHERE open ORDER BY id DESC")?
            .query_map([], |r| Ok(BankFile { id: r.get(0)?, name: r.get(1)?, saved: r.get(2)?, rows: vec![] }))?
            .collect::<Result<_>>()?;
        let mut stmt = self.conn.prepare(
            "SELECT id, date, cents, label, category_id, bill_id, note, account_id, one_off, skipped
             FROM bank_rows WHERE import_batch_id = ?1 AND NOT saved ORDER BY id",
        )?;
        for f in &mut files {
            f.rows = stmt
                .query_map([f.id], |r| {
                    Ok(BankRow {
                        id: r.get(0)?,
                        date: r.get(1)?,
                        cents: Cents(r.get(2)?),
                        label: r.get(3)?,
                        category_id: r.get(4)?,
                        bill_id: r.get(5)?,
                        note: r.get(6)?,
                        account_id: r.get(7)?,
                        one_off: r.get(8)?,
                        skipped: r.get(9)?,
                    })
                })?
                .collect::<Result<_>>()?;
        }
        Ok(files)
    }

    /// The rows of an open file that an earlier file has too, saved, skipped or still to sort.
    pub fn bank_rows_seen(&self, file: i64) -> Result<HashSet<i64>> {
        rows_seen(&self.conn, file)
    }

    /// Expenses that rows of bank files became or changed, for one file or all.
    pub fn bank_expenses(&self, file: Option<i64>) -> Result<HashSet<i64>> {
        self.conn
            .prepare("SELECT expense_id FROM bank_rows WHERE expense_id IS NOT NULL AND (?1 IS NULL OR import_batch_id = ?1)")?
            .query_map([file], |r| r.get(0))?
            .collect()
    }

    /// Saves what the user chose for rows not saved yet, all or none. Returns
    /// the first id that isn't such a row, having changed nothing, if there is one.
    pub fn sort_bank_rows(&mut self, rows: &[BankRow]) -> Result<Option<i64>> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        for r in rows {
            let n = tx.execute(
                "UPDATE bank_rows SET category_id = ?2, bill_id = ?3, note = ?4, account_id = ?5, one_off = ?6, skipped = ?7 WHERE id = ?1 AND NOT saved",
                params![r.id, r.category_id, r.bill_id, r.note, r.account_id, r.one_off, r.skipped],
            )?;
            if n == 0 {
                return Ok(Some(r.id));
            }
        }
        tx.commit()?;
        Ok(None)
    }

    /// Turns sorted rows into expenses, and closes the file if `done`.
    pub fn save_bank_rows(&mut self, file: i64, saves: &[BankSave], done: bool) -> Result<()> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        for s in saves {
            let e = &s.expense;
            let bill_cents: Option<i64> = match s.bill_id {
                Some(b) if e.cents.0 > 0 => tx
                    .query_row(
                        "SELECT cents FROM bills WHERE id = ?1 AND NOT EXISTS (SELECT 1 FROM expenses WHERE bill_id = ?1 AND date > ?2 AND id <> ?3)",
                        params![b, e.date, e.id],
                        |r| r.get(0),
                    )
                    .optional()?,
                _ => None,
            };
            if bill_cents.is_some() {
                tx.execute("UPDATE bills SET cents = ?2 WHERE id = ?1", params![s.bill_id, e.cents.0])?;
            }
            let mut id = e.id;
            let mut before = None;
            if id == 0 {
                tx.execute(
                    "INSERT INTO expenses (date, cents, category_id, note, account_id, one_off, bill_id, label, import_batch_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![e.date, e.cents.0, e.category_id, e.note, e.account_id, e.one_off, e.bill_id, e.label, file],
                )?;
                id = tx.last_insert_rowid();
            } else {
                before = Some(tx.query_row(
                    "SELECT json_object('date', date, 'cents', cents, 'account_id', account_id, 'one_off', one_off, 'confirmed', confirmed, 'label', label, 'bill_cents', ?2)
                     FROM expenses WHERE id = ?1",
                    params![id, bill_cents],
                    |r| r.get::<_, String>(0),
                )?);
                tx.execute(
                    "UPDATE expenses SET date = ?2, cents = ?3, account_id = ?4, one_off = ?5, label = ?6, confirmed = 1 WHERE id = ?1",
                    params![id, e.date, e.cents.0, e.account_id, e.one_off, e.label],
                )?;
            }
            if before.is_none() && bill_cents.is_some() {
                before = Some(tx.query_row("SELECT json_object('bill_cents', ?1)", [bill_cents], |r| r.get(0))?);
            }
            tx.execute("UPDATE bank_rows SET saved = 1, expense_id = ?2, before = ?3 WHERE id = ?1", params![s.row_id, id, before])?;
        }
        if done {
            tx.execute("UPDATE import_batches SET open = 0 WHERE id = ?1", [file])?;
        }
        tx.commit()
    }
}

/// One label can hold more of the bank's columns than the other. Of identical
/// rows, only as many are seen as one earlier file has: the rest are new.
fn rows_seen(conn: &Connection, file: i64) -> Result<HashSet<i64>> {
    conn.prepare(
        "SELECT r.id FROM bank_rows r WHERE r.import_batch_id = ?1 AND EXISTS (
             SELECT 1 FROM bank_rows o WHERE o.date = r.date AND o.cents = r.cents AND o.import_batch_id < ?1
             AND (instr(o.label, r.label) OR instr(r.label, o.label))
             GROUP BY o.import_batch_id HAVING count(*) >= (
                 SELECT count(*) FROM bank_rows s WHERE s.import_batch_id = ?1 AND s.id <= r.id
                 AND s.date = r.date AND s.cents = r.cents AND s.label = r.label))",
    )?
    .query_map([file], |r| r.get(0))?
    .collect()
}

/// Puts back the bills and their expenses that a bank file's rows changed, and
/// deletes its rows. The expenses it added are deleted with the import.
pub(crate) fn undo_bank_file(tx: &rusqlite::Transaction, file: i64) -> Result<()> {
    // Latest first, so that a bill ends at the amount it had before the first. A
    // bill whose amount was changed since keeps it.
    let bills: Vec<(i64, i64, i64)> = tx
        .prepare(
            "SELECT bill_id, cents, json_extract(before, '$.bill_cents') FROM bank_rows
             WHERE import_batch_id = ?1 AND bill_id IS NOT NULL AND json_extract(before, '$.bill_cents') IS NOT NULL ORDER BY date DESC, id DESC",
        )?
        .query_map([file], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<Result<_>>()?;
    for (bill, now, then) in bills {
        tx.execute("UPDATE bills SET cents = ?3 WHERE id = ?1 AND cents = ?2", [bill, now, then])?;
    }
    tx.execute(
        "UPDATE expenses SET (date, cents, account_id, one_off, confirmed, label) =
             (SELECT before ->> 'date', before ->> 'cents', before ->> 'account_id', before ->> 'one_off', before ->> 'confirmed', before ->> 'label'
              FROM bank_rows WHERE expense_id = expenses.id AND import_batch_id = ?1)
         WHERE id IN (SELECT expense_id FROM bank_rows WHERE import_batch_id = ?1 AND before ->> 'date' IS NOT NULL)",
        [file],
    )?;
    // Rows of open files skipped for being in this one are to sort again.
    let later: Vec<i64> = tx.prepare("SELECT id FROM import_batches WHERE open AND id > ?1")?.query_map([file], |r| r.get(0))?.collect::<Result<_>>()?;
    let seen = later.iter().map(|f| rows_seen(tx, *f)).collect::<Result<Vec<_>>>()?;
    tx.execute("DELETE FROM bank_rows WHERE import_batch_id = ?1", [file])?;
    for (f, before) in later.iter().zip(seen) {
        for id in before.difference(&rows_seen(tx, *f)?) {
            tx.execute("UPDATE bank_rows SET skipped = 0 WHERE id = ?1", [id])?;
        }
    }
    Ok(())
}
