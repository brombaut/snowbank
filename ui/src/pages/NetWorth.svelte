<script lang="ts">
  import { data, groups, invested } from '../data.svelte';
  import { formatAmount, formatDate, formatHeadline, formatMonth, formatMonthYear, formatWhole, t } from '../i18n';
  import Amount from '../lib/Amount.svelte';
  import Swatch from '../lib/Swatch.svelte';
  import MonthlyChange from '../lib/MonthlyChange.svelte';
  import AccountHistory from '../lib/AccountHistory.svelte';
  import type { HistoryPoint } from '../api';

  const nw = $derived(data.nw!);
  const recorded = $derived(nw.accounts.filter((l) => l.counted));
  const loanFor = (id: number) => data.loans.find((l) => l.account_id === id);
  const points = $derived(data.history.filter((p) => p.recorded));
  // Every month with a change: all but the first recorded month end.
  const months = $derived(points.filter((p) => p.from >= points[0]?.to));
  const year = new Date().getFullYear();
  const asOf = $derived(data.checkIns.at(-1)?.date ?? nw.as_of);
  const latest = $derived(points.at(-1));

  /** A calendar year, or the last 1 or 5 years, or everything. */
  type Range = number | '1y' | '3y' | '5y' | 'all';
  const ranges: { range: Range; label: string }[] = [
    { range: '1y', label: t('chart.range_1y') },
    { range: '3y', label: t('chart.range_3y') },
    { range: '5y', label: t('chart.range_5y') },
    { range: 'all', label: t('chart.range_all') },
  ];
  let range = $state<Range>(year);
  /** Every year with a change, newest first. */
  const years = $derived(Array.from(new Set(months.map((p) => Number(p.to.slice(0, 4))))).sort((a, b) => b - a));

  /** The sheet's columns: months for a year or less, calendar years beyond. */
  const columns = $derived.by(() => {
    if (typeof range === 'number') {
      const y = range;
      return Array.from({ length: 12 }, (_, i) => {
        const prefix = `${y}-${String(i + 1).padStart(2, '0')}`;
        return { label: formatMonth(`${prefix}-01`), pts: months.filter((p) => p.to.startsWith(prefix)) };
      });
    }
    if (range === '1y') {
      // The last 12 months with a change: the current month counts once it has one.
      const done = months.at(-1)?.change === 0 ? months.slice(0, -1) : months;
      return done.slice(-12).map((p) => ({ label: formatMonth(p.to), pts: [p] }));
    }
    const first = range === '5y' ? year - 4 : range === '3y' ? year - 2 : Number(months[0]?.to.slice(0, 4) ?? year);
    return Array.from({ length: year - first + 1 }, (_, i) => {
      const y = String(first + i);
      return { label: y, pts: months.filter((p) => p.to.startsWith(y)) };
    });
  });
  const unit = $derived<'month' | 'year'>(typeof range === 'number' || range === '1y' ? 'month' : 'year');
  /** The two columns before the range, so a rolling average starts full. */
  const lead = $derived.by(() => {
    const first = columns[0];
    if (!first) return [];
    if (unit === 'month') {
      const key = typeof range === 'number' ? `${range}-01` : (first.pts[0]?.to.slice(0, 7) ?? '');
      return months.filter((p) => p.to.slice(0, 7) < key).slice(-2).map((p) => ({ label: p.to, pts: [p] }));
    }
    const y = Number(first.label);
    return [y - 2, y - 1].map((v) => ({ label: String(v), pts: months.filter((p) => p.to.startsWith(String(v))) }));
  });
  const shown = $derived(columns.flatMap((c) => c.pts));
  const sum = (f: (p: HistoryPoint) => number) => shown.reduce((a, p) => a + f(p), 0);
  const lastActive = $derived(shown.findLast((p) => p.change !== 0) ?? shown.at(-1));
  const period = $derived(lastActive ? `${formatMonthYear(shown[0].to)} – ${formatMonthYear(lastActive.to)}` : '');
  /** The time the cards cover, for their headings: "in 2026 so far", "in 2025", "Dec 2025 – Nov 2026". */
  const over = $derived(range === year ? t('net_worth.so_far', { year }) : typeof range === 'number' ? t('net_worth.in_year', { year: range }) : `· ${period}`);
  const start = $derived(shown.length ? points.find((p) => p.to === shown[0].from) : undefined);
  /** The range's last month end: balances and changes in the accounts sheet are as of it. */
  const end = $derived(shown.at(-1) ?? latest);
  const past = $derived(!!end && end.to !== latest?.to);
  /** Month ends from the range's start through its last month with a change. */
  const trail = $derived(start && lastActive ? [start, ...shown.filter((p) => p.to <= lastActive.to)] : []);
  /** Accounts in the sheet's order, so the chart stacks them the same way. */
  const ordered = $derived(groups.flatMap((g) => recorded.filter((l) => g.kinds.includes(l.account.kind)).map((l) => l.account)));
  const valueAt = (p: HistoryPoint | undefined, id: number) => p?.accounts.find((v) => v.account_id === id)?.value;
  /** Change in one account over the range; null when it had no balance at the start. */
  function changeOf(id: number) {
    const [a, b] = [valueAt(start, id), valueAt(end, id)];
    return a == null || b == null ? null : b - a;
  }

  /** "Mortgage · 4.19% fixed": semi-annual compounding is how fixed-rate mortgages compound. */
  function accountName(id: number, name: string) {
    const loan = loanFor(id);
    if (!loan) return name;
    return `${name} · ${loan.details.rate_pct}%${loan.details.compounding === 'semi_annual' ? ` ${t('loan.fixed')}` : ''}`;
  }
</script>

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('net_worth.title')}</h1>
    <dl class="cfp-meta">
      <div><dt>{t('net_worth.as_of')}</dt><dd>{formatDate(asOf)}</dd></div>
    </dl>
  </div>
  {#if months.length}
    <select class="cfp-input range" aria-label={t('chart.range')} value={String(range)}
      onchange={(e) => { const v = e.currentTarget.value; range = /^\d+$/.test(v) ? Number(v) : (v as Range); }}>
      <optgroup label={t('chart.range_year')}>
        {#each years as y (y)}<option value={String(y)}>{y}</option>{/each}
      </optgroup>
      <optgroup label={t('chart.range_last')}>
        {#each ranges as r (r.range)}<option value={String(r.range)}>{r.label}</option>{/each}
      </optgroup>
    </select>
  {/if}
</header>

<div class="cfp-strip">
  <div>
    <span class="cfp-label">{t('net_worth.title')}</span>
    <span class="cfp-num-xl" class:is-neg={nw.net_worth.cents < 0}>
      {nw.net_worth.cents < 0 ? `(${formatHeadline(nw.net_worth.cents)})` : formatHeadline(nw.net_worth.cents)}
    </span>
    <span class="cfp-caption nowrap">
      {t('net_worth.assets_liabilities', { assets: formatWhole(nw.assets.cents) })}
      <span class="is-neg">({formatWhole(nw.liabilities.cents)})</span>
    </span>
  </div>
  {#if shown.length}
    <div>
      <span class="cfp-label">{t('net_worth.change')} {over}</span>
      <Amount cents={sum((p) => p.change)} change size="lg" whole />
    </div>
    <div>
      <span class="cfp-label">{t('chart.saved_invested')} {over}</span>
      <Amount cents={sum(invested)} size="lg" whole />
    </div>
  {/if}
</div>

{#if months.length}
  <MonthlyChange {columns} {lead} {unit} total={typeof range === 'number' ? String(range) : t('chart.total')} />
{/if}

{#if recorded.length}
  <section class="cfp-panel sheet">
    <header>
      <h2 class="cfp-heading">{t('net_worth.accounts')}</h2>
      {#if recorded.some((l) => l.account.share_pct !== 100)}<span class="cfp-caption">{t('net_worth.accounts_caption')}</span>{/if}
    </header>
    <div class="side">
      {#if trail.length > 1}<AccountHistory points={trail} accounts={ordered} />{/if}
      <table class="cfp-sheet tight">
        <thead>
          <tr class="hdr">
            <th>{t('col.account')}</th>
            <th class="r">{t('col.balance')}{#if past && end}{` · ${formatMonthYear(end.to)}`}{/if}</th>
            {#if start}<th class="r">{t('col.change')}</th>{/if}
          </tr>
        </thead>
        <tbody>
          {#each groups as g (g.label)}
            {@const lines = recorded.filter((l) => g.kinds.includes(l.account.kind))}
            {#if lines.length}
              <tr class="grp"><td colspan="3">{t(g.label)}</td></tr>
              {#each lines as l (l.account.id)}
                {@const id = l.account.id}
                <tr>
                  <td><Swatch colour={l.account.colour} />{accountName(id, l.account.name)}{#if l.account.share_pct !== 100}<span class="cfp-caption"> · {l.account.share_pct}%</span>{/if}</td>
                  <td class="r"><Amount cents={valueAt(end, id) ?? null} whole /></td>
                  {#if start}<td class="r"><Amount cents={changeOf(id)} change whole /></td>{/if}
                </tr>
              {/each}
            {/if}
          {/each}
          <tr class="total">
            <td><i class="line"></i>{t('net_worth.title')}</td>
            <td class="r"><Amount cents={end?.net_worth ?? nw.net_worth.cents} whole /></td>
            {#if start && end}<td class="r"><Amount cents={end.net_worth - start.net_worth} change whole /></td>{/if}
          </tr>
        </tbody>
      </table>
    </div>
  </section>
{:else}
  <div class="cfp-note">{t('net_worth.empty')}</div>
{/if}

{#if data.loans.length}
  <section class="cfp-panel sheet">
    <header><h2 class="cfp-heading">{t('loan.payoff')}</h2><span class="cfp-caption">{t('loan.payoff_caption')}</span></header>
    <table class="cfp-sheet">
      <thead>
        <tr class="hdr">
          <th>{t('col.account')}</th><th class="r">{t('col.balance')}</th><th class="r">{t('col.payment')}</th>
          <th class="paid">{t('col.paid')}</th><th class="r">{t('col.interest_left')}</th><th class="r">{t('col.payoff')}</th>
        </tr>
      </thead>
      <tbody>
        {#each data.loans as l (l.account_id)}
          {@const name = nw.accounts.find((x) => x.account.id === l.account_id)?.account.name ?? ''}
          {@const paid = l.first_balance - l.balance}
          <tr>
            <td>{accountName(l.account_id, name)}</td>
            <td class="r"><Amount cents={-l.balance} /></td>
            <td class="r"><span class="cfp-num">{formatAmount(l.details.payment)}</span> <span class="cfp-caption">/ {t(`loan.frequency.${l.details.frequency}`).toLowerCase()}</span></td>
            <td>
              <div class="cfp-meter"><b style:width="{l.first_balance > 0 ? Math.max(0, Math.min(100, (paid / l.first_balance) * 100)) : 0}%"></b></div>
              <span class="cfp-caption">{t('loan.paid_since', { amount: formatAmount(paid), date: formatDate(l.first_as_of) })}</span>
            </td>
            <td class="r">{#if l.interest_left != null}<span class="cfp-num is-pencil">{formatAmount(l.interest_left)}</span>{:else}<span class="cfp-num dash">—</span>{/if}</td>
            <td class="r">{#if l.payoff_date}<span class="cfp-num is-pencil">{formatDate(l.payoff_date)}</span>{:else}<span class="cfp-caption">{t('loan.never')}</span>{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
{/if}

<style>
  .range { width: auto; padding-right: var(--space-6); }
  .sheet {
    overflow: hidden;
  }
  /* The chart and the accounts next to each other; stacked in a narrow window. */
  .side { display: grid; grid-template-columns: minmax(0, 1fr) minmax(380px, 42%); align-items: stretch; }
  .side > :global(.plot) { border-right: 1px solid var(--rule); }
  .side > table:only-child { grid-column: 1 / -1; }
  .tight { align-self: start; }
  .tight td, .tight th { height: 30px; padding-top: var(--space-1); padding-bottom: var(--space-1); }
  .tight tr.grp td { height: 24px; }
  .line { display: inline-block; width: 14px; border-top: 2px solid var(--ink); margin-right: var(--space-2); vertical-align: 4px; }
  @media (max-width: 1150px) {
    .side { grid-template-columns: minmax(0, 1fr); }
    .side > :global(.plot) { border-right: 0; border-bottom: 1px solid var(--rule); }
  }
  .nowrap {
    white-space: nowrap;
  }
  .paid {
    width: 24%;
  }
  .dash {
    color: var(--ink-3);
  }
</style>
