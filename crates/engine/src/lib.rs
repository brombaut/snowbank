//! Pure calculations: facts in, results out. No I/O.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::ops::{Add, Sub};
use utoipa::ToSchema;

/// Money as integer cents. Not interchangeable with plain integers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize, ToSchema)]
#[serde(transparent)]
pub struct Cents(pub i64);

impl Add for Cents {
    type Output = Cents;
    fn add(self, o: Cents) -> Cents {
        Cents(self.0 + o.0)
    }
}

impl Sub for Cents {
    type Output = Cents;
    fn sub(self, o: Cents) -> Cents {
        Cents(self.0 - o.0)
    }
}

impl std::iter::Sum for Cents {
    fn sum<I: Iterator<Item = Cents>>(iter: I) -> Cents {
        iter.fold(Cents(0), Add::add)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AccountKind {
    Tfsa,
    Rrsp,
    Fhsa,
    NonRegistered,
    Cash,
    CreditCard,
    Loan,
}

impl AccountKind {
    pub const ALL: [AccountKind; 7] = [
        AccountKind::Tfsa,
        AccountKind::Rrsp,
        AccountKind::Fhsa,
        AccountKind::NonRegistered,
        AccountKind::Cash,
        AccountKind::CreditCard,
        AccountKind::Loan,
    ];

    /// Stable name, used in the API and the database.
    pub fn as_str(self) -> &'static str {
        match self {
            AccountKind::Tfsa => "tfsa",
            AccountKind::Rrsp => "rrsp",
            AccountKind::Fhsa => "fhsa",
            AccountKind::NonRegistered => "non_registered",
            AccountKind::Cash => "cash",
            AccountKind::CreditCard => "credit_card",
            AccountKind::Loan => "loan",
        }
    }

    pub fn parse(s: &str) -> Option<AccountKind> {
        AccountKind::ALL.into_iter().find(|k| k.as_str() == s)
    }

    /// Liability balances are recorded as the amount owed and subtracted from net worth.
    pub fn is_liability(self) -> bool {
        match self {
            AccountKind::CreditCard | AccountKind::Loan => true,
            AccountKind::Tfsa
            | AccountKind::Rrsp
            | AccountKind::Fhsa
            | AccountKind::NonRegistered
            | AccountKind::Cash => false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub kind: AccountKind,
}

/// One recorded balance: an account's value on a check-in date.
#[derive(Debug, Clone)]
pub struct Balance {
    pub account_id: i64,
    pub date: NaiveDate,
    pub cents: Cents,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    /// Entered or confirmed by the user.
    Recorded,
}

/// An amount with where it came from.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Figure {
    pub cents: Cents,
    pub provenance: Provenance,
    pub as_of: NaiveDate,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AccountLine {
    pub account: Account,
    /// None when the account has no check-in on or before the date.
    pub balance: Option<Figure>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct NetWorth {
    pub as_of: NaiveDate,
    pub assets: Figure,
    pub liabilities: Figure,
    pub net_worth: Figure,
    pub accounts: Vec<AccountLine>,
}

/// Net worth on a date. Each account counts at its latest recorded balance
/// on or before that date (check-ins are partial).
pub fn net_worth(accounts: &[Account], balances: &[Balance], as_of: NaiveDate) -> NetWorth {
    let lines: Vec<AccountLine> = accounts
        .iter()
        .map(|a| {
            // Later entries win on equal dates, so callers pass balances in recording order.
            let latest = balances
                .iter()
                .filter(|b| b.account_id == a.id && b.date <= as_of)
                .fold(None::<&Balance>, |best, b| match best {
                    Some(x) if x.date > b.date => Some(x),
                    _ => Some(b),
                });
            AccountLine {
                account: a.clone(),
                balance: latest.map(|b| Figure {
                    cents: b.cents,
                    provenance: Provenance::Recorded,
                    as_of: b.date,
                }),
            }
        })
        .collect();

    let sum = |liability: bool| -> Cents {
        lines
            .iter()
            .filter(|l| l.account.kind.is_liability() == liability)
            .filter_map(|l| l.balance.as_ref().map(|f| f.cents))
            .sum()
    };
    let assets = sum(false);
    let liabilities = sum(true);
    let fig = |cents| Figure {
        cents,
        provenance: Provenance::Recorded,
        as_of,
    };

    NetWorth {
        as_of,
        assets: fig(assets),
        liabilities: fig(liabilities),
        net_worth: fig(assets - liabilities),
        accounts: lines,
    }
}
