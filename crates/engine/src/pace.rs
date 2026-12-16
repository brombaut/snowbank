//! Savings pace: savings measured from balances, and where that pace leads.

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
/// Default projection length when no birth year is known.
pub const DEFAULT_YEARS: u32 = 25;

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
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MonthSaved {
    pub to: NaiveDate,
    /// Savings that month: change in net worth less market growth and property
    /// revaluation. Null when part of the change isn't split (imported history
    /// without money in/out) or nothing was recorded yet.
    pub saved: Option<Cents>,
    /// Of which, employer contributions. Null when `saved` is.
    pub employer: Option<Cents>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ProjectionPoint {
    pub date: NaiveDate,
    /// Net worth in today's dollars, pre-tax.
    pub net_worth: Cents,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Pace {
    pub months: Vec<MonthSaved>,
    /// Average saved per month over the last 12 months with savings data.
    pub average: Option<Cents>,
    /// How many months the average uses (up to 12).
    pub average_months: usize,
    /// Of the average, employer contributions per month.
    pub average_employer: Option<Cents>,
    /// Saved this calendar year: every amount split so far, as in the monthly change sheet.
    pub saved_this_year: Cents,
    /// The assumptions used, and the defaults they start from.
    pub assumptions: Assumptions,
    pub defaults: Assumptions,
    pub guidelines: Guidelines,
    /// Net worth now, then once a year.
    pub projection: Vec<ProjectionPoint>,
    /// The user's age at the end of the projection, when the birth year is known.
    pub age_at_end: Option<i32>,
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
    /// With a birth year, the projection runs to age 65 by default.
    pub birth_year: Option<i32>,
}

/// `history` is month by month, oldest first, ending at `now`. Months after
/// `last_check_in` have no savings data yet.
pub fn pace(history: &[HistoryPoint], last_check_in: Option<NaiveDate>, now: &NetWorth, o: &Overrides) -> Pace {
    let counted = |p: &HistoryPoint| p.from >= first_date(history) && last_check_in.is_some_and(|d| p.from < d);
    let months: Vec<MonthSaved> = history
        .iter()
        .map(|p| {
            let has_data = p.recorded && p.unsplit == Cents(0) && counted(p);
            MonthSaved { to: p.to, saved: has_data.then_some(p.put_in), employer: has_data.then_some(p.employer) }
        })
        .collect();
    let known: Vec<&MonthSaved> = months.iter().rev().filter(|m| m.saved.is_some()).take(12).collect();
    let mean = |f: &dyn Fn(&MonthSaved) -> Cents| {
        (!known.is_empty()).then(|| {
            let sum = Decimal::from(known.iter().map(|m| f(m).0).sum::<i64>());
            Cents((sum / Decimal::from(known.len())).round().to_i64().expect("fits"))
        })
    };
    let average = mean(&|m| m.saved.unwrap_or_default());
    let average_employer = mean(&|m| m.employer.unwrap_or_default());
    let year = now.as_of.year();
    // The year counts every amount split so far, like the monthly change sheet;
    // the average above skips months with change not split.
    let saved_this_year = history.iter().filter(|p| p.recorded && p.to.year() == year && counted(p)).map(|p| p.put_in).sum();

    let g = guidelines();
    let mix = o.mix.unwrap_or(AssetMix::Balanced);
    let defaults = Assumptions {
        mix,
        return_pct: mix.return_pct(&g),
        fees_pct: DEFAULT_FEES_PCT,
        inflation_pct: g.inflation,
        monthly_savings: average.unwrap_or(Cents(0)),
        years: o.birth_year.map_or(DEFAULT_YEARS, |b| (65 - (now.as_of.year() - b)).clamp(1, 60) as u32),
    };
    let a = Assumptions {
        mix,
        return_pct: o.return_pct.unwrap_or(defaults.return_pct),
        fees_pct: o.fees_pct.unwrap_or(defaults.fees_pct),
        inflation_pct: o.inflation_pct.unwrap_or(defaults.inflation_pct),
        monthly_savings: o.monthly_savings.unwrap_or(defaults.monthly_savings),
        years: o.years.unwrap_or(defaults.years),
    };
    let projection = project(now, &a);
    let age_at_end = o.birth_year.zip(projection.last()).map(|(b, p)| p.date.year() - b);
    let average_months = known.len();
    Pace { months, average, average_months, average_employer, saved_this_year, assumptions: a, defaults, guidelines: g, projection, age_at_end }
}

/// The first month with a recorded balance starts the savings data; the month
/// it was first recorded in is all opening balances, so it isn't savings.
fn first_date(history: &[HistoryPoint]) -> NaiveDate {
    history.iter().find(|p| p.recorded).map_or(NaiveDate::MAX, |p| p.to)
}

/// Investments grow at the real return after fees and receive the monthly
/// savings; cash, property and debts stay level in today's dollars.
fn project(now: &NetWorth, a: &Assumptions) -> Vec<ProjectionPoint> {
    let hundred = Decimal::ONE_HUNDRED;
    let real_annual = (Decimal::ONE + (a.return_pct - a.fees_pct) / hundred) / (Decimal::ONE + a.inflation_pct / hundred) - Decimal::ONE;
    let monthly_rate = (Decimal::ONE + real_annual).powd(Decimal::ONE / Decimal::from(12)) - Decimal::ONE;

    let invested: i64 = now
        .accounts
        .iter()
        .filter(|l| l.account.kind.tracks_movements() && l.account.kind != AccountKind::Property)
        .filter_map(|l| l.counted.as_ref().map(|f| f.cents.0))
        .sum();
    let other = Decimal::from(now.net_worth.cents.0 - invested);
    let mut value = Decimal::from(invested);
    let saving = Decimal::from(a.monthly_savings.0);

    let mut out = vec![ProjectionPoint { date: now.as_of, net_worth: now.net_worth.cents }];
    for year in 1..=a.years {
        for _ in 0..12 {
            value = value * (Decimal::ONE + monthly_rate) + saving;
        }
        let date = now.as_of.with_year(now.as_of.year() + year as i32).unwrap_or(now.as_of);
        let total = (value + other).round().to_i64().unwrap_or(i64::MAX);
        out.push(ProjectionPoint { date, net_worth: Cents(total) });
    }
    out
}
