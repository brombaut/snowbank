//! Pay records.

use crate::{Result, Store, insert_batch};
use engine::Cents;
use engine::pay::{Pay, PayKind};
use rusqlite::{Connection, params};

fn insert(conn: &Connection, p: &Pay, batch: Option<i64>) -> Result<i64> {
    conn.execute(
        "INSERT INTO pay (date, source, kind, gross_cents, taxable_benefits_cents, pre_tax_cents, taxes_cents, post_tax_cents, take_home_cents, import_batch_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            p.date, p.source, p.kind.as_str(), p.gross.0, p.taxable_benefits.0, p.pre_tax.0, p.taxes.0, p.post_tax.0, p.take_home.0, batch
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

impl Store {
    /// Pay records, newest first.
    pub fn pay(&self) -> Result<Vec<Pay>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, date, source, kind, gross_cents, taxable_benefits_cents, pre_tax_cents, taxes_cents, post_tax_cents, take_home_cents
             FROM pay ORDER BY date DESC, id DESC",
        )?;
        stmt.query_map([], |r| {
            let kind: String = r.get(3)?;
            Ok(Pay {
                id: r.get(0)?,
                date: r.get(1)?,
                source: r.get(2)?,
                kind: PayKind::parse(&kind).expect("unknown pay kind in database"),
                gross: Cents(r.get(4)?),
                taxable_benefits: Cents(r.get(5)?),
                pre_tax: Cents(r.get(6)?),
                taxes: Cents(r.get(7)?),
                post_tax: Cents(r.get(8)?),
                take_home: Cents(r.get(9)?),
            })
        })?
        .collect()
    }

    /// Adds a pay record; its id is ignored. Returns the new id.
    pub fn add_pay(&self, p: &Pay) -> Result<i64> {
        self.daily_backup()?;
        insert(&self.conn, p, None)
    }

    /// Saves a pay import as one batch. Returns the batch id.
    pub fn add_pay_import(&mut self, name: &str, pay: &[Pay]) -> Result<i64> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        let batch = insert_batch(&tx, name, "pay")?;
        for p in pay {
            insert(&tx, p, Some(batch))?;
        }
        tx.commit()?;
        Ok(batch)
    }

    /// Replaces a pay record. Returns false if there is no such record.
    pub fn update_pay(&self, p: &Pay) -> Result<bool> {
        self.daily_backup()?;
        let n = self.conn.execute(
            "UPDATE pay SET date = ?2, source = ?3, kind = ?4, gross_cents = ?5, taxable_benefits_cents = ?6, pre_tax_cents = ?7,
                    taxes_cents = ?8, post_tax_cents = ?9, take_home_cents = ?10 WHERE id = ?1",
            params![
                p.id, p.date, p.source, p.kind.as_str(), p.gross.0, p.taxable_benefits.0, p.pre_tax.0, p.taxes.0, p.post_tax.0, p.take_home.0
            ],
        )?;
        Ok(n == 1)
    }

    /// Deletes a pay record. Returns false if there is no such record.
    pub fn delete_pay(&self, id: i64) -> Result<bool> {
        self.daily_backup()?;
        Ok(self.conn.execute("DELETE FROM pay WHERE id = ?1", [id])? == 1)
    }
}
