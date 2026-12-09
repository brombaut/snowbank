//! Contribution room for the TFSA, RRSP and FHSA pools. Room belongs to the
//! person: each pool is shared by every account of its kind.

use crate::{Account, AccountKind, Cents, CheckIn, MovementKind};
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use utoipa::ToSchema;

/// Yearly limits shipped with the app (data/limits.json), in whole dollars.
#[derive(Debug, Clone, Deserialize)]
pub struct Limits {
    pub source: String,
    pub source_url: String,
    tfsa: BTreeMap<i32, i64>,
    rrsp: BTreeMap<i32, i64>,
    rrsp_overcontribution_allowance: i64,
    fhsa: FhsaLimits,
}

#[derive(Debug, Clone, Deserialize)]
struct FhsaLimits {
    annual: i64,
    carry_forward_max: i64,
    lifetime: i64,
}

pub fn limits() -> Limits {
    serde_json::from_str(include_str!("../data/limits.json")).expect("valid limits file")
}

/// A limit for a year, and whether CRA has published it.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct Limit {
    pub year: i32,
    pub cents: Cents,
    /// False for a year CRA hasn't published: estimated from the latest one.
    pub official: bool,
}

impl Limits {
    pub fn tfsa(&self, year: i32) -> Limit {
        Self::lookup(&self.tfsa, year)
    }

    pub fn rrsp(&self, year: i32) -> Limit {
        Self::lookup(&self.rrsp, year)
    }

    fn lookup(table: &BTreeMap<i32, i64>, year: i32) -> Limit {
        match table.get(&year) {
            Some(&d) => Limit { year, cents: Cents(d * 100), official: true },
            // ponytail: an unpublished year repeats the latest published limit; index it if that proves too low.
            None => {
                let (_, &d) = table.range(..year).next_back().or(table.iter().next()).expect("limits listed");
                Limit { year, cents: Cents(d * 100), official: false }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Pool {
    Tfsa,
    Rrsp,
    Fhsa,
}

impl Pool {
    pub fn as_str(self) -> &'static str {
        match self {
            Pool::Tfsa => "tfsa",
            Pool::Rrsp => "rrsp",
            Pool::Fhsa => "fhsa",
        }
    }

    pub fn parse(s: &str) -> Option<Pool> {
        [Pool::Tfsa, Pool::Rrsp, Pool::Fhsa].into_iter().find(|p| p.as_str() == s)
    }

    fn of(kind: AccountKind) -> Option<Pool> {
        match kind {
            AccountKind::Tfsa => Some(Pool::Tfsa),
            AccountKind::Rrsp => Some(Pool::Rrsp),
            AccountKind::Fhsa => Some(Pool::Fhsa),
            AccountKind::NonRegistered | AccountKind::Cash | AccountKind::Property | AccountKind::CreditCard | AccountKind::Loan => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RoomSource {
    /// CRA My Account.
    MyAccount,
    /// Notice of Assessment.
    Noa,
    /// Entered by the user from elsewhere.
    Manual,
}

/// A starting point for a pool, copied from CRA.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RoomStart {
    #[serde(default)]
    pub id: i64,
    pub pool: Pool,
    /// TFSA: room on 1 January of this year. RRSP: deduction limit for this
    /// year (from the previous year's NOA). FHSA: participation room for this year.
    pub year: i32,
    pub room: Cents,
    /// RRSP only: unused contributions on the same NOA.
    #[serde(default)]
    pub unused: Cents,
    /// FHSA only: lifetime contributions made before `year`.
    #[serde(default)]
    pub lifetime_before: Cents,
    /// Contributions made since the starting point that aren't recorded in Snowbank.
    #[serde(default)]
    pub unrecorded_contributions: Cents,
    /// TFSA only: withdrawals made since the starting point that aren't recorded in Snowbank.
    #[serde(default)]
    pub unrecorded_withdrawals: Cents,
    pub source: RoomSource,
    /// When it was entered (YYYY-MM-DD).
    #[serde(default)]
    pub entered_on: Option<NaiveDate>,
}

/// One line of a statement: a label key and an amount.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Line {
    /// What the line is, for the UI to name: e.g. "room_jan1", "contributions".
    pub item: String,
    pub cents: Cents,
    /// True for a figure that isn't confirmed by CRA (projected or estimated).
    pub projected: bool,
    /// The year the line is about, when it isn't the statement's year.
    pub year: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RoomState {
    /// Available room is zero or more.
    Ok,
    /// RRSP over its room but within the $2,000 allowance.
    Cushion,
    /// Over the room (beyond the allowance, for the RRSP).
    Over,
}

/// A pool's room, written as a statement that adds up.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Statement {
    pub pool: Pool,
    pub year: i32,
    /// The starting point it is computed from.
    pub start: RoomStart,
    /// Room for the year, from the start onwards, before this year's contributions.
    pub lines: Vec<Line>,
    pub room: Cents,
    /// Contributions counted against `room`.
    pub contributions: Cents,
    /// room - contributions.
    pub available: Cents,
    pub state: RoomState,
    /// Accounts that draw on the pool.
    pub accounts: Vec<i64>,
    /// Contributions counted against `room`, by account (unrecorded ones aren't listed).
    pub by_account: Vec<AccountContributions>,
    /// Direct transfers in during the period: they use no room.
    pub transfers_in: Cents,
    pub transfers_in_count: usize,
    /// Figures beyond today, in pencil: e.g. room on 1 January next year.
    pub next: Vec<Line>,
    /// Year by year from the start (TFSA and FHSA).
    pub years: Vec<YearRow>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AccountContributions {
    pub account_id: i64,
    pub contributions: Cents,
    /// Of which, made by an employer.
    pub employer: Cents,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct YearRow {
    pub year: i32,
    /// TFSA: room on 1 January. FHSA: participation room for the year.
    pub room: Cents,
    /// TFSA: room carried in from the year before (room - limit - restored).
    pub carried_in: Cents,
    /// TFSA: the previous year's withdrawals, back as room on 1 January.
    pub restored: Cents,
    pub limit: Limit,
    pub contributions: Cents,
    pub withdrawals: Cents,
    /// Room left at the end of the year (or today, for the current year).
    pub left: Cents,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RoomReport {
    pub as_of: NaiveDate,
    pub tfsa: Option<Statement>,
    pub rrsp: Option<Statement>,
    pub fhsa: Option<Statement>,
    /// Where the yearly limits come from.
    pub limits_source: String,
}

/// Contributions and withdrawals into a pool, by date, at full value (registered
/// accounts belong to one person). Direct transfers use no room, except a
/// transfer into an FHSA from an RRSP, which uses FHSA room.
struct Flows {
    /// (date, contribution) pairs.
    contributions: Vec<(NaiveDate, Cents)>,
    withdrawals: Vec<(NaiveDate, Cents)>,
    /// (date, account, amount, by employer) for each contribution.
    by_account: Vec<(NaiveDate, i64, Cents, bool)>,
    /// (date, amount) for direct transfers in that use no room.
    transfers_in: Vec<(NaiveDate, Cents)>,
}

fn flows(pool: Pool, accounts: &[Account], check_ins: &[CheckIn]) -> Flows {
    let kind_of = |id: i64| accounts.iter().find(|a| a.id == id).map(|a| a.kind);
    let mut f = Flows { contributions: vec![], withdrawals: vec![], by_account: vec![], transfers_in: vec![] };
    for c in check_ins {
        for m in &c.movements {
            if kind_of(m.account_id).and_then(Pool::of) != Some(pool) {
                continue;
            }
            let d = m.on(c.date);
            match m.kind {
                MovementKind::Contribution => {
                    f.contributions.push((d, m.cents));
                    f.by_account.push((d, m.account_id, m.cents, m.employer));
                }
                MovementKind::Withdrawal => f.withdrawals.push((d, m.cents)),
                MovementKind::TransferIn
                    if pool == Pool::Fhsa && m.counterpart_account_id.and_then(kind_of) == Some(AccountKind::Rrsp) =>
                {
                    f.contributions.push((d, m.cents));
                    f.by_account.push((d, m.account_id, m.cents, false));
                }
                MovementKind::TransferIn => f.transfers_in.push((d, m.cents)),
                MovementKind::TransferOut => {}
            }
        }
    }
    f
}

fn sum_in_year(v: &[(NaiveDate, Cents)], year: i32, through: NaiveDate) -> Cents {
    v.iter().filter(|(d, _)| d.year() == year && *d <= through).map(|(_, c)| *c).sum()
}

fn line(item: &str, cents: Cents) -> Line {
    Line { item: item.into(), cents, projected: false, year: None }
}

fn state(available: Cents, allowance: Cents) -> RoomState {
    if available.0 >= 0 {
        RoomState::Ok
    } else if available.0 >= -allowance.0 {
        RoomState::Cushion
    } else {
        RoomState::Over
    }
}

/// Contributions by account within `from..=to`.
fn by_account(f: &Flows, pool: Pool, accounts: &[Account], from: NaiveDate, to: NaiveDate) -> Vec<AccountContributions> {
    pool_accounts(pool, accounts)
        .into_iter()
        .map(|id| {
            let mine = f.by_account.iter().filter(|(d, a, _, _)| *a == id && *d >= from && *d <= to);
            AccountContributions {
                account_id: id,
                contributions: mine.clone().map(|x| x.2).sum(),
                employer: mine.filter(|x| x.3).map(|x| x.2).sum(),
            }
        })
        .filter(|a| a.contributions.0 != 0)
        .collect()
}

fn transfers(f: &Flows, from: NaiveDate, to: NaiveDate) -> (Cents, usize) {
    let t: Vec<Cents> = f.transfers_in.iter().filter(|(d, _)| *d >= from && *d <= to).map(|x| x.1).collect();
    (t.iter().copied().sum(), t.len())
}

fn year_start(year: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, 1, 1).expect("valid")
}

fn pool_accounts(pool: Pool, accounts: &[Account]) -> Vec<i64> {
    accounts.iter().filter(|a| Pool::of(a.kind) == Some(pool)).map(|a| a.id).collect()
}

/// The last day of the first 60 days of `year`: contributions up to here can
/// count for the year before.
pub fn sixty_day_end(year: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, 1, 1).expect("valid") + chrono::Days::new(59)
}

/// TFSA: room on 1 January grows by each year's limit and the previous year's
/// withdrawals; contributions use it. Withdrawals come back on 1 January.
fn tfsa(start: &RoomStart, accounts: &[Account], check_ins: &[CheckIn], as_of: NaiveDate, l: &Limits) -> Statement {
    let f = flows(Pool::Tfsa, accounts, check_ins);
    let mut years = vec![];
    let mut room = start.room;
    let current = as_of.year().max(start.year);
    for year in start.year..=current {
        let first = year == start.year;
        let extra_c = if first { start.unrecorded_contributions } else { Cents(0) };
        let extra_w = if first { start.unrecorded_withdrawals } else { Cents(0) };
        let contributions = sum_in_year(&f.contributions, year, as_of) + extra_c;
        let withdrawals = sum_in_year(&f.withdrawals, year, as_of) + extra_w;
        let restored = if first { Cents(0) } else { years.last().map_or(Cents(0), |p: &YearRow| p.withdrawals) };
        if !first {
            let prev: &YearRow = years.last().expect("previous year");
            room = prev.left + prev.withdrawals + l.tfsa(year).cents;
        }
        let carried_in = room - l.tfsa(year).cents - restored;
        years.push(YearRow { year, room, carried_in, restored, limit: l.tfsa(year), contributions, withdrawals, left: room - contributions });
    }
    let now = years.last().expect("a year").clone();
    let next_limit = l.tfsa(current + 1);
    let next_room = now.left + now.withdrawals + next_limit.cents;
    let mut lines = vec![Line { item: "room_jan1".into(), cents: now.room, projected: current != start.year, year: None }];
    if now.year != start.year {
        lines.push(Line { item: "from_start".into(), cents: start.room, projected: false, year: Some(start.year) });
    }
    let (transfers_in, transfers_in_count) = transfers(&f, year_start(current), as_of);
    Statement {
        pool: Pool::Tfsa,
        year: current,
        start: start.clone(),
        lines,
        room: now.room,
        contributions: now.contributions,
        available: now.left,
        state: state(now.left, Cents(0)),
        accounts: pool_accounts(Pool::Tfsa, accounts),
        by_account: by_account(&f, Pool::Tfsa, accounts, year_start(current), as_of),
        transfers_in,
        transfers_in_count,
        next: vec![
            Line { item: "withdrawals_back".into(), cents: now.withdrawals, projected: true, year: Some(current + 1) },
            Line { item: "limit".into(), cents: next_limit.cents, projected: !next_limit.official, year: Some(current + 1) },
            Line { item: "room_jan1".into(), cents: next_room, projected: true, year: Some(current + 1) },
        ],
        years,
    }
}

/// RRSP: room = NOA deduction limit - unused contributions. Contributions
/// after the first 60 days of that year use it; earlier ones are already in
/// the NOA. Until the next NOA arrives, later contributions keep counting.
fn rrsp(start: &RoomStart, accounts: &[Account], check_ins: &[CheckIn], as_of: NaiveDate, l: &Limits) -> Statement {
    let f = flows(Pool::Rrsp, accounts, check_ins);
    let after = sixty_day_end(start.year);
    let recorded: Cents = f.contributions.iter().filter(|(d, _)| *d > after && *d <= as_of).map(|(_, c)| *c).sum();
    let contributions = recorded + start.unrecorded_contributions;
    let room = start.room - start.unused;
    let available = room - contributions;
    let allowance = Cents(l.rrsp_overcontribution_allowance * 100);
    Statement {
        pool: Pool::Rrsp,
        year: start.year,
        start: start.clone(),
        lines: vec![line("deduction_limit", start.room), line("unused", Cents(-start.unused.0))],
        room,
        contributions,
        available,
        state: state(available, allowance),
        accounts: pool_accounts(Pool::Rrsp, accounts),
        by_account: by_account(&f, Pool::Rrsp, accounts, after + chrono::Days::new(1), as_of),
        transfers_in: transfers(&f, after + chrono::Days::new(1), as_of).0,
        transfers_in_count: transfers(&f, after + chrono::Days::new(1), as_of).1,
        next: vec![
            line("allowance", allowance),
            Line { item: "counts_until".into(), cents: Cents(0), projected: false, year: Some(start.year + 1) },
        ],
        years: vec![],
    }
}

/// FHSA: 8,000 a year from the year the first FHSA was opened, unused room
/// carried forward up to 8,000, 40,000 over a lifetime.
fn fhsa(start: &RoomStart, accounts: &[Account], check_ins: &[CheckIn], as_of: NaiveDate, l: &Limits) -> Statement {
    let f = flows(Pool::Fhsa, accounts, check_ins);
    let (annual, carry_max, lifetime) = (Cents(l.fhsa.annual * 100), Cents(l.fhsa.carry_forward_max * 100), Cents(l.fhsa.lifetime * 100));
    let mut years: Vec<YearRow> = vec![];
    let mut lifetime_used = start.lifetime_before;
    let current = as_of.year().max(start.year);
    for year in start.year..=current {
        let room = match years.last() {
            None => start.room,
            Some(prev) => {
                let carry = Cents(prev.left.0.clamp(0, carry_max.0));
                Cents((annual + carry).0.min((lifetime - lifetime_used).0.max(0)))
            }
        };
        let extra = if year == start.year { start.unrecorded_contributions } else { Cents(0) };
        let contributions = sum_in_year(&f.contributions, year, as_of) + extra;
        lifetime_used = lifetime_used + contributions;
        years.push(YearRow {
            year,
            room,
            carried_in: Cents((room - annual).0.max(0)),
            restored: Cents(0),
            limit: Limit { year, cents: annual, official: true },
            contributions,
            withdrawals: sum_in_year(&f.withdrawals, year, as_of),
            left: room - contributions,
        });
    }
    let now = years.last().expect("a year").clone();
    let carried = if years.len() > 1 { now.room - Cents(now.room.0.min(annual.0)) } else { Cents(0) };
    let mut lines = vec![];
    if years.len() > 1 {
        lines.push(line("annual", Cents(now.room.0.min(annual.0))));
        lines.push(Line { item: "carried".into(), cents: carried, projected: false, year: Some(current - 1) });
    } else {
        lines.push(line("participation_room", now.room));
    }
    let next_carry = Cents(now.left.0.clamp(0, carry_max.0));
    let next_room = Cents((annual + next_carry).0.min((lifetime - lifetime_used).0.max(0)));
    Statement {
        pool: Pool::Fhsa,
        year: current,
        start: start.clone(),
        lines,
        room: now.room,
        contributions: now.contributions,
        available: now.left,
        state: state(now.left, Cents(0)),
        accounts: pool_accounts(Pool::Fhsa, accounts),
        by_account: by_account(&f, Pool::Fhsa, accounts, year_start(current), as_of),
        transfers_in: transfers(&f, year_start(current), as_of).0,
        transfers_in_count: transfers(&f, year_start(current), as_of).1,
        next: vec![
            line("lifetime_used", lifetime_used),
            line("lifetime_left", Cents((lifetime - lifetime_used).0.max(0))),
            Line { item: "room_next".into(), cents: next_room, projected: true, year: Some(current + 1) },
        ],
        years,
    }
}

/// Room for each pool with a starting point (the latest per pool). An FHSA
/// with no starting point starts from `first_fhsa_year`, if given.
pub fn room(accounts: &[Account], check_ins: &[CheckIn], starts: &[RoomStart], first_fhsa_year: Option<i32>, as_of: NaiveDate) -> RoomReport {
    let l = limits();
    let latest = |pool: Pool| starts.iter().filter(|s| s.pool == pool).max_by_key(|s| (s.year, s.id));
    let fhsa_start = latest(Pool::Fhsa).cloned().or_else(|| {
        first_fhsa_year.map(|year| RoomStart {
            id: 0,
            pool: Pool::Fhsa,
            year,
            room: Cents(l.fhsa.annual * 100),
            unused: Cents(0),
            lifetime_before: Cents(0),
            unrecorded_contributions: Cents(0),
            unrecorded_withdrawals: Cents(0),
            source: RoomSource::Manual,
            entered_on: None,
        })
    });
    RoomReport {
        as_of,
        tfsa: latest(Pool::Tfsa).map(|s| tfsa(s, accounts, check_ins, as_of, &l)),
        rrsp: latest(Pool::Rrsp).map(|s| rrsp(s, accounts, check_ins, as_of, &l)),
        fhsa: fhsa_start.map(|s| fhsa(&s, accounts, check_ins, as_of, &l)),
        limits_source: l.source.clone(),
    }
}
