//! Recurring bills, and the expenses they fill in.

use crate::{Result, Store};
use chrono::NaiveDate;
use engine::Cents;
use engine::bills::Bill;
use rusqlite::params;

impl Store {
    /// Bills, the next one due first.
    pub fn bills(&self) -> Result<Vec<Bill>> {
        let mut stmt = self.conn.prepare("SELECT id, category_id, note, account_id, cents, months, start, next FROM bills ORDER BY next, id")?;
        stmt.query_map([], |r| {
            Ok(Bill {
                id: r.get(0)?,
                category_id: r.get(1)?,
                note: r.get(2)?,
                account_id: r.get(3)?,
                cents: Cents(r.get(4)?),
                months: r.get(5)?,
                start: r.get(6)?,
                next: r.get(7)?,
            })
        })?
        .collect()
    }

    /// Adds a bill; its id is ignored. Returns the new id.
    pub fn add_bill(&self, b: &Bill) -> Result<i64> {
        self.daily_backup()?;
        self.conn.execute(
            "INSERT INTO bills (category_id, note, account_id, cents, months, start, next) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![b.category_id, b.note, b.account_id, b.cents.0, b.months, b.start, b.next],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Replaces a bill. The expenses it filled in stay as they are.
    pub fn update_bill(&self, b: &Bill) -> Result<()> {
        self.daily_backup()?;
        self.conn.execute(
            "UPDATE bills SET category_id = ?2, note = ?3, account_id = ?4, cents = ?5, months = ?6, start = ?7, next = ?8 WHERE id = ?1",
            params![b.id, b.category_id, b.note, b.account_id, b.cents.0, b.months, b.start, b.next],
        )?;
        Ok(())
    }

    /// Deletes a bill; its expenses stay. Returns false if there is no such bill.
    pub fn delete_bill(&mut self, id: i64) -> Result<bool> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        tx.execute("UPDATE expenses SET bill_id = NULL WHERE bill_id = ?1", [id])?;
        let n = tx.execute("DELETE FROM bills WHERE id = ?1", [id])?;
        tx.commit()?;
        Ok(n == 1)
    }

    /// Records an expense for every bill date up to `today`, to be confirmed.
    /// Where the month already has that expense, entered or imported, that one
    /// becomes the bill's instead. Returns how many were filled in.
    pub fn fill_bills(&mut self, today: NaiveDate) -> Result<usize> {
        let due: Vec<Bill> = self.bills()?.into_iter().filter(|b| b.next <= today).collect();
        if due.is_empty() {
            return Ok(0);
        }
        self.daily_backup()?;
        let mut unclaimed: Vec<_> = self.expenses(None, None, None)?.into_iter().filter(|e| e.bill_id.is_none()).collect();
        let tx = self.conn.transaction()?;
        let mut filled = 0;
        for mut b in due {
            while b.next <= today {
                if let Some(i) = unclaimed.iter().position(|e| b.matches(e, b.next)) {
                    tx.execute("UPDATE expenses SET bill_id = ?2 WHERE id = ?1", params![unclaimed.remove(i).id, b.id])?;
                } else {
                    tx.execute(
                        "INSERT INTO expenses (date, cents, category_id, note, account_id, bill_id, confirmed) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
                        params![b.next, b.cents.0, b.category_id, b.note, b.account_id, b.id],
                    )?;
                    filled += 1;
                }
                b.next = b.after_next();
            }
            tx.execute("UPDATE bills SET next = ?2 WHERE id = ?1", params![b.id, b.next])?;
        }
        tx.commit()?;
        Ok(filled)
    }
}
