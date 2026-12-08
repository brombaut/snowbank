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

impl Cents {
    /// `pct` percent of this amount, rounded half away from zero.
    pub fn percent(self, pct: u8) -> Cents {
        let p = self.0 * pct as i64;
        let (q, rem) = (p / 100, p % 100);
        Cents(if rem.abs() * 2 >= 100 { q + p.signum() } else { q })
    }
}

/// `1234567` -> `$12,345.67`. Used in messages; the UI formats its own figures.
impl std::fmt::Display for Cents {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let abs = self.0.unsigned_abs();
        let dollars = (abs / 100).to_string();
        let mut grouped = String::new();
        for (i, c) in dollars.chars().enumerate() {
            if i > 0 && (dollars.len() - i) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(c);
        }
        let sign = if self.0 < 0 { "-" } else { "" };
        write!(f, "{sign}${grouped}.{:02}", abs % 100)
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

    /// Investment and registered accounts: money in and out is recorded at
    /// check-in, so growth can be told apart from contributions.
    pub fn tracks_movements(self) -> bool {
        match self {
            AccountKind::Tfsa | AccountKind::Rrsp | AccountKind::Fhsa | AccountKind::NonRegistered => true,
            AccountKind::Cash | AccountKind::CreditCard | AccountKind::Loan => false,
        }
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
    /// The user's share in percent: 100 unless the account is joint.
    pub share_pct: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MovementKind {
    Contribution,
    Withdrawal,
    /// Moved directly from another registered account.
    TransferIn,
    /// Moved directly to another registered account.
    TransferOut,
}

impl MovementKind {
    pub const ALL: [MovementKind; 4] = [
        MovementKind::Contribution,
        MovementKind::Withdrawal,
        MovementKind::TransferIn,
        MovementKind::TransferOut,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            MovementKind::Contribution => "contribution",
            MovementKind::Withdrawal => "withdrawal",
            MovementKind::TransferIn => "transfer_in",
            MovementKind::TransferOut => "transfer_out",
        }
    }

    pub fn parse(s: &str) -> Option<MovementKind> {
        MovementKind::ALL.into_iter().find(|k| k.as_str() == s)
    }

    pub fn is_transfer(self) -> bool {
        matches!(self, MovementKind::TransferIn | MovementKind::TransferOut)
    }

    /// Positive for money into the account.
    pub fn signed(self, cents: Cents) -> Cents {
        match self {
            MovementKind::Contribution | MovementKind::TransferIn => cents,
            MovementKind::Withdrawal | MovementKind::TransferOut => Cents(-cents.0),
        }
    }
}

/// Money moved in or out of an account since its previous check-in.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Movement {
    pub account_id: i64,
    pub kind: MovementKind,
    /// Always positive; `kind` gives the direction.
    pub cents: Cents,
    /// For a transfer, the other account when it is tracked in Snowbank.
    #[serde(default)]
    pub counterpart_account_id: Option<i64>,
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
    /// The whole account's balance. None when the account has no check-in
    /// on or before the date.
    pub balance: Option<Figure>,
    /// The user's share of the balance, as counted in net worth.
    pub counted: Option<Figure>,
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
            let fig = |cents| Figure {
                cents,
                provenance: Provenance::Recorded,
                as_of: latest.map_or(as_of, |b| b.date),
            };
            AccountLine {
                account: a.clone(),
                balance: latest.map(|b| fig(b.cents)),
                counted: latest.map(|b| fig(b.cents.percent(a.share_pct))),
            }
        })
        .collect();

    let sum = |liability: bool| -> Cents {
        lines
            .iter()
            .filter(|l| l.account.kind.is_liability() == liability)
            .filter_map(|l| l.counted.as_ref().map(|f| f.cents))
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

/// Something to look at before saving. Doesn't block the save.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Flag {
    pub code: FlagCode,
    pub account_id: Option<i64>,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FlagCode {
    /// The account already has a balance on this date.
    DuplicateDate,
    /// A balance changed by much more than the money moved in or out explains.
    LargeChange,
}

/// A large change is more than this share of the previous balance ...
const LARGE_CHANGE_PCT: u8 = 20;
/// ... and more than this amount.
const LARGE_CHANGE_MIN: Cents = Cents(1_000_00);

/// Flags for a new check-in, given what is already recorded.
pub fn check_in_flags(
    accounts: &[Account],
    recorded: &[Balance],
    date: NaiveDate,
    new_balances: &[(i64, Cents)],
    new_movements: &[Movement],
) -> Vec<Flag> {
    let mut flags = vec![];
    for &(id, cents) in new_balances {
        let Some(account) = accounts.iter().find(|a| a.id == id) else { continue };
        if let Some(same_day) = recorded.iter().rev().find(|b| b.account_id == id && b.date == date) {
            flags.push(Flag {
                code: FlagCode::DuplicateDate,
                account_id: Some(id),
                message: format!(
                    "{} already has a balance on {date} ({}). Both are kept; this one counts.",
                    account.name, same_day.cents
                ),
            });
            continue;
        }
        if !account.kind.tracks_movements() {
            continue;
        }
        let Some(prev) = recorded
            .iter()
            .filter(|b| b.account_id == id && b.date <= date)
            .fold(None::<&Balance>, |best, b| match best {
                Some(x) if x.date > b.date => Some(x),
                _ => Some(b),
            })
        else {
            continue;
        };
        let moved: Cents = new_movements
            .iter()
            .filter(|m| m.account_id == id)
            .map(|m| m.kind.signed(m.cents))
            .sum();
        let unexplained = cents - prev.cents - moved;
        let limit = Cents(prev.cents.0.abs()).percent(LARGE_CHANGE_PCT).max(LARGE_CHANGE_MIN);
        if unexplained.0.abs() > limit.0 {
            flags.push(Flag {
                code: FlagCode::LargeChange,
                account_id: Some(id),
                message: if moved == Cents(0) {
                    format!(
                        "{} went from {} to {} with no money in or out recorded. Check the balance, or record the contribution or withdrawal.",
                        account.name, prev.cents, cents
                    )
                } else {
                    format!(
                        "{} went from {} to {}, but money in or out explains only {} of the change. Check the balance and the amounts moved.",
                        account.name, prev.cents, cents, moved
                    )
                },
            });
        }
    }
    flags
}

