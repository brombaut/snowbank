//! Pay and other income. They never change balances or net worth.

use crate::Cents;
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PayKind {
    /// Income from work: counts as gross pay and earned income.
    #[default]
    Pay,
    /// Anything else received, such as a tax refund or a gift.
    Other,
}

impl PayKind {
    pub fn as_str(self) -> &'static str {
        match self {
            PayKind::Pay => "pay",
            PayKind::Other => "other",
        }
    }

    pub fn parse(s: &str) -> Option<PayKind> {
        [PayKind::Pay, PayKind::Other].into_iter().find(|k| k.as_str() == s)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, ToSchema)]
pub struct Pay {
    pub id: i64,
    /// The day it was paid.
    pub date: NaiveDate,
    /// The employer, or where it came from.
    pub source: String,
    pub kind: PayKind,
    /// Before deductions, without taxable benefits.
    pub gross: Cents,
    /// Taxed but not paid out, such as employer insurance premiums.
    pub taxable_benefits: Cents,
    /// Deducted before tax, such as a group RRSP.
    pub pre_tax: Cents,
    /// Income tax, QPP or CPP, EI and QPIP.
    pub taxes: Cents,
    /// Deducted after tax, such as insurance.
    pub post_tax: Cents,
    /// The amount received.
    pub take_home: Cents,
}

/// Take-home from the other figures: gross less every deduction.
pub fn take_home(gross: Cents, pre_tax: Cents, taxes: Cents, post_tax: Cents) -> Cents {
    gross - pre_tax - taxes - post_tax
}

/// A calendar year's pay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct YearPay {
    pub year: i32,
    /// Number of pays, without other income.
    pub count: usize,
    pub gross: Cents,
    pub taxable_benefits: Cents,
    pub pre_tax: Cents,
    pub taxes: Cents,
    pub post_tax: Cents,
    pub take_home: Cents,
    /// Other income received; not in the figures above.
    pub other: Cents,
}

/// Totals by year, newest first; years without any are left out.
pub fn by_year(pay: &[Pay]) -> Vec<YearPay> {
    let mut years: Vec<i32> = pay.iter().map(|p| p.date.year()).collect();
    years.sort_unstable_by(|a, b| b.cmp(a));
    years.dedup();
    years
        .into_iter()
        .map(|year| {
            let of = |kind: PayKind| pay.iter().filter(move |p| p.date.year() == year && p.kind == kind);
            let sum = |f: fn(&Pay) -> Cents| of(PayKind::Pay).fold(Cents(0), |a, p| a + f(p));
            YearPay {
                year,
                count: of(PayKind::Pay).count(),
                gross: sum(|p| p.gross),
                taxable_benefits: sum(|p| p.taxable_benefits),
                pre_tax: sum(|p| p.pre_tax),
                taxes: sum(|p| p.taxes),
                post_tax: sum(|p| p.post_tax),
                take_home: sum(|p| p.take_home),
                other: of(PayKind::Other).fold(Cents(0), |a, p| a + p.take_home),
            }
        })
        .collect()
}
