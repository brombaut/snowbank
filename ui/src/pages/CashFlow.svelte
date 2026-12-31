<script lang="ts">
  import { fillBills, getCashFlow, type CashFlow, type Flow } from '../api';
  import { data } from '../data.svelte';
  import { formatHeadline, formatMonthYear, formatSpan, t } from '../i18n';
  import Amount from '../lib/Amount.svelte';
  import FlowChart from '../lib/FlowChart.svelte';
  import { available, flowParts } from '../lib/flowParts';
  import IncomeChart from '../lib/IncomeChart.svelte';
  import Tabs from '../lib/Tabs.svelte';
  import PayView from './PayView.svelte';
  import SpendingView from './SpendingView.svelte';

  /** '' for the overview, 'spending' or 'pay'. */
  let { view }: { view: string } = $props();

  /** '2026-11' (shown among the last 12 months), '2026' or 'all'; '' until the first answer names the last month that is over. */
  let period = $state('');
  let loaded = $state(false);
  let r = $state.raw<CashFlow | null>(null);

  /** Bills that have come due count as spent; recorded once, before the first figures. */
  const filled = fillBills();

  $effect(() => {
    let current = true;
    const p = period;
    filled.then(() => getCashFlow(p, 12)).then(
      (x) => {
        if (!current) return;
        [r, loaded] = [x, true];
        if (x && !period) period = x.from.slice(0, 7);
      },
      (e) => current && (data.error = String(e.message ?? e)),
    );
    return () => (current = false);
  });

  const month = $derived(period.length === 7);
  /** Every month with pay between the first and last, newest first, by year. */
  const offered = $derived.by(() => {
    const out = new Map<string, string[]>();
    if (!r) return [];
    const [from, to] = [r.recorded_from.slice(0, 7), r.recorded_to.slice(0, 7)];
    for (let [y, m] = to.split('-').map(Number); ; m === 1 ? (y--, (m = 12)) : m--) {
      const key = `${y}-${String(m).padStart(2, '0')}`;
      if (key < from) break;
      out.set(String(y), [...(out.get(String(y)) ?? []), key]);
    }
    return [...out];
  });
  const dollars = (cents: number) => (cents < 0 ? '-' : '') + formatHeadline(cents);
  const percent = (v: number | null | undefined) => (v == null ? '—' : `${v.toFixed(1)}%`);
  const points = (v: number) => t('pay.points', { n: v.toFixed(1) });

  const tiles = $derived(
    (['income', 'spent', 'available', 'invested'] as const).map((k) => ({ k, value: (f: Flow) => Math.round((k === 'available' ? available(f) : f[k]) / 100) * 100, format: dollars, up: k !== 'spent' })),
  );
  const columns = $derived(r?.columns ?? []);
  /** The chart has a column per year. */
  const years = $derived(period === 'all');
  const key = (from: string) => from.slice(0, years ? 4 : 7);
  const chosen = $derived.by(() => {
    const i = columns.findIndex((c) => key(c.from) === period);
    return i < 0 ? null : i;
  });
  const shownParts = $derived(flowParts.filter((p) => r && p.key !== 'left' && p.key !== 'own' && r.total[p.key] !== 0));
  const most = $derived(Math.max(1, ...flowParts.map((p) => r?.total[p.key] ?? 0)));
  const share = (cents: number, of: number) => (of > 0 ? `${((cents / of) * 100).toFixed(0)}%` : '—');
</script>

<!-- "$43 less than last month": green when that is the better way, red when not. -->
{#snippet than(now: number, then: number, basis: 'month' | 'year' | 'average', format: (v: number) => string, up: boolean)}
  {@const d = now - then}
  {@const same = format(Math.abs(d)) === format(0)}
  <span class="cfp-caption"><span class:is-good={!same && d > 0 === up} class:is-bad={!same && d > 0 !== up}>
    {t(`spending.${same ? 'same' : d > 0 ? 'more' : 'less'}_${basis}`, { amount: format(Math.abs(d)) })}
  </span></span>
{/snippet}

<!-- A row of the breakdown; a result, without a bar, when it has no fill. -->
{#snippet part(name: string, cents: number, income: number, fill?: string)}
  <tr class:total={!fill}>
    <td class="nowrap">{name}</td>
    <td class="chart">{#if fill}<div class="bar" style:width="{(Math.max(0, cents) / most) * 100}%" style:background="var(--{fill})"></div>{/if}</td>
    <td class="r"><Amount {cents} whole /></td>
    <td class="r cfp-num">{share(cents, income)}</td>
  </tr>
{/snippet}

{#snippet tabs()}
  <Tabs page="cash-flow" on={view} tabs={[{ path: '', name: t('tab.overview') }, { path: 'spending', name: t('flow.spending') }, { path: 'pay', name: t('nav.pay') }]} />
{/snippet}

{#if view === 'pay'}
  <PayView {tabs} />
{:else if view === 'spending'}
  <SpendingView {tabs} />
{:else}
<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('flow.title')}</h1>
  </div>
  {#if offered.length}
      <select class="cfp-input" aria-label={t('expenses.period')} bind:value={period}>
        {#each offered as [year, list] (year)}
          <optgroup label={year}>
            <option value={year}>{t('expenses.all_of', { name: year })}</option>
            {#each list as m (m)}<option value={m}>{formatMonthYear(`${m}-01`)}</option>{/each}
          </optgroup>
        {/each}
        <option value="all">{t('expenses.all_dates')}</option>
      </select>
  {/if}
</header>
{@render tabs()}

{#if r}
  {@const compared = !r.partial}
  <div class="cfp-strip">
    <div>
      <span class="cfp-label">{t('flow.rate')}</span>
      <span class="cfp-num-xl">{percent(r.total.rate)}</span>
      <span class="cfp-caption">{formatSpan(r.from, r.to)}{r.partial ? `, ${t('flow.so_far')}` : ''}</span>
      {#if compared && r.total.rate != null}
        {#if r.previous?.rate != null}{@render than(r.total.rate, r.previous.rate, month ? 'month' : 'year', points, true)}{/if}
        {#if month && r.average?.rate != null}{@render than(r.total.rate, r.average.rate, 'average', points, true)}{/if}
      {/if}
    </div>
    {#each tiles as x (x.k)}
      <div>
        <span class="cfp-label">{t(`flow.${x.k}`)}</span>
        <span class="cfp-num-lg">{x.format(x.value(r.total))}</span>
        {#if x.k === 'invested' && r.total.employer}<span class="cfp-caption">{t('flow.from_employer', { amount: x.format(r.total.employer) })}</span>{/if}
        {#if x.k === 'invested'}<span class="cfp-caption">{t(r.total.left < 0 ? 'flow.short_amount' : 'flow.left_amount', { amount: x.format(Math.abs(r.total.left)) })}</span>{/if}
        {#if compared}
          {#if r.previous}{@render than(x.value(r.total), x.value(r.previous), month ? 'month' : 'year', x.format, x.up)}{/if}
          {#if r.average}
            {#if month}{@render than(x.value(r.total), x.value(r.average), 'average', x.format, x.up)}
            {:else}<span class="cfp-caption">{t('flow.average', { amount: x.format(x.value(r.average)) })}</span>{/if}
          {/if}
        {/if}
      </div>
    {/each}
  </div>

  <div class="pair">
    <section class="cfp-panel sheet">
      <header><h2 class="cfp-heading">{t('flow.breakdown')}</h2><span class="cfp-caption">{formatSpan(r.from, r.to)}</span></header>
      <table class="cfp-sheet">
        <tbody>
          <!-- Read as a sum: income, less what went out, could be invested; less what was, went to cash. -->
          <tr class="start"><td>{t('flow.income')}</td><td></td><td class="r"><Amount cents={r.total.income} whole /></td><td class="r cfp-num">{share(r.total.income, r.total.income)}</td></tr>
          {#if r.total.other}<tr><td class="nowrap">{t('flow.of_which_other')}</td><td></td><td class="r"><Amount cents={r.total.other} whole /></td><td></td></tr>{/if}
          {#each shownParts as p (p.key)}{@render part(`− ${t(`flow.${p.key}`)}`, r.total[p.key], r.total.income, p.fill)}{/each}
          {@render part(`= ${t('flow.available')}`, available(r.total), r.total.income)}
          {@render part(`− ${t('flow.own')}`, r.total.own, r.total.income, 'chart-invested')}
          {@render part(`= ${t(r.total.left < 0 ? 'flow.short' : 'flow.left')}`, Math.abs(r.total.left), r.total.income)}
          {#if r.total.employer}<tr><td class="nowrap">{t('flow.employer')}</td><td></td><td class="r"><Amount cents={r.total.employer} whole /></td><td></td></tr>{/if}
        </tbody>
      </table>
    </section>

    <section class="cfp-panel sheet">
      <header>
        <h2 class="cfp-heading">{t('flow.rate')}</h2>
        {#if r.average}<ul class="legend"><li><i class="avg"></i>{t('flow.average_rate')} {percent(r.average.rate)}</li></ul>{/if}
      </header>
      <FlowChart columns={columns.map((c) => c.from)} values={columns.map((c) => c.flow.rate ?? null)} colour="chart-invested" {years}
        height={230} label={t('flow.rate')} format={(v) => `${v}%`} average={r.average?.rate} {chosen} choose={(i) => (period = key(columns[i].from))} />
    </section>
  </div>

  <IncomeChart {columns} {years} {period} choose={(p) => (period = p)} />
{:else if loaded}
  <p class="cfp-caption">{t('flow.empty')}</p>
{/if}
{/if}

<style>
  .sheet { overflow: hidden; }
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: var(--space-6); }
  .legend { margin: 0; padding: 0; list-style: none; }
  .legend li { display: flex; align-items: center; gap: var(--space-2); }
  .avg { width: 16px; border-top: 2px dashed var(--ink-2); }
  .start { font-weight: 600; }
  .nowrap { white-space: nowrap; }
  .chart { width: 45%; }
  .bar { height: 14px; }
  @media (max-width: 1100px) { .pair { grid-template-columns: 1fr; } }
</style>
