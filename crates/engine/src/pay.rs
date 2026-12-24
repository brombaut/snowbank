//! Pay and other income. They never change balances or net worth.

use crate::Cents;
use crate::spending::{Span, back, compared_to, jan1, month_end, month_start, months_between};
use chrono::{Datelike, Days, NaiveDate};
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

/// Where gross pay went.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct PaySplit {
    pub gross: Cents,
    pub take_home: Cents,
    pub taxes: Cents,
    /// Pre-tax and post-tax.
    pub deductions: Cents,
    /// Take-home as a percentage of gross, to one decimal; null without gross pay.
    pub kept: Option<f64>,
}

/// One bar of the chart: a month, or a year when all years are shown.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PayColumn {
    pub from: NaiveDate,
    /// False before the first month with pay and after the last.
    pub recorded: bool,
    pub split: PaySplit,
}

/// A year's pay, or all years', without other income.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PayReport {
    pub from: NaiveDate,
    /// The last day compared: today in the current month, the end of the last
    /// month with pay in a year still being recorded, else the period's end.
    pub to: NaiveDate,
    pub total: PaySplit,
    /// The same days of the year before, if its pay was recorded from January.
    pub previous_from: Option<NaiveDate>,
    pub previous_to: Option<NaiveDate>,
    pub previous: Option<PaySplit>,
    pub columns: Vec<PayColumn>,
}

/// Pay over `year`, or all years. None without any pay from work.
pub fn report(pay: &[Pay], year: Option<i32>, today: NaiveDate) -> Option<PayReport> {
    let work: Vec<&Pay> = pay.iter().filter(|p| p.kind == PayKind::Pay).collect();
    let (first, last) = (work.iter().map(|p| p.date).min()?, work.iter().map(|p| p.date).max()?);
    let (first, last_end) = (month_start(first), month_end(last));
    let whole = |y: i32| (jan1(y), jan1(y + 1) - Days::new(1));
    let (from, end) = year.map_or((first, last_end), whole);
    let to = compared_to((from, end), last_end, today);
    let previous = year.map(|y| (jan1(y - 1), back(to, 12))).filter(|p| p.0 >= first);

    let split = |span: Span| {
        let sum = |f: fn(&Pay) -> Cents| work.iter().filter(|p| (span.0..=span.1).contains(&p.date)).fold(Cents(0), |a, p| a + f(p));
        let (gross, take_home) = (sum(|p| p.gross), sum(|p| p.take_home));
        PaySplit {
            gross,
            take_home,
            taxes: sum(|p| p.taxes),
            deductions: sum(|p| p.pre_tax + p.post_tax),
            kept: (gross.0 != 0).then(|| (take_home.0 as f64 / gross.0 as f64 * 1000.0).round() / 10.0),
        }
    };
    let spans: Vec<Span> = match year {
        Some(_) => months_between(from, end).into_iter().map(|m| (m, month_end(m))).collect(),
        None => (first.year()..=last.year()).map(whole).collect(),
    };
    Some(PayReport {
        from,
        to,
        total: split((from, end)),
        previous_from: previous.map(|p| p.0),
        previous_to: previous.map(|p| p.1),
        previous: previous.map(split),
        columns: spans.into_iter().map(|s| PayColumn { from: s.0, recorded: s.1 >= first && s.0 <= last_end, split: split(s) }).collect(),
    })
}
