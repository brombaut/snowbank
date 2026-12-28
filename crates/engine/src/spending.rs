//! Spending over a month, a year or all dates, next to what came before.

use crate::Cents;
use crate::expenses::{Category, Expense};
use chrono::{Datelike, Days, Months, NaiveDate};
use serde::Serialize;
use std::collections::HashMap;
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    /// Any day of the month.
    Month(NaiveDate),
    Year(i32),
    All,
}

/// What was spent in the period, and in the ones it is compared with, without
/// one-off expenses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Figures {
    pub amount: Cents,
    /// Over `previous_from` to `previous_to`; null when there is nothing to compare with.
    pub previous: Option<Cents>,
    /// Per month, over `average_from` to `average_to`.
    pub average: Option<Cents>,
}

/// One bar of the chart: a month, or a year when all dates are shown.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SpendingColumn {
    pub from: NaiveDate,
    pub to: NaiveDate,
    /// False before the first month with expenses and after the last.
    pub recorded: bool,
    pub fixed: Cents,
    pub variable: Cents,
    pub one_off: Cents,
    /// All of it.
    pub total: Cents,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CategorySpending {
    pub category_id: i64,
    pub name: String,
    pub fixed: bool,
    pub figures: Figures,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct GroupSpending {
    pub group: String,
    pub figures: Figures,
    /// Largest first.
    pub categories: Vec<CategorySpending>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Spending {
    pub from: NaiveDate,
    /// The last day compared: today in the current month, the end of the last
    /// month with expenses in a year still being recorded, else the period's end.
    pub to: NaiveDate,
    /// True when the period isn't over, so it is compared with the same days
    /// of earlier ones.
    pub partial: bool,
    /// The month before, or the year before if it was recorded in full.
    pub previous_from: Option<NaiveDate>,
    pub previous_to: Option<NaiveDate>,
    /// The months averaged: those on the chart (every month, for all dates),
    /// without the current one while it isn't over.
    pub average_from: Option<NaiveDate>,
    pub average_to: Option<NaiveDate>,
    /// The average of those months in full, for the chart's line. The averages in
    /// the figures count only the same days when a month isn't over.
    pub month_average: Option<Cents>,
    /// Everything spent in the period.
    pub spent: Cents,
    /// The part of it that is one-off, which no other figure counts.
    pub one_off: Cents,
    /// True when the period before or the average has one-offs left out.
    pub one_offs_left_out: bool,
    pub total: Figures,
    pub fixed: Figures,
    pub variable: Figures,
    pub columns: Vec<SpendingColumn>,
    /// Largest first.
    pub groups: Vec<GroupSpending>,
}

pub(crate) type Span = (NaiveDate, NaiveDate);

pub(crate) fn month_start(d: NaiveDate) -> NaiveDate {
    d - Days::new(d.day0().into())
}

pub(crate) fn month_end(d: NaiveDate) -> NaiveDate {
    month_start(d) + Months::new(1) - Days::new(1)
}

pub(crate) fn jan1(year: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, 1, 1).expect("a year of a real date")
}

/// The same day `months` earlier; a month's last day stays the last day.
pub(crate) fn back(d: NaiveDate, months: u32) -> NaiveDate {
    let to = d - Months::new(months);
    if d == month_end(d) { month_end(to) } else { to }
}

pub(crate) fn months_between(from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
    std::iter::successors(Some(month_start(from)), |m| Some(*m + Months::new(1))).take_while(|m| *m <= to).collect()
}

/// The last day of a period to compare: today in the current month, the end of
/// the last recorded month if the period is still being recorded, else its end.
pub(crate) fn compared_to((from, end): Span, last_end: NaiveDate, today: NaiveDate) -> NaiveDate {
    if last_end >= today && (from..=end).contains(&today) {
        today
    } else if (from..end).contains(&last_end) {
        last_end
    } else {
        end
    }
}

/// `picked` holds the expenses to count; `first` and `last` are the first and
/// last days with any expense, picked or not. A month is shown among `months`
/// months, or as many as are recorded.
pub fn spending(picked: &[&Expense], categories: &[Category], first: NaiveDate, last: NaiveDate, period: Period, months: u32, today: NaiveDate) -> Spending {
    let (first, last_end, this) = (month_start(first), month_end(last), month_start(today));
    let (from, end) = match period {
        Period::Month(m) => (month_start(m), month_end(m)),
        Period::Year(y) => (jan1(y), jan1(y + 1) - Days::new(1)),
        Period::All => (first, last_end),
    };
    let to = compared_to((from, end), last_end, today);

    let previous: Option<Span> = match period {
        Period::Month(_) => Some((from - Months::new(1), back(to, 1))),
        Period::Year(y) => Some((jan1(y - 1), back(to, 12))),
        Period::All => None,
    }
    .filter(|p| p.0 >= first);
    let spans: Vec<Span> = match period {
        // The latest months while the month is one of them, else those up to the end of its year.
        Period::Month(_) => {
            let latest = month_start(last_end).max(from);
            let until = if from > latest - Months::new(months) { latest } else { jan1(from.year()) + Months::new(11) };
            months_between((until - Months::new(months - 1)).max(first.min(from)), until)
        }
        Period::Year(_) => months_between(from, end),
        Period::All => vec![],
    }
    .into_iter()
    .map(|m| (m, month_end(m)))
    .chain((period == Period::All).then(|| (first.year()..=last.year()).map(|y| (jan1(y), jan1(y + 1) - Days::new(1)))).into_iter().flatten())
    .collect();
    // The full months averaged: those on the chart with expenses, without the
    // current one while it isn't over (unless it is all there is).
    let mut full: Vec<Span> = match period {
        Period::All => months_between(first, last_end).into_iter().map(|m| (m, month_end(m))).collect(),
        _ => spans.iter().copied().filter(|s| s.0 >= first && s.0 <= last_end).collect(),
    };
    if full.len() > 1 && full.last().is_some_and(|s| s.0 == this) && today != month_end(today) {
        full.pop();
    }
    if full.len() == 1 && full[0].0 == from && matches!(period, Period::Month(_)) {
        full.clear(); // a month isn't compared with itself
    }
    // A month not over yet is compared with the same days of the others.
    let averaged: Vec<Span> = match period {
        Period::Month(_) if to < end => full.iter().map(|s| (s.0, s.1.min(s.0 + Days::new(to.day0().into())))).collect(),
        _ => full.clone(),
    };

    let by_id: HashMap<i64, &Category> = categories.iter().map(|c| (c.id, c)).collect();
    let (one_off, regular): (Vec<&Expense>, Vec<&Expense>) = picked.iter().copied().partition(|e| e.one_off);
    let one_offs = |span: Span| one_off.iter().filter(move |e| (span.0..=span.1).contains(&e.date));
    let sum = |span: Span, of: &dyn Fn(&Category) -> bool| {
        Cents(regular.iter().filter(|e| (span.0..=span.1).contains(&e.date) && of(by_id[&e.category_id])).map(|e| e.cents.0).sum())
    };
    let per_month = |months: &[Span], of: &dyn Fn(&Category) -> bool| {
        let (total, n) = (months.iter().map(|s| sum(*s, of).0).sum::<i64>(), months.len() as i64);
        (n > 0).then(|| Cents((2 * total + n).div_euclid(2 * n)))
    };
    let figures = |of: &dyn Fn(&Category) -> bool| Figures {
        amount: sum((from, end), of),
        previous: previous.map(|p| sum(p, of)),
        average: per_month(&averaged, of),
    };

    let columns = spans
        .into_iter()
        .map(|s| {
            let (fixed, variable) = (sum(s, &|c| c.fixed), sum(s, &|c| !c.fixed));
            let one_off = one_offs(s).map(|e| e.cents).sum::<Cents>();
            SpendingColumn { from: s.0, to: s.1, recorded: s.1 >= first && s.0 <= last_end, fixed, variable, one_off, total: fixed + variable + one_off }
        })
        .collect();

    let empty = |f: &Figures| f.amount.0 == 0 && f.previous.is_none_or(|c| c.0 == 0) && f.average.is_none_or(|c| c.0 == 0);
    let mut groups: Vec<GroupSpending> = vec![];
    for c in categories {
        let line = CategorySpending { category_id: c.id, name: c.name.clone(), fixed: c.fixed, figures: figures(&|x| x.id == c.id) };
        if empty(&line.figures) {
            continue;
        }
        match groups.iter_mut().find(|g| g.group == c.group) {
            Some(g) => g.categories.push(line),
            None => groups.push(GroupSpending { group: c.group.clone(), figures: figures(&|x| x.group == c.group), categories: vec![line] }),
        }
    }
    let largest = |f: &Figures| std::cmp::Reverse((f.amount, f.average));
    groups.sort_by_key(|g| largest(&g.figures));
    for g in &mut groups {
        g.categories.sort_by_key(|c| largest(&c.figures));
    }

    let one_off_now = one_offs((from, end)).map(|e| e.cents).sum::<Cents>();
    Spending {
        from,
        to,
        partial: to < end,
        previous_from: previous.map(|p| p.0),
        previous_to: previous.map(|p| p.1),
        average_from: full.first().map(|s| s.0),
        average_to: full.last().map(|s| s.1),
        month_average: per_month(&full, &|_| true),
        spent: sum((from, end), &|_| true) + one_off_now,
        one_off: one_off_now,
        one_offs_left_out: averaged.iter().chain(&previous).any(|s| one_offs(*s).next().is_some()),
        total: figures(&|_| true),
        fixed: figures(&|c| c.fixed),
        variable: figures(&|c| !c.fixed),
        columns,
        groups,
    }
}
