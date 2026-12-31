//! Expense and category records.

use crate::{Result, Store, insert_batch};
use chrono::NaiveDate;
use engine::Cents;
use engine::expenses::{Category, Expense};
use rusqlite::{OptionalExtension, Row, params};
use std::collections::HashMap;

fn read_expense(r: &Row) -> Result<Expense> {
    Ok(Expense {
        id: r.get(0)?,
        date: r.get(1)?,
        cents: Cents(r.get(2)?),
        category_id: r.get(3)?,
        note: r.get(4)?,
        account_id: r.get(5)?,
        bill_id: r.get(6)?,
        confirmed: r.get(7)?,
        one_off: r.get(8)?,
        label: r.get(9)?,
    })
}

impl Store {
    /// Categories, by group then name.
    pub fn categories(&self) -> Result<Vec<Category>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, group_name, name, fixed FROM categories ORDER BY group_name COLLATE NOCASE, name COLLATE NOCASE",
        )?;
        stmt.query_map([], |r| Ok(Category { id: r.get(0)?, group: r.get(1)?, name: r.get(2)?, fixed: r.get(3)? }))?
            .collect()
    }

    /// Adds a category; its id is ignored. Returns the new id.
    pub fn add_category(&self, c: &Category) -> Result<i64> {
        self.daily_backup()?;
        self.conn.execute(
            "INSERT INTO categories (group_name, name, fixed) VALUES (?1, ?2, ?3)",
            params![c.group, c.name, c.fixed],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Saves changed categories, all or none.
    pub fn update_categories(&mut self, categories: &[Category]) -> Result<()> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        for c in categories {
            tx.execute(
                "UPDATE categories SET group_name = ?2, name = ?3, fixed = ?4 WHERE id = ?1",
                params![c.id, c.group, c.name, c.fixed],
            )?;
        }
        tx.commit()
    }

    /// How many expenses and recurring bills a category has.
    pub fn category_uses(&self, id: i64) -> Result<(i64, i64)> {
        self.conn.query_row(
            "SELECT (SELECT count(*) FROM expenses WHERE category_id = ?1), (SELECT count(*) FROM bills WHERE category_id = ?1)",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
    }

    /// Deletes a category, first moving its expenses and bills to `move_to` if given.
    pub fn delete_category(&mut self, id: i64, move_to: Option<i64>) -> Result<()> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        if let Some(to) = move_to {
            tx.execute("UPDATE expenses SET category_id = ?2 WHERE category_id = ?1", [id, to])?;
            tx.execute("UPDATE bills SET category_id = ?2 WHERE category_id = ?1", [id, to])?;
            tx.execute("UPDATE bank_rows SET category_id = ?2 WHERE category_id = ?1", [id, to])?;
        }
        tx.execute("DELETE FROM categories WHERE id = ?1", [id])?;
        tx.commit()
    }

    /// Expenses from `from` to `to` inclusive, newest first; `None` leaves
    /// that filter out.
    pub fn expenses(&self, from: Option<NaiveDate>, to: Option<NaiveDate>, category_id: Option<i64>) -> Result<Vec<Expense>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, date, cents, category_id, note, account_id, bill_id, confirmed, one_off, label FROM expenses
             WHERE (?1 IS NULL OR date >= ?1) AND (?2 IS NULL OR date <= ?2) AND (?3 IS NULL OR category_id = ?3)
             ORDER BY date DESC, id DESC",
        )?;
        stmt.query_map(params![from, to, category_id], read_expense)?.collect()
    }

    pub fn expense(&self, id: i64) -> Result<Option<Expense>> {
        self.conn
            .query_row("SELECT id, date, cents, category_id, note, account_id, bill_id, confirmed, one_off, label FROM expenses WHERE id = ?1", [id], read_expense)
            .optional()
    }

    /// Adds an expense; its id is ignored. Returns the new id.
    pub fn add_expense(&self, e: &Expense) -> Result<i64> {
        self.daily_backup()?;
        self.conn.execute(
            "INSERT INTO expenses (date, cents, category_id, note, account_id, one_off) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![e.date, e.cents.0, e.category_id, e.note, e.account_id, e.one_off],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Saves an expense import as one batch. The new categories carry
    /// temporary ids, which the expenses refer to. Returns the batch id.
    pub fn add_expense_import(&mut self, name: &str, new_categories: &[Category], expenses: &[Expense]) -> Result<i64> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        let batch = insert_batch(&tx, name, "expenses")?;
        let mut ids = HashMap::new();
        for c in new_categories {
            tx.execute(
                "INSERT INTO categories (group_name, name, fixed, import_batch_id) VALUES (?1, ?2, ?3, ?4)",
                params![c.group, c.name, c.fixed, batch],
            )?;
            ids.insert(c.id, tx.last_insert_rowid());
        }
        for e in expenses {
            let category = ids.get(&e.category_id).unwrap_or(&e.category_id);
            tx.execute(
                "INSERT INTO expenses (date, cents, category_id, note, account_id, one_off, import_batch_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![e.date, e.cents.0, category, e.note, e.account_id, e.one_off, batch],
            )?;
        }
        tx.commit()?;
        Ok(batch)
    }

    /// Replaces an expense, which confirms it. If it is the latest a bill
    /// filled in, the bill's next ones use its amount. Returns false if there
    /// is no such expense.
    pub fn update_expense(&mut self, e: &Expense) -> Result<bool> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        if e.cents.0 > 0 {
            tx.execute(
                "UPDATE bills SET cents = ?2 WHERE id = (
                     SELECT bill_id FROM expenses e WHERE id = ?1 AND confirmed = 0
                     AND NOT EXISTS (SELECT 1 FROM expenses l WHERE l.bill_id = e.bill_id AND l.date > e.date))",
                params![e.id, e.cents.0],
            )?;
        }
        let n = tx.execute(
            "UPDATE expenses SET date = ?2, cents = ?3, category_id = ?4, note = ?5, account_id = ?6, one_off = ?7, confirmed = 1 WHERE id = ?1",
            params![e.id, e.date, e.cents.0, e.category_id, e.note, e.account_id, e.one_off],
        )?;
        tx.commit()?;
        Ok(n == 1)
    }

    /// Marks expenses as one-off or not, all or none. Returns the first id
    /// that isn't an expense, having changed nothing, if there is one.
    pub fn set_one_off(&mut self, ids: &[i64], one_off: bool) -> Result<Option<i64>> {
        self.daily_backup()?;
        let tx = self.conn.transaction()?;
        for id in ids {
            if tx.execute("UPDATE expenses SET one_off = ?2 WHERE id = ?1", params![id, one_off])? == 0 {
                return Ok(Some(*id));
            }
        }
        tx.commit()?;
        Ok(None)
    }

    /// Deletes an expense. Returns false if there is no such expense.
    pub fn delete_expense(&self, id: i64) -> Result<bool> {
        self.daily_backup()?;
        Ok(self.conn.execute("DELETE FROM expenses WHERE id = ?1", [id])? == 1)
    }
}
