//! Savings pace: investment contributions measured from check-ins, and where that pace leads.

use crate::{AccountKind, Cents, HistoryPoint, NetWorth};
use chrono::{Datelike, NaiveDate};
use rust_decimal::{Decimal, MathematicalOps, prelude::ToPrimitive};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// One year's projection assumptions, shipped with the app (data/assumptions-<year>.json).
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct Guidelines {
    pub year: i32,
    /// "official" or "estimated".
    pub status: String,
    pub source: String,
    pub source_url: String,
    /// Nominal annual rates in percent, before fees.
    pub inflation: Decimal,
    pub borrowing: Decimal,
    pub short_term: Decimal,
    pub fixed_income: Decimal,
    pub canadian_equities: Decimal,
    pub us_equities: Decimal,
    pub international_equities: Decimal,
    pub emerging_equities: Decimal,
}

/// The latest guidelines shipped with the app.
pub fn guidelines() -> Guidelines {
    serde_json::from_str(include_str!("../data/assumptions-2026.json")).expect("valid assumptions file")
}

/// An asset mix: the share in equities, the rest in fixed income. Equities
/// are split evenly between Canadian, U.S. and international developed
/// markets. The mixes are Snowbank's; the rates come from the guidelines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AssetMix {
    /// 30% equities, 70% fixed income.
    Conservative,
    /// 60 / 40.
    Balanced,
    /// 80 / 20.
    Growth,
    /// 100% equities.
    AllEquity,
}

impl AssetMix {
    pub const ALL: [AssetMix; 4] = [AssetMix::Conservative, AssetMix::Balanced, AssetMix::Growth, AssetMix::AllEquity];

    /// Stable name, used in the API and the database.
    pub fn as_str(self) -> &'static str {
        match self {
            AssetMix::Conservative => "conservative",
            AssetMix::Balanced => "balanced",
            AssetMix::Growth => "growth",
            AssetMix::AllEquity => "all_equity",
        }
    }

    pub fn parse(s: &str) -> Option<AssetMix> {
        AssetMix::ALL.into_iter().find(|m| m.as_str() == s)
    }

    fn equity_pct(self) -> Decimal {
        Decimal::from(match self {
            AssetMix::Conservative => 30,
            AssetMix::Balanced => 60,
            AssetMix::Growth => 80,
            AssetMix::AllEquity => 100,
        })
    }

    /// Expected nominal return before fees, in percent, rounded to 0.01.
    pub fn return_pct(self, g: &Guidelines) -> Decimal {
        let equities = (g.canadian_equities + g.us_equities + g.international_equities) / Decimal::from(3);
        let e = self.equity_pct() / Decimal::ONE_HUNDRED;
        (equities * e + g.fixed_income * (Decimal::ONE - e)).round_dp(2)
    }
}

/// Default fees, in percent a year. Snowbank's default, not from the guidelines.
pub const DEFAULT_FEES_PCT: Decimal = Decimal::from_parts(50, 0, 0, false, 2);
/// Default projection length.
pub const DEFAULT_YEARS: u32 = 5;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Assumptions {
    pub mix: AssetMix,
    /// Nominal annual return before fees, percent.
    pub return_pct: Decimal,
    pub fees_pct: Decimal,
    pub inflation_pct: Decimal,
    /// Saved per month, today's dollars.
    pub monthly_savings: Cents,
    pub years: u32,
}

/// The assumptions the user edited, kept in the data folder. Null means the default.
#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
pub struct SavedAssumptions {
    pub mix: Option<AssetMix>,
    /// Percent a year, before fees.
    #[schema(value_type = Option<String>)]
    pub return_pct: Option<Decimal>,
    #[schema(value_type = Option<String>)]
    pub fees_pct: Option<Decimal>,
    #[schema(value_type = Option<String>)]
    pub inflation_pct: Option<Decimal>,
    pub monthly_savings: Option<Cents>,
    /// Years to project, 1 to 60.
    pub years: Option<u32>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MonthInvested {
    pub to: NaiveDate,
    /// Investment contributions that month: money moved in less money moved out
    /// of the accounts that track movements (as the Net worth page counts them).
    /// Cash and debt paid aren't counted. Null when part of the change isn't
    /// split (imported history without money in/out) or nothing was recorded yet.
    pub invested: Option<Cents>,
    /// Of which, employer contributions. Null when `invested` is.
    pub employer: Option<Cents>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ProjectionPoint {
    pub date: NaiveDate,
    /// Investments (the accounts that track movements, less property) in
    /// today's dollars, pre-tax.
    pub investments: Cents,
    /// Of which, put in: today's investments plus the monthly contributions
    /// since. The rest is growth.
    pub put_in: Cents,
    /// The same, for each investment account; recorded points only, empty
    /// for projected years.
    pub accounts: Vec<AccountPoint>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AccountPoint {
    pub account_id: i64,
    pub investments: Cents,
    pub put_in: Cents,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Pace {
    pub months: Vec<MonthInvested>,
    /// Average invested per month over the last 12 months with data.
    pub average: Option<Cents>,
    /// How many months the average uses (up to 12).
    pub average_months: usize,
    /// Of the average, employer contributions per month.
    pub average_employer: Option<Cents>,
    /// The assumptions used, and the defaults they start from.
    pub assumptions: Assumptions,
    pub defaults: Assumptions,
    pub guidelines: Guidelines,
    /// Investments now, then once a year.
    pub projection: Vec<ProjectionPoint>,
    /// Investments at each year end before today, oldest first, as recorded.
    pub past: Vec<ProjectionPoint>,
    /// Returns earned on the investments, from the recorded months.
    pub returns: Returns,
    /// Round amounts invested: when each was reached, and the next ones at this pace.
    pub milestones: Vec<Milestone>,
    /// The user's age at the end of the projection, when the birth year is known.
    pub age_at_end: Option<i32>,
    /// When registered room runs out at the monthly amount; null with no room set up.
    pub runway: Option<crate::room::Runway>,
}

/// A round amount invested (put in and growth together).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Milestone {
    pub amount: Cents,
    /// The end of the first month at or above the amount; a later dip doesn't
    /// undo it. Amounts already passed at the first check-in are left out.
    pub date: NaiveDate,
    /// True when still ahead. Projected in the dollars of the day, not today's
    /// dollars: the balance the accounts would show.
    pub projected: bool,
    /// The milestone before it, or the first check-in.
    pub from: NaiveDate,
    /// Whole months from `from` to `date`.
    pub months: i64,
    /// Put in and market growth between `from` and `date`.
    pub put_in: Cents,
    pub growth: Cents,
}

/// Overrides for the defaults; anything left out uses the default.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Overrides {
    pub mix: Option<AssetMix>,
    pub return_pct: Option<Decimal>,
    pub fees_pct: Option<Decimal>,
    pub inflation_pct: Option<Decimal>,
    pub monthly_savings: Option<Cents>,
    pub years: Option<u32>,
    /// For the age at the end.
    pub birth_year: Option<i32>,
}

/// `history` is month by month, oldest first, ending at `now`. Months after
/// `last_check_in` have no savings data yet.
/// `past` is from `past()` over month ends from the first check-in to today.
pub fn pace(history: &[HistoryPoint], last_check_in: Option<NaiveDate>, now: &NetWorth, past: Vec<ProjectionPoint>, o: &Overrides) -> Pace {
    let counted = |p: &HistoryPoint| p.from >= first_date(history) && last_check_in.is_some_and(|d| p.from < d);
    let tracked: Vec<i64> = now.accounts.iter().filter(|l| l.account.kind.tracks_movements()).map(|l| l.account.id).collect();
    let invested = |p: &HistoryPoint| p.accounts.iter().filter(|v| tracked.contains(&v.account_id)).filter_map(|v| v.put_in).sum::<Cents>();
    let months: Vec<MonthInvested> = history
        .iter()
        .map(|p| {
            let has_data = p.recorded && p.unsplit == Cents(0) && counted(p);
            MonthInvested { to: p.to, invested: has_data.then(|| invested(p)), employer: has_data.then_some(p.employer) }
        })
        .collect();
    let known: Vec<&MonthInvested> = months.iter().rev().filter(|m| m.invested.is_some()).take(12).collect();
    let mean = |f: &dyn Fn(&MonthInvested) -> Cents| {
        (!known.is_empty()).then(|| {
            let sum = Decimal::from(known.iter().map(|m| f(m).0).sum::<i64>());
            Cents((sum / Decimal::from(known.len())).round().to_i64().expect("fits"))
        })
    };
    let average = mean(&|m| m.invested.unwrap_or_default());
    let average_employer = mean(&|m| m.employer.unwrap_or_default());

    let g = guidelines();
    let mix = o.mix.unwrap_or(AssetMix::Balanced);
    let defaults = Assumptions {
        mix,
        return_pct: mix.return_pct(&g),
        fees_pct: DEFAULT_FEES_PCT,
        inflation_pct: g.inflation,
        monthly_savings: average.unwrap_or(Cents(0)),
        years: DEFAULT_YEARS,
    };
    let a = Assumptions {
        mix,
        return_pct: o.return_pct.unwrap_or(defaults.return_pct),
        fees_pct: o.fees_pct.unwrap_or(defaults.fees_pct),
        inflation_pct: o.inflation_pct.unwrap_or(defaults.inflation_pct),
        monthly_savings: o.monthly_savings.unwrap_or(defaults.monthly_savings),
        years: o.years.unwrap_or(defaults.years),
    };
    let returns = returns(&past);
    let milestones = milestones(&past, &a);
    let today = past.last().filter(|p| p.date == now.as_of);
    let mut projection = project(now, today.map(|p| p.put_in), &a);
    projection[0].accounts = today.map(|p| p.accounts.clone()).unwrap_or_default();
    let past: Vec<ProjectionPoint> = past.iter().filter(|p| p.date.month() == 12 && p.date.day() == 31 && p.date < now.as_of).cloned().collect();
    let age_at_end = o.birth_year.zip(projection.last()).map(|(b, p)| p.date.year() - b);
    let average_months = known.len();
    Pace { months, average, average_months, average_employer, assumptions: a, defaults, guidelines: g, projection, past, returns, milestones, age_at_end, runway: None }
}

/// The first month with a recorded balance starts the savings data; the month
/// it was first recorded in is all opening balances, so it isn't savings.
fn first_date(history: &[HistoryPoint]) -> NaiveDate {
    history.iter().find(|p| p.recorded).map_or(NaiveDate::MAX, |p| p.to)
}

/// A yearly growth factor as a monthly one.
fn monthly(yearly: Decimal) -> Decimal {
    yearly.powd(Decimal::ONE / Decimal::from(12))
}

/// How many milestones ahead to project, and how far to look for them.
const MILESTONES_AHEAD: usize = 3;
const MILESTONE_MAX_MONTHS: u32 = 60 * 12;

/// The gap between milestones, from the most ever invested: small enough that
/// the next one is in reach, large enough that the list stays short.
fn milestone_step(peak: Cents) -> i64 {
    let dollars = match peak.0 / 100 {
        ..100_000 => 25_000,
        ..2_000_000 => 100_000,
        ..10_000_000 => 500_000,
        _ => 5_000_000,
    };
    dollars * 100
}

/// Milestones reached in `points` (from `past()`: the first check-in, month
/// ends, today), then the next ones. Ahead, investments grow at the return
/// after fees, and the monthly contribution keeps up with inflation.
fn milestones(points: &[ProjectionPoint], a: &Assumptions) -> Vec<Milestone> {
    let (Some(first), Some(now)) = (points.first(), points.last()) else { return vec![] };
    let step = milestone_step(points.iter().map(|p| p.investments).max().unwrap_or_default());
    let mut next = (first.investments.0.max(0) / step + 1) * step;
    let mut from = (first.date, first.investments, first.put_in);
    let mut out = vec![];
    let mut reach = |next: &mut i64, date: NaiveDate, investments: Cents, put_in: Cents, projected: bool| {
        while investments.0 >= *next && (!projected || out.iter().filter(|m: &&Milestone| m.projected).count() < MILESTONES_AHEAD) {
            let put = put_in - from.2;
            out.push(Milestone {
                amount: Cents(*next),
                date,
                projected,
                from: from.0,
                // An average month is 30.4375 days (365.25 / 12).
                months: ((date - from.0).num_days() as f64 / 30.4375).round() as i64,
                put_in: put,
                growth: investments - from.1 - put,
            });
            from = (date, investments, put_in);
            *next += step;
        }
    };
    for p in &points[1..] {
        reach(&mut next, p.date, p.investments, p.put_in, false);
    }

    let growth = monthly(Decimal::ONE + (a.return_pct - a.fees_pct) / Decimal::ONE_HUNDRED);
    let inflation = monthly(Decimal::ONE + a.inflation_pct / Decimal::ONE_HUNDRED);
    let last = next + step * (MILESTONES_AHEAD as i64 - 1);
    let mut saving = Decimal::from(a.monthly_savings.0);
    let mut value = Decimal::from(now.investments.0);
    let mut put_in = Decimal::from(now.put_in.0);
    let cents = |d: Decimal| Cents(d.round().to_i64().unwrap_or(i64::MAX));
    for m in 1..=MILESTONE_MAX_MONTHS {
        saving *= inflation;
        value = value * growth + saving;
        put_in += saving;
        reach(&mut next, now.date + chrono::Months::new(m), cents(value), cents(put_in), true);
        // Stop once the last one is reached, or when nothing is left to grow.
        if value >= Decimal::from(last) || value <= Decimal::ZERO && saving <= Decimal::ZERO {
            break;
        }
    }
    out
}

/// Investments grow at the real return after fees and receive the monthly
/// contributions.
fn project(now: &NetWorth, put_in_now: Option<Cents>, a: &Assumptions) -> Vec<ProjectionPoint> {
    let nominal = Decimal::ONE + (a.return_pct - a.fees_pct) / Decimal::ONE_HUNDRED;
    let monthly_rate = monthly(nominal / (Decimal::ONE + a.inflation_pct / Decimal::ONE_HUNDRED)) - Decimal::ONE;

    let invested: i64 = now
        .accounts
        .iter()
        .filter(|l| l.account.kind.tracks_movements() && l.account.kind != AccountKind::Property)
        .filter_map(|l| l.counted.as_ref().map(|f| f.cents.0))
        .sum();
    let mut value = Decimal::from(invested);
    let mut put_in = put_in_now.unwrap_or(Cents(invested));
    let saving = Decimal::from(a.monthly_savings.0);

    let mut out = vec![ProjectionPoint { date: now.as_of, investments: Cents(invested), put_in, accounts: vec![] }];
    for year in 1..=a.years {
        for _ in 0..12 {
            value = value * (Decimal::ONE + monthly_rate) + saving;
        }
        put_in = Cents(put_in.0 + a.monthly_savings.0 * 12);
        let date = now.as_of.with_year(now.as_of.year() + year as i32).unwrap_or(now.as_of);
        out.push(ProjectionPoint { date, investments: Cents(value.round().to_i64().unwrap_or(i64::MAX)), put_in, accounts: vec![] });
    }
    out
}

/// Investments at the first check-in (`opening`), then at each end of
/// `history`, which starts there. Put in: the investments at the first
/// check-in plus contributions since; the rest, including change that can't
/// be split, is growth.
pub fn past(history: &[HistoryPoint], opening: &NetWorth) -> Vec<ProjectionPoint> {
    let investment = |l: &crate::AccountLine| l.account.kind.tracks_movements() && l.account.kind != AccountKind::Property;
    // Per account: id, value, put in so far.
    let mut acc: Vec<(i64, Cents, Cents)> = opening
        .accounts
        .iter()
        .filter(|l| investment(l))
        .map(|l| {
            let c = l.counted.as_ref().map_or(Cents(0), |f| f.cents);
            (l.account.id, c, c)
        })
        .collect();
    let point = |date, acc: &[(i64, Cents, Cents)]| ProjectionPoint {
        date,
        investments: acc.iter().map(|a| a.1).sum(),
        put_in: acc.iter().map(|a| a.2).sum(),
        accounts: acc.iter().map(|&(account_id, investments, put_in)| AccountPoint { account_id, investments, put_in }).collect(),
    };
    let first = point(opening.as_of, &acc);
    std::iter::once(first)
        .chain(history.iter().map(|p| {
            for a in acc.iter_mut() {
                let v = p.accounts.iter().find(|v| v.account_id == a.0);
                a.1 = v.map_or(Cents(0), |v| v.value);
                a.2 = a.2 + v.and_then(|v| v.put_in).unwrap_or_default();
            }
            point(p.to, &acc)
        }))
        .collect()
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct YearReturn {
    pub year: i32,
    /// Percent, after fees, before inflation. The first and the current year
    /// cover only their recorded months.
    #[schema(value_type = String)]
    pub pct: Decimal,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Returns {
    pub years: Vec<YearReturn>,
    /// Percent a year over every recorded month; null under 12 months.
    #[schema(value_type = Option<String>)]
    pub annual_pct: Option<Decimal>,
    /// The first recorded month.
    pub since: Option<NaiveDate>,
    /// Percent a year over the last 5 years; null with less recorded.
    #[schema(value_type = Option<String>)]
    pub five_year_pct: Option<Decimal>,
}

/// Time-weighted returns from consecutive points of `past()`. Each period's
/// return is its growth over the investments at its start plus half its
/// contributions (modified Dietz); periods chain within a year and overall.
/// Periods with nothing invested are skipped.
pub fn returns(points: &[ProjectionPoint]) -> Returns {
    let mut by_year: Vec<(i32, Decimal)> = vec![];
    let mut all = Decimal::ONE;
    let mut since = None;
    let mut days = 0i64;
    let five_from = points.last().and_then(|p| p.date.with_year(p.date.year() - 5));
    let (mut five, mut five_days) = (Decimal::ONE, 0i64);
    for w in points.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let put = Decimal::from((b.put_in - a.put_in).0);
        let base = Decimal::from(a.investments.0) + put / Decimal::TWO;
        if base <= Decimal::ZERO {
            continue;
        }
        let r = Decimal::ONE + (Decimal::from((b.investments - a.investments).0) - put) / base;
        since.get_or_insert(a.date);
        days += (b.date - a.date).num_days();
        all *= r;
        if five_from.is_some_and(|f| a.date >= f) {
            five *= r;
            five_days += (b.date - a.date).num_days();
        }
        match by_year.last_mut() {
            Some((y, g)) if *y == b.date.year() => *g *= r,
            _ => by_year.push((b.date.year(), r)),
        }
    }
    let pct = |g: Decimal| ((g - Decimal::ONE) * Decimal::ONE_HUNDRED).round_dp(1);
    let annual_pct = (days >= 365 && all > Decimal::ZERO).then(|| pct(all.powd(Decimal::from(365) / Decimal::from(days))));
    let five_year_pct = (since.zip(five_from).is_some_and(|(s, f)| s <= f) && five > Decimal::ZERO).then(|| pct(five.powd(Decimal::from(365) / Decimal::from(five_days))));
    Returns { years: by_year.into_iter().map(|(year, g)| YearReturn { year, pct: pct(g) }).collect(), annual_pct, since, five_year_pct }
}
