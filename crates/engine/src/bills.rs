//! Recurring bills: costs that come back every so many months.

use crate::Cents;
use crate::expenses::{Category, Expense};
use chrono::{Datelike, Months, NaiveDate};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Bill {
    pub id: i64,
    pub category_id: i64,
    pub note: Option<String>,
    /// The account it is paid from, if recorded.
    pub account_id: Option<i64>,
    /// The amount to fill in: the last one confirmed.
    pub cents: Cents,
    /// Months from one to the next: 1 for monthly, 12 for yearly.
    pub months: u32,
    /// Later dates keep this one's day of the month, where the month has it.
    #[serde(skip)]
    pub start: NaiveDate,
    /// The next date it is filled in.
    pub next: NaiveDate,
}

/// A bill the expenses look like they have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct SuggestedBill {
    pub category_id: i64,
    pub note: Option<String>,
    pub account_id: Option<i64>,
    pub cents: Cents,
    pub months: u32,
    pub next: NaiveDate,
}

/// A number per month, one apart from the next.
pub fn month(d: NaiveDate) -> i32 {
    d.year() * 12 + d.month0() as i32
}

fn same_note(a: &Option<String>, b: &Option<String>) -> bool {
    let key = |n: &Option<String>| n.as_deref().unwrap_or("").trim().to_lowercase();
    key(a) == key(b)
}

impl Bill {
    /// The first date after `next`, counted from `start` so that the 31st
    /// comes back after a shorter month.
    pub fn after_next(&self) -> NaiveDate {
        let n = (month(self.next) - month(self.start)) as u32 / self.months + 1;
        self.start + Months::new(n * self.months)
    }

    /// Whether an expense is this bill's for the month of `date`.
    pub fn matches(&self, e: &Expense, date: NaiveDate) -> bool {
        e.category_id == self.category_id && same_note(&e.note, &self.note) && month(e.date) == month(date)
    }
}

/// Fixed costs recorded exactly once in each of the last three months they
/// could be, that no bill covers yet. `expenses` come newest first. Ones not
/// recorded since two months before `today` are left out as stopped.
pub fn suggested(expenses: &[Expense], categories: &[Category], bills: &[Bill], today: NaiveDate) -> Vec<SuggestedBill> {
    let mut out: Vec<SuggestedBill> = vec![];
    for c in categories.iter().filter(|c| c.fixed) {
        let of: Vec<&Expense> = expenses.iter().filter(|e| e.category_id == c.id && e.date <= today).collect();
        for (i, last) in of.iter().enumerate() {
            let newest = !of[..i].iter().any(|e| same_note(&e.note, &last.note));
            let billed = bills.iter().any(|b| b.category_id == c.id && same_note(&b.note, &last.note));
            let monthly = || (0..3).all(|k| of.iter().filter(|e| same_note(&e.note, &last.note) && month(e.date) == month(last.date) - k).count() == 1);
            if newest && !billed && last.cents.0 > 0 && month(today) - month(last.date) <= 2 && monthly() {
                out.push(SuggestedBill {
                    category_id: c.id,
                    note: last.note.clone(),
                    account_id: last.account_id,
                    cents: last.cents,
                    months: 1,
                    next: last.date + Months::new(1),
                });
            }
        }
    }
    out
}
