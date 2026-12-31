//! Round amounts invested: when each was reached and what it took. The next
//! ones are projected in `pace`.

use crate::Cents;
use crate::pace::{AccountPoint, ProjectionPoint};
use chrono::NaiveDate;
use serde::Serialize;
use utoipa::ToSchema;

/// The time between two points, and what changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Stretch {
    pub from: NaiveDate,
    pub to: NaiveDate,
    /// Whole months.
    pub months: i64,
    /// Investments at `from` and at `to`.
    pub start: Cents,
    pub end: Cents,
    /// The change from `start` to `end`: contributions, and market growth.
    pub put_in: Cents,
    pub growth: Cents,
}

/// A round amount invested (put in and growth together).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Milestone {
    pub amount: Cents,
    /// From the milestone before it, or the first check-in, to the end of the
    /// first month at or above the amount. A later dip doesn't undo it.
    pub stretch: Stretch,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct InvestedPoint {
    pub date: NaiveDate,
    /// The accounts that track movements, less property.
    pub investments: Cents,
    /// The same, for each of those accounts.
    pub accounts: Vec<AccountPoint>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Milestones {
    /// The first check-in, then each month end up to the last check-in, and that
    /// check-in unless it is already a month end's.
    pub points: Vec<InvestedPoint>,
    /// Oldest first. Amounts already passed at the first check-in are left out.
    pub reached: Vec<Milestone>,
    /// From the last milestone, or the first check-in, to the last check-in.
    pub since: Stretch,
}

/// The gap between milestones, from the most ever invested: small enough that
/// there are some to show, large enough that the list stays short.
pub(crate) fn step(peak: Cents) -> i64 {
    let dollars = match peak.0 / 100 {
        ..100_000 => 25_000,
        ..2_000_000 => 100_000,
        ..10_000_000 => 500_000,
        _ => 5_000_000,
    };
    dollars * 100
}

fn stretch(a: &ProjectionPoint, b: &ProjectionPoint) -> Stretch {
    let put_in = b.put_in - a.put_in;
    Stretch {
        from: a.date,
        to: b.date,
        // An average month is 30.4375 days (365.25 / 12).
        months: ((b.date - a.date).num_days() as f64 / 30.4375).round() as i64,
        start: a.investments,
        end: b.investments,
        put_in,
        growth: b.investments - a.investments - put_in,
    }
}

/// `points` is from `pace::past()`. None when nothing was ever invested.
pub fn milestones(points: &[ProjectionPoint]) -> Option<Milestones> {
    let peak = points.iter().map(|p| p.investments).max().filter(|p| p.0 > 0)?;
    let step = step(peak);
    let mut from = points.first()?;
    let mut next = (from.investments.0.max(0) / step + 1) * step;
    let mut reached = vec![];
    for p in &points[1..] {
        while p.investments.0 >= next {
            reached.push(Milestone { amount: Cents(next), stretch: stretch(from, p) });
            from = p;
            next += step;
        }
    }
    Some(Milestones {
        points: points.iter().map(|p| InvestedPoint { date: p.date, investments: p.investments, accounts: p.accounts.clone() }).collect(),
        reached,
        since: stretch(from, points.last()?),
    })
}
