//! Bank files: rows the user sorts into expenses.

use crate::Cents;
use chrono::NaiveDate;
use serde::Serialize;
use utoipa::ToSchema;

/// A row still to save. It becomes an expense once it has a category or a bill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BankRow {
    pub id: i64,
    pub date: NaiveDate,
    /// Money out. Negative for money in.
    pub cents: Cents,
    /// The bank's description.
    pub label: String,
    pub category_id: Option<i64>,
    /// The recurring bill it pays, instead of a category.
    pub bill_id: Option<i64>,
    pub note: Option<String>,
    pub account_id: Option<i64>,
    pub one_off: bool,
    /// Left out: a card payment, a transfer, pay.
    pub skipped: bool,
}

impl BankRow {
    pub fn sorted(&self) -> bool {
        !self.skipped && (self.category_id.is_some() || self.bill_id.is_some())
    }
}
