//! Loans: details and the projected payoff date.

use crate::{Cents, CheckIn};
use chrono::NaiveDate;
use rust_decimal::{Decimal, MathematicalOps, prelude::ToPrimitive};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Frequency {
    Monthly,
    /// Twice a month.
    SemiMonthly,
    /// Every two weeks.
    Biweekly,
    Weekly,
}

impl Frequency {
    pub fn as_str(self) -> &'static str {
        match self {
            Frequency::Monthly => "monthly",
            Frequency::SemiMonthly => "semi_monthly",
            Frequency::Biweekly => "biweekly",
            Frequency::Weekly => "weekly",
        }
    }

    pub fn parse(s: &str) -> Option<Frequency> {
        [Frequency::Monthly, Frequency::SemiMonthly, Frequency::Biweekly, Frequency::Weekly].into_iter().find(|f| f.as_str() == s)
    }

    fn per_year(self) -> u32 {
        match self {
            Frequency::Monthly => 12,
            Frequency::SemiMonthly => 24,
            Frequency::Biweekly => 26,
            Frequency::Weekly => 52,
        }
    }

    /// The date of payment `n` (1-based) after `start`.
    fn date(self, start: NaiveDate, n: u32) -> NaiveDate {
        match self {
            Frequency::Monthly => start + chrono::Months::new(n),
            // Every half month: whole months, plus 15 days on odd payments.
            Frequency::SemiMonthly => start + chrono::Months::new(n / 2) + chrono::Days::new(15 * u64::from(n % 2)),
            Frequency::Biweekly => start + chrono::Days::new(14 * u64::from(n)),
            Frequency::Weekly => start + chrono::Days::new(7 * u64::from(n)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Compounding {
    /// Fixed-rate mortgages in Canada.
    SemiAnnual,
    Monthly,
}

impl Compounding {
    pub fn as_str(self) -> &'static str {
        match self {
            Compounding::SemiAnnual => "semi_annual",
            Compounding::Monthly => "monthly",
        }
    }

    pub fn parse(s: &str) -> Option<Compounding> {
        [Compounding::SemiAnnual, Compounding::Monthly].into_iter().find(|c| c.as_str() == s)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LoanDetails {
    /// Nominal annual interest rate, percent.
    pub rate_pct: Decimal,
    /// Payment per period, for the whole loan.
    pub payment: Cents,
    pub frequency: Frequency,
    pub compounding: Compounding,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Payoff {
    pub account_id: i64,
    pub details: LoanDetails,
    /// Latest recorded balance (whole loan) and its date.
    pub balance: Cents,
    pub as_of: NaiveDate,
    /// The first recorded balance, for progress.
    pub first_balance: Cents,
    pub first_as_of: NaiveDate,
    /// Projected date of the last payment; null when the payment doesn't cover
    /// the interest, so the loan is never paid off.
    pub payoff_date: Option<NaiveDate>,
    pub payments_left: Option<u32>,
    /// Interest still to pay at this rate and payment.
    pub interest_left: Option<Cents>,
}

/// Projects the payoff from the latest balance: each period the balance grows
/// by the periodic rate and the payment comes off; the last payment is partial.
pub fn payoff(account_id: i64, details: &LoanDetails, check_ins: &[CheckIn]) -> Option<Payoff> {
    let mut balances = check_ins.iter().flat_map(|c| c.balances.iter().filter(|b| b.account_id == account_id).map(move |b| (c.date, b.cents)));
    let first = balances.next()?;
    let (as_of, balance) = balances.last().unwrap_or(first);

    let r = details.rate_pct / Decimal::ONE_HUNDRED;
    let effective_annual = match details.compounding {
        Compounding::SemiAnnual => (Decimal::ONE + r / Decimal::TWO).powi(2),
        Compounding::Monthly => (Decimal::ONE + r / Decimal::from(12)).powi(12),
    };
    let periodic = effective_annual.powd(Decimal::ONE / Decimal::from(details.frequency.per_year())) - Decimal::ONE;

    let payment = Decimal::from(details.payment.0);
    let mut left = Decimal::from(balance.0);
    let mut interest = Decimal::ZERO;
    let mut n = 0u32;
    let max = details.frequency.per_year() * 100; // a century of payments
    let paid_off = loop {
        if left <= Decimal::ZERO {
            break true;
        }
        if n >= max {
            break false;
        }
        let i = (left * periodic).round();
        if i >= payment {
            break false;
        }
        interest += i;
        left = left + i - payment;
        n += 1;
    };
    let cents = |d: Decimal| Cents(d.to_i64().unwrap_or(i64::MAX));
    Some(Payoff {
        account_id,
        details: details.clone(),
        balance,
        as_of,
        first_balance: first.1,
        first_as_of: first.0,
        payoff_date: paid_off.then(|| details.frequency.date(as_of, n)),
        payments_left: paid_off.then_some(n),
        interest_left: paid_off.then(|| cents(interest)),
    })
}
