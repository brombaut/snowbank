//! Pure calculations: facts in, results out. No I/O.

pub mod bank;
pub mod bills;
pub mod cashflow;
pub mod expenses;
pub mod milestones;
pub mod pace;
pub mod pay;
pub mod room;
pub mod spending;
pub mod loans;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::ops::{Add, Sub};
use utoipa::ToSchema;

/// Money as integer cents. Not interchangeable with plain integers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize, ToSchema)]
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
    /// A home or other property, at its estimated value.
    Property,
    CreditCard,
    Loan,
}

impl AccountKind {
    pub const ALL: [AccountKind; 8] = [
        AccountKind::Tfsa,
        AccountKind::Rrsp,
        AccountKind::Fhsa,
        AccountKind::NonRegistered,
        AccountKind::Cash,
        AccountKind::Property,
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
            AccountKind::Property => "property",
            AccountKind::CreditCard => "credit_card",
            AccountKind::Loan => "loan",
        }
    }

    pub fn parse(s: &str) -> Option<AccountKind> {
        AccountKind::ALL.into_iter().find(|k| k.as_str() == s)
    }

    /// Investment, registered and property accounts: money in and out is
    /// recorded at check-in, so growth can be told apart from contributions.
    /// For property, a value change is growth unless entered as money put in
    /// (a renovation).
    pub fn tracks_movements(self) -> bool {
        match self {
            AccountKind::Tfsa | AccountKind::Rrsp | AccountKind::Fhsa | AccountKind::NonRegistered | AccountKind::Property => true,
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
            | AccountKind::Cash
            | AccountKind::Property => false,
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
    pub colour: AccountColour,
}

macro_rules! account_colours {
    ($($v:ident = $s:literal),* $(,)?) => {
        /// The colour that marks an account: a family and a shade from 1
        /// (light) to 4 (dark). The values are design tokens
        /// (`account-<name>` in docs/design/tokens.json).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
        pub enum AccountColour { $(#[serde(rename = $s)] #[schema(rename = $s)] $v),* }

        impl AccountColour {
            /// The picker's order: one row per family, light to dark.
            pub const ALL: &'static [AccountColour] = &[$(AccountColour::$v),*];

            /// Stable name, used in the API and the database.
            pub fn as_str(self) -> &'static str {
                match self { $(AccountColour::$v => $s),* }
            }
        }
    };
}

account_colours! {
    Red1 = "red-1",
    Red2 = "red-2",
    Red3 = "red-3",
    Red4 = "red-4",
    Orange1 = "orange-1",
    Orange2 = "orange-2",
    Orange3 = "orange-3",
    Orange4 = "orange-4",
    Yellow1 = "yellow-1",
    Yellow2 = "yellow-2",
    Yellow3 = "yellow-3",
    Yellow4 = "yellow-4",
    Green1 = "green-1",
    Green2 = "green-2",
    Green3 = "green-3",
    Green4 = "green-4",
    Teal1 = "teal-1",
    Teal2 = "teal-2",
    Teal3 = "teal-3",
    Teal4 = "teal-4",
    Blue1 = "blue-1",
    Blue2 = "blue-2",
    Blue3 = "blue-3",
    Blue4 = "blue-4",
    Indigo1 = "indigo-1",
    Indigo2 = "indigo-2",
    Indigo3 = "indigo-3",
    Indigo4 = "indigo-4",
    Purple1 = "purple-1",
    Purple2 = "purple-2",
    Purple3 = "purple-3",
    Purple4 = "purple-4",
    Pink1 = "pink-1",
    Pink2 = "pink-2",
    Pink3 = "pink-3",
    Pink4 = "pink-4",
    Brown1 = "brown-1",
    Brown2 = "brown-2",
    Brown3 = "brown-3",
    Brown4 = "brown-4",
}

/// New accounts take the third shade of each family in this order, then
/// the second, fourth and first, so neighbours differ in hue.
const NEXT_FAMILIES: [&str; 10] = ["blue", "green", "orange", "purple", "teal", "red", "yellow", "pink", "indigo", "brown"];

impl AccountColour {
    pub fn parse(s: &str) -> Option<AccountColour> {
        AccountColour::ALL.iter().copied().find(|c| c.as_str() == s)
    }

    /// The colour for a new account: the first one no account uses yet, or
    /// the next in turn once all are taken.
    pub fn next(accounts: &[Account]) -> AccountColour {
        let order: Vec<AccountColour> = [3, 2, 4, 1]
            .iter()
            .flat_map(|n| NEXT_FAMILIES.iter().map(move |f| format!("{f}-{n}")))
            .filter_map(|s| AccountColour::parse(&s))
            .collect();
        order.iter().copied().find(|c| accounts.iter().all(|a| a.colour != *c)).unwrap_or(order[accounts.len() % order.len()])
    }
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
    /// The other account, when it is tracked in Snowbank. For a transfer, the
    /// registered account at the other end. For a contribution or withdrawal,
    /// the cash account the money came from or went to: a note only.
    #[serde(default)]
    pub counterpart_account_id: Option<i64>,
    /// A contribution made by an employer (a group RRSP, say).
    #[serde(default)]
    pub employer: bool,
    /// The day the money moved; null means the check-in's date. Room counts
    /// the movement in this date's year.
    #[serde(default)]
    pub date: Option<NaiveDate>,
}

impl Movement {
    /// The day the money moved, in a check-in on `check_in`.
    pub fn on(&self, check_in: NaiveDate) -> NaiveDate {
        self.date.unwrap_or(check_in)
    }
}

/// A check-in as recorded: a date, the balances updated, and money moved.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CheckIn {
    pub id: i64,
    pub date: NaiveDate,
    /// The history import this check-in came from, if any.
    pub import_batch_id: Option<i64>,
    pub balances: Vec<AccountBalance>,
    pub movements: Vec<Movement>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AccountBalance {
    pub account_id: i64,
    /// The whole account's balance. Liabilities are the amount owed.
    pub cents: Cents,
    /// False when the balance came without money in/out data (imported
    /// history): the change up to it isn't split into put in and growth.
    #[serde(default = "yes")]
    pub movements_recorded: bool,
}

fn yes() -> bool {
    true
}

/// The user's profile.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Profile {
    pub birth_year: Option<i32>,
    /// Two-letter province or territory code, e.g. QC.
    pub province: String,
    /// The year the first FHSA was opened; FHSA room starts that year.
    pub first_fhsa_year: Option<i32>,
    /// Earned income by calendar year: 18% of it, up to the year's limit,
    /// is new RRSP room the next January.
    #[serde(default)]
    pub earned_income: Vec<EarnedIncome>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
pub struct EarnedIncome {
    pub year: i32,
    pub cents: Cents,
}

/// A history import, which can be undone as a whole.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ImportBatch {
    pub id: i64,
    /// RFC 3339, local time.
    pub imported_at: String,
    /// The file name, as given.
    pub name: String,
    /// "wide", "long", "expenses", "pay", "room" or "bank" (see docs/IMPORT.md).
    pub layout: String,
    /// Number of check-ins it created.
    pub check_ins: i64,
    /// Number of expenses it created.
    pub expenses: i64,
    /// Number of pay records it created.
    pub pay: i64,
    /// Number of past years of room it created.
    pub room_years: i64,
}

/// A check-in not yet saved: what an import produces.
#[derive(Debug, Clone)]
pub struct NewCheckIn {
    pub date: NaiveDate,
    pub balances: Vec<AccountBalance>,
    pub movements: Vec<Movement>,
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
    /// Money withdrawn from one registered account and contributed to another
    /// of the same kind in the same year: either a direct transfer, or it used room.
    WithdrawRedeposit,
    /// Contributions go past the available room.
    OverContribution,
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


/// Balances in recording order, from check-ins sorted by date then id.
pub fn balances_of(check_ins: &[CheckIn]) -> Vec<Balance> {
    check_ins
        .iter()
        .flat_map(|c| {
            c.balances.iter().map(|b| Balance { account_id: b.account_id, date: c.date, cents: b.cents })
        })
        .collect()
}

/// How one account's value changed over a period, at the user's share.
/// Liabilities count negatively, as they do in net worth.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AccountChange {
    pub account_id: i64,
    /// Value at the start; null for an account first recorded during the period.
    pub start: Option<Cents>,
    /// Value at the end; null for an account with no balance yet.
    pub end: Option<Cents>,
    pub change: Cents,
    /// Money put in (negative: taken out). For cash and debt accounts the
    /// whole change counts as put in. Null when part of the period has no
    /// money in/out data (imported history), so the change can't be split.
    pub put_in: Option<Cents>,
    /// Market growth: change minus money put in. Null when put_in is.
    pub growth: Option<Cents>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ChangeReport {
    pub from: NaiveDate,
    pub to: NaiveDate,
    /// Net worth change: put_in + growth + unsplit. An account first recorded
    /// during the period counts its opening balance as put in.
    pub change: Cents,
    pub put_in: Cents,
    pub growth: Cents,
    /// Change in accounts whose period has no money in/out data.
    pub unsplit: Cents,
    /// Of the money put in, employer contributions.
    pub employer: Cents,
    pub accounts: Vec<AccountChange>,
}

/// Net worth change from `from` to `to`, split into money put in and market growth.
pub fn change_report(accounts: &[Account], check_ins: &[CheckIn], from: NaiveDate, to: NaiveDate) -> ChangeReport {
    let balances = balances_of(check_ins);
    let value = |a: &Account, cents: Cents| {
        let v = cents.percent(a.share_pct);
        if a.kind.is_liability() { Cents(-v.0) } else { v }
    };
    let latest = |id: i64, on: NaiveDate| {
        balances.iter().filter(|b| b.account_id == id && b.date <= on).fold(None::<&Balance>, |best, b| match best {
            Some(x) if x.date > b.date => Some(x),
            _ => Some(b),
        })
    };

    // Money moved in an account's check-ins after `after` and up to `to`, at its share.
    let moved = |a: &Account, after: Option<NaiveDate>, through: NaiveDate| -> Cents {
        check_ins
            .iter()
            .filter(|c| after.is_none_or(|d| c.date > d) && c.date <= through)
            .flat_map(|c| &c.movements)
            .filter(|m| m.account_id == a.id)
            .map(|m| m.kind.signed(m.cents).percent(a.share_pct))
            .sum()
    };

    // Whether every balance of the account in (after, through] came with money in/out data.
    let split_known = |a: &Account, after: NaiveDate, through: NaiveDate| -> bool {
        check_ins
            .iter()
            .filter(|c| c.date > after && c.date <= through)
            .flat_map(|c| &c.balances)
            .all(|b| b.account_id != a.id || b.movements_recorded)
    };
    let split = |a: &Account, change: Cents, put_in: Cents, known: bool| -> (Option<Cents>, Option<Cents>) {
        if !a.kind.tracks_movements() {
            (Some(change), Some(Cents(0)))
        } else if known {
            (Some(put_in), Some(change - put_in))
        } else {
            (None, None)
        }
    };

    let started = accounts.iter().any(|a| latest(a.id, from).is_some());
    let mut lines = vec![];
    for a in accounts {
        let Some(end) = latest(a.id, to) else {
            lines.push(AccountChange { account_id: a.id, start: None, end: None, change: Cents(0), put_in: Some(Cents(0)), growth: Some(Cents(0)) });
            continue;
        };
        let end_value = value(a, end.cents);
        let line = match latest(a.id, from) {
            Some(start) => {
                let change = end_value - value(a, start.cents);
                let (put_in, growth) = split(a, change, moved(a, Some(start.date), to), split_known(a, start.date, to));
                AccountChange { account_id: a.id, start: Some(value(a, start.cents)), end: Some(end_value), change, put_in, growth }
            }
            None => {
                // First recorded during the period: its whole opening balance is
                // money put in, as if the account held nothing before. On the very
                // first check-in the opening balances are the starting point instead.
                let first = balances.iter().find(|b| b.account_id == a.id).expect("has a balance");
                let opening = if started { Cents(0) } else { value(a, first.cents) };
                let put_in = value(a, first.cents) - opening + moved(a, Some(first.date), to);
                let (put_in, growth) = split(a, end_value - opening, put_in, split_known(a, first.date, to));
                AccountChange { account_id: a.id, start: None, end: Some(end_value), change: end_value - opening, put_in, growth }
            }
        };
        lines.push(line);
    }
    let change: Cents = lines.iter().map(|l| l.change).sum();
    let put_in: Cents = lines.iter().filter_map(|l| l.put_in).sum();
    let growth: Cents = lines.iter().filter_map(|l| l.growth).sum();
    let unsplit: Cents = lines.iter().filter(|l| l.put_in.is_none()).map(|l| l.change).sum();
    let employer: Cents = check_ins
        .iter()
        .filter(|c| c.date > from && c.date <= to)
        .flat_map(|c| &c.movements)
        .filter(|m| m.employer && m.kind == MovementKind::Contribution)
        .filter_map(|m| accounts.iter().find(|a| a.id == m.account_id).map(|a| m.cents.percent(a.share_pct)))
        .sum();
    ChangeReport { from, to, change, put_in, growth, unsplit, employer, accounts: lines }
}

/// One account's value at a point, at the user's share; liabilities negative.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AccountValue {
    pub account_id: i64,
    pub value: Cents,
    /// Saved in the account over the period, at the user's share: the whole
    /// change for cash, card and loan accounts, money moved in less money
    /// moved out for the others. None when it can't be split.
    pub put_in: Option<Cents>,
}

/// Net worth at the end of a period and where the period's change came from.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct HistoryPoint {
    /// The period's start (exclusive) and end (inclusive).
    pub from: NaiveDate,
    pub to: NaiveDate,
    /// False before the first recorded balance.
    pub recorded: bool,
    pub net_worth: Cents,
    pub change: Cents,
    pub put_in: Cents,
    pub growth: Cents,
    pub unsplit: Cents,
    /// Of the money put in, employer contributions.
    pub employer: Cents,
    /// Accounts with a balance at `to`.
    pub accounts: Vec<AccountValue>,
}

/// How long money can take from one investment account to another.
const MOVE_DAYS: i64 = 7;

/// The check-ins with each move between two of the user's investment accounts
/// counted on one day. A withdrawal followed within `MOVE_DAYS` by a
/// contribution of the same amount to another investment account, in the same
/// check-in, takes the contribution's day: otherwise money that leaves at
/// the end of December and arrives in January is taken out of one year and put into the
/// next. In the same check-in, no balance was recorded while it was on its way.
/// For what was invested and earned only: contribution room keeps the real days.
fn moves_on_one_day(accounts: &[Account], check_ins: &[CheckIn]) -> Vec<CheckIn> {
    let investment = |id: i64| accounts.iter().any(|a| a.id == id && a.kind.tracks_movements() && a.kind != AccountKind::Property);
    let mut out = check_ins.to_vec();
    for c in &mut out {
        let mut arrivals: Vec<(i64, Cents, NaiveDate)> = c
            .movements
            .iter()
            .filter(|m| m.kind == MovementKind::Contribution && !m.employer && investment(m.account_id))
            .map(|m| (m.account_id, m.cents, m.on(c.date)))
            .collect();
        arrivals.sort_by_key(|a| a.2);
        for m in c.movements.iter_mut().filter(|m| m.kind == MovementKind::Withdrawal && investment(m.account_id)) {
            let left = m.on(c.date);
            let same = |a: &(i64, Cents, NaiveDate)| a.0 != m.account_id && a.1 == m.cents && (0..=MOVE_DAYS).contains(&(a.2 - left).num_days());
            // Each contribution is the other half of one withdrawal at most.
            if let Some(i) = arrivals.iter().position(same) {
                m.date = Some(arrivals.remove(i).2);
            }
        }
    }
    out
}

/// History over consecutive periods: `ends[0]` is the start of the first
/// period, and each later date ends one.
///
/// Each end reads the check-in closest to it, looking only between the ends
/// on either side (so a check-in on 3 June is May's, and 31 March and 5 May
/// cover March and April). With no check-in in that range, the end reads the
/// last balances on or before it. The last end, usually today, reads as is.
///
/// Money moved counts in the period of the day it moved, not of its
/// check-in: a contribution on 28 February is February's even when the
/// check-in read for February was on the 26th and the contribution was
/// recorded with March's. Market growth takes the difference. A move between
/// two investment accounts counts on the day it arrived, at both ends.
pub fn history(accounts: &[Account], check_ins: &[CheckIn], ends: &[NaiveDate]) -> Vec<HistoryPoint> {
    let check_ins = &moves_on_one_day(accounts, check_ins)[..];
    let balances = balances_of(check_ins);
    let mut dates: Vec<NaiveDate> = check_ins.iter().map(|c| c.date).collect();
    dates.sort();
    let reads: Vec<NaiveDate> = (0..ends.len())
        .map(|i| {
            let end = ends[i];
            let Some(&next) = ends.get(i + 1) else { return end };
            let prev = if i > 0 { ends[i - 1] } else { end - (next - end) };
            dates
                .iter()
                .filter(|d| **d > prev && **d < next)
                // Closest first; on a tie, the earlier one.
                .min_by_key(|d| ((**d - end).num_days().abs(), **d))
                .copied()
                .unwrap_or(end)
        })
        .collect();
    let read = |d: NaiveDate| reads[ends.iter().position(|e| *e == d).expect("an end")];
    ends.windows(2)
        .map(|w| {
            let (from, to) = (w[0], w[1]);
            let mut c = change_report(accounts, check_ins, read(from), read(to));
            let nw = net_worth(accounts, &balances, read(to));
            // Money moved, at the account's share, that `keep` accepts.
            let moved = |keep: &dyn Fn(&CheckIn, &Movement) -> bool| {
                check_ins.iter().flat_map(|ci| ci.movements.iter().filter(move |m| keep(ci, m))).filter_map(|m| {
                    let a = accounts.iter().find(|a| a.id == m.account_id)?;
                    Some((a.id, m.kind.signed(m.cents).percent(a.share_pct), m.employer && m.kind == MovementKind::Contribution, m.cents.percent(a.share_pct)))
                }).collect::<Vec<_>>()
            };
            let by_day = moved(&|ci, m| m.on(ci.date) > from && m.on(ci.date) <= to);
            let by_check_in = moved(&|ci, _| ci.date > read(from) && ci.date <= read(to));
            let sum = |v: &[(i64, Cents, bool, Cents)], id: i64| v.iter().filter(|x| x.0 == id).map(|x| x.1).sum::<Cents>();
            let mut shift = Cents(0);
            for l in &mut c.accounts {
                let tracks = accounts.iter().any(|a| a.id == l.account_id && a.kind.tracks_movements());
                if let (true, Some(put_in), Some(growth)) = (tracks, l.put_in, l.growth) {
                    let d = sum(&by_day, l.account_id) - sum(&by_check_in, l.account_id);
                    (l.put_in, l.growth, shift) = (Some(put_in + d), Some(growth - d), shift + d);
                }
            }
            HistoryPoint {
                from,
                to,
                recorded: balances.iter().any(|b| b.date <= read(to)),
                net_worth: nw.net_worth.cents,
                change: c.change,
                put_in: c.put_in + shift,
                growth: c.growth - shift,
                unsplit: c.unsplit,
                employer: by_day.iter().filter(|x| x.2).map(|x| x.3).sum(),
                accounts: c
                    .accounts
                    .iter()
                    .filter_map(|l| l.end.map(|value| AccountValue { account_id: l.account_id, value, put_in: l.put_in }))
                    .collect(),
            }
        })
        .collect()
}

/// Flags a withdrawal from one registered account and a contribution to
/// another of the same kind in the same calendar year, where one of the two
/// is in the new check-in.
pub fn redeposit_flags(accounts: &[Account], recorded: &[CheckIn], date: NaiveDate, new: &[Movement]) -> Vec<Flag> {
    use chrono::Datelike;
    let account = |id: i64| accounts.iter().find(|a| a.id == id);
    let registered = |id: i64| account(id).is_some_and(|a| matches!(a.kind, AccountKind::Tfsa | AccountKind::Rrsp | AccountKind::Fhsa));
    // (date, movement, is new)
    let mut all: Vec<(NaiveDate, &Movement, bool)> = recorded
        .iter()
        .flat_map(|c| c.movements.iter().map(move |m| (m.on(c.date), m, false)))
        .filter(|(d, _, _)| d.year() == date.year())
        .collect();
    all.extend(new.iter().map(|m| (m.on(date), m, true)));

    let mut flags = vec![];
    for &(wd, w, w_new) in all.iter().filter(|(_, m, _)| m.kind == MovementKind::Withdrawal && registered(m.account_id)) {
        for &(cd, c, c_new) in all.iter().filter(|(_, m, _)| m.kind == MovementKind::Contribution) {
            let (Some(from), Some(to)) = (account(w.account_id), account(c.account_id)) else { continue };
            if from.id == to.id || from.kind != to.kind || !(w_new || c_new) {
                continue;
            }
            let back = if from.kind == AccountKind::Tfsa {
                format!(" The withdrawal comes back as room on 1 January {}.", date.year() + 1)
            } else {
                String::new()
            };
            flags.push(Flag {
                code: FlagCode::WithdrawRedeposit,
                account_id: Some(if c_new { to.id } else { from.id }),
                message: format!(
                    "{} had {} withdrawn on {wd}, and {} received a contribution of {} on {cd}. If the money moved directly between them, record it as one entry from {} to {}: a direct transfer uses no room. As entered, the contribution uses room.{back}",
                    from.name, w.cents, to.name, c.cents, from.name, to.name
                ),
            });
        }
    }
    flags
}
