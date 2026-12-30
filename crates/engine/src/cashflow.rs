//! What came in, what was spent and what was invested, month by month.

use crate::expenses::Expense;
use crate::pay::{Pay, PayKind};
use crate::spending::{Period, jan1, month_end, month_start, months_between};
use crate::{AccountKind, Cents, CheckIn, HistoryPoint, MovementKind, NetWorth};
use chrono::{Datelike, Months, NaiveDate};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct KindAmount {
    pub kind: AccountKind,
    pub cents: Cents,
}

/// Over one month, over several, or an average month.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct Flow {
    /// Gross pay with taxable benefits.
    pub gross: Cents,
    pub take_home: Cents,
    /// Income other than pay, such as a tax refund.
    pub other: Cents,
    pub spent: Cents,
    /// Gross pay without taxable benefits, and other income. It went to
    /// `taxes`, `deductions`, `spent`, `own` and `left`, which add up to it.
    pub income: Cents,
    pub taxes: Cents,
    /// Taken off pay, other than taxes and `payroll`.
    pub deductions: Cents,
    /// Invested without the employer's part.
    pub own: Cents,
    /// Of `own`, what came off pay, such as a group RRSP: contributions to
    /// accounts the employer also pays into, up to the pre-tax deductions.
    pub payroll: Cents,
    /// Take-home and other income, less what was spent and what was invested
    /// from them. Below zero when more went out than the income recorded.
    pub left: Cents,
    /// Contributions to investment accounts less withdrawals, the employer's
    /// included, as Net worth counts them.
    pub invested: Cents,
    /// Of which, the employer's.
    pub employer: Cents,
    /// Invested by type of account; types with nothing are left out.
    pub by_kind: Vec<KindAmount>,
    /// Savings rate: invested as a percentage of gross, to one decimal; null
    /// without gross pay.
    pub rate: Option<f64>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FlowMonth {
    pub from: NaiveDate,
    /// True for the current month while it isn't over: left out of averages,
    /// comparisons and a year's figures. True for a year holding it.
    pub partial: bool,
    pub flow: Flow,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CashFlow {
    /// The months the figures cover, up to the last one recorded.
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub partial: bool,
    pub total: Flow,
    /// The month before, or the same months of the year before if all have pay
    /// recorded.
    pub previous_from: Option<NaiveDate>,
    pub previous_to: Option<NaiveDate>,
    pub previous: Option<Flow>,
    /// The average month of those on the chart.
    pub average_from: Option<NaiveDate>,
    pub average_to: Option<NaiveDate>,
    pub average: Option<Flow>,
    /// The chart, oldest first: months, or years over all dates.
    pub columns: Vec<FlowMonth>,
    /// The first and last months with pay recorded.
    pub recorded_from: NaiveDate,
    pub recorded_to: NaiveDate,
}

/// Put into investments in one month.
#[derive(Debug, Clone, Default)]
pub struct Invested {
    pub by_kind: Vec<KindAmount>,
    pub employer: Cents,
    /// The owner's own contributions to accounts the employer also pays into.
    pub beside_employer: Cents,
}

/// From a month of `engine::history`. Property isn't an investment here.
pub fn invested(point: &HistoryPoint, now: &NetWorth, check_ins: &[CheckIn]) -> Invested {
    let mut by_kind: Vec<KindAmount> = vec![];
    for v in &point.accounts {
        let Some(kind) = now.accounts.iter().find(|l| l.account.id == v.account_id).map(|l| l.account.kind) else { continue };
        if kind.tracks_movements() && kind != AccountKind::Property {
            add(&mut by_kind, kind, v.put_in.unwrap_or_default());
        }
    }
    let group: Vec<i64> = check_ins.iter().flat_map(|c| &c.movements).filter(|m| m.employer).map(|m| m.account_id).collect();
    let beside_employer = check_ins
        .iter()
        .flat_map(|c| c.movements.iter().filter(|m| m.on(c.date) > point.from && m.on(c.date) <= point.to))
        .filter(|m| m.kind == MovementKind::Contribution && !m.employer && group.contains(&m.account_id))
        .filter_map(|m| now.accounts.iter().find(|l| l.account.id == m.account_id).map(|l| m.cents.percent(l.account.share_pct)))
        .sum();
    Invested { by_kind, employer: point.employer, beside_employer }
}

fn add(to: &mut Vec<KindAmount>, kind: AccountKind, cents: Cents) {
    match to.iter_mut().find(|k| k.kind == kind) {
        Some(k) => k.cents = k.cents + cents,
        None => to.push(KindAmount { kind, cents }),
    }
}

/// The months with cash flow: from the first to the last with pay from work.
pub fn recorded(pay: &[Pay]) -> Option<Vec<NaiveDate>> {
    let dates = || pay.iter().filter(|p| p.kind == PayKind::Pay).map(|p| p.date);
    Some(months_between(dates().min()?, dates().max()?))
}

/// The flows added up and divided by `n`, to the nearest cent.
fn combine(flows: &[&Flow], n: i64) -> Flow {
    let mean = |c: Cents| Cents((2 * c.0 + n).div_euclid(2 * n));
    let sum = |f: fn(&Flow) -> Cents| flows.iter().map(|x| f(x)).sum::<Cents>();
    let (gross, invested) = (sum(|f| f.gross), sum(|f| f.invested));
    let mut by_kind = vec![];
    for k in flows.iter().flat_map(|f| &f.by_kind) {
        add(&mut by_kind, k.kind, k.cents);
    }
    by_kind.iter_mut().for_each(|k| k.cents = mean(k.cents));
    Flow {
        gross: mean(gross),
        take_home: mean(sum(|f| f.take_home)),
        other: mean(sum(|f| f.other)),
        spent: mean(sum(|f| f.spent)),
        income: mean(sum(|f| f.income)),
        taxes: mean(sum(|f| f.taxes)),
        deductions: mean(sum(|f| f.deductions)),
        own: mean(sum(|f| f.own)),
        payroll: mean(sum(|f| f.payroll)),
        left: mean(sum(|f| f.left)),
        invested: mean(invested),
        employer: mean(sum(|f| f.employer)),
        by_kind,
        rate: rate(invested, gross),
    }
}

fn rate(invested: Cents, gross: Cents) -> Option<f64> {
    (gross.0 > 0).then(|| (invested.0 as f64 / gross.0 as f64 * 1000.0).round() / 10.0)
}

/// `put` holds what was invested in each month of `recorded(pay)`. Without a
/// period, the last month that is over. A month is shown among `count` months.
/// None without pay, or without any in the period.
pub fn cash_flow(pay: &[Pay], expenses: &[Expense], put: &[Invested], period: Option<Period>, count: u32, today: NaiveDate) -> Option<CashFlow> {
    let recorded = recorded(pay)?;
    let all: Vec<FlowMonth> = recorded
        .iter()
        .zip(put)
        .map(|(&from, put)| {
            let within = |d: NaiveDate| (from..=month_end(from)).contains(&d);
            let sum = |kind: PayKind, f: fn(&Pay) -> Cents| pay.iter().filter(|p| p.kind == kind && within(p.date)).map(f).sum::<Cents>();
            let gross = sum(PayKind::Pay, |p| p.gross + p.taxable_benefits);
            let (take_home, other) = (sum(PayKind::Pay, |p| p.take_home), sum(PayKind::Other, |p| p.take_home));
            let spent = expenses.iter().filter(|e| within(e.date)).map(|e| e.cents).sum::<Cents>();
            let invested = put.by_kind.iter().map(|k| k.cents).sum::<Cents>();
            let by_kind = put.by_kind.iter().filter(|k| k.cents.0 != 0).cloned().collect();
            // Income and what was taken off it; deductions are the rest, so the parts add up.
            let (paid, taxes) = (sum(PayKind::Pay, |p| p.gross), sum(PayKind::Pay, |p| p.taxes));
            let payroll = put.beside_employer.min(sum(PayKind::Pay, |p| p.pre_tax));
            let own = invested - put.employer;
            let flow = Flow {
                gross,
                take_home,
                other,
                spent,
                income: paid + other,
                taxes,
                deductions: paid - taxes - payroll - take_home,
                own,
                payroll,
                left: take_home + other - spent - (own - payroll),
                invested,
                employer: put.employer,
                by_kind,
                rate: rate(invested, gross),
            };
            FlowMonth { from, partial: from == month_start(today) && today < month_end(today), flow }
        })
        .collect();
    let (first, last) = (all.first()?.from, all.last()?.from);
    let over = |from: NaiveDate, to: NaiveDate| all.iter().filter(|m| !m.partial && m.from >= from && m.from <= to).collect::<Vec<_>>();
    let flows = |months: &[&FlowMonth], n: usize| combine(&months.iter().map(|m| &m.flow).collect::<Vec<_>>(), n as i64);

    let period = period.unwrap_or_else(|| Period::Month(all.iter().rev().find(|m| !m.partial).unwrap_or(&all[0]).from));
    let (covered, previous, shown): (Vec<&FlowMonth>, Vec<&FlowMonth>, Vec<&FlowMonth>) = match period {
        Period::Month(m) => {
            let month = all.iter().find(|x| x.from == month_start(m))?;
            let before = month.from - Months::new(1);
            // The latest months while the month is one of them, else those up to the end of its year.
            let until = if month.from > last - Months::new(count) { last } else { jan1(month.from.year()) + Months::new(11) };
            let start = until - Months::new(count - 1);
            (vec![month], if month.partial { vec![] } else { over(before, before) }, all.iter().filter(|x| x.from >= start && x.from <= until).collect())
        }
        Period::Year(y) => {
            let shown: Vec<&FlowMonth> = all.iter().filter(|x| x.from.year() == y).collect();
            let mut covered = over(jan1(y), jan1(y) + Months::new(11));
            if covered.is_empty() {
                covered = shown.clone();
            }
            let (a, b) = (covered.first()?.from - Months::new(12), covered.last()?.from - Months::new(12));
            let before = over(a, b);
            let complete = before.len() == covered.len();
            (covered, if complete { before } else { vec![] }, shown)
        }
        Period::All => (over(first, last), vec![], all.iter().collect()),
    };
    let averaged: Vec<&FlowMonth> = shown.iter().filter(|m| !m.partial).copied().collect();
    let columns = match period {
        Period::All => shown
            .chunk_by(|a, b| a.from.year() == b.from.year())
            .map(|y| FlowMonth { from: jan1(y[0].from.year()), partial: y.iter().any(|m| m.partial), flow: flows(y, 1) })
            .collect(),
        _ => shown.iter().map(|m| (*m).clone()).collect(),
    };
    let span = |v: &[&FlowMonth]| (v.first().map(|m| m.from), v.last().map(|m| month_end(m.from)));
    Some(CashFlow {
        from: covered.first()?.from,
        to: month_end(covered.last()?.from),
        partial: covered.iter().any(|m| m.partial),
        total: flows(&covered, 1),
        previous_from: span(&previous).0,
        previous_to: span(&previous).1,
        previous: (!previous.is_empty()).then(|| flows(&previous, 1)),
        average_from: span(&averaged).0,
        average_to: span(&averaged).1,
        average: (averaged.len() > 1).then(|| flows(&averaged, averaged.len())),
        columns,
        recorded_from: first,
        recorded_to: last,
    })
}
