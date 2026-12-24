//! Expenses and their categories. They never change balances or net worth.

use crate::Cents;
use chrono::NaiveDate;
use serde::Serialize;
use utoipa::ToSchema;

/// An expense category, in a group: Food → Groceries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Category {
    pub id: i64,
    pub group: String,
    pub name: String,
    /// True for a cost that stays about the same each month (rent,
    /// insurance), false for one that varies (groceries).
    pub fixed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Expense {
    pub id: i64,
    pub date: NaiveDate,
    /// The user's cost. Negative for a refund.
    pub cents: Cents,
    pub category_id: i64,
    pub note: Option<String>,
    /// The account it was paid from, if recorded. Its balance isn't changed.
    pub account_id: Option<i64>,
}
