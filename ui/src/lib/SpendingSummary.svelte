<!-- What was spent in the period next to the period before and the monthly
     average, then a bar per month (or per year over all dates), fixed,
     variable and one-off, over a sheet of the same figures. Choosing a column shows its
     month or year. The chart's margin matches the sheet's first column, so
     each bar sits over its column. -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import type { Figures, Spending } from '../api';
  import { formatAxis, formatHeadline, formatMonth, formatMonthYear, formatSpan, t, type Key } from '../i18n';
  import Amount from './Amount.svelte';
  import Chart from './Chart.svelte';
  import { base, grid, token } from './chartStyle';

  let { report: r, period, choose, ranges, months = $bindable() }: {
    report: Spending;
    period: string;
    choose: (period: string) => void;
    /** Numbers of months to offer for the chart, with their names. */
    ranges: (readonly [number, Key])[];
    months: number;
  } = $props();

  const LABEL = 120; // px, the sheet's first column
  const years = $derived(period === '');
  const month = $derived(period.length === 7);
  /** Too many months for a sheet: years under the chart, and figures on hover. */
  const long = $derived(!years && r.columns.length > 12);
  const key = (from: string) => from.slice(0, years ? 4 : 7);
  const averaged = $derived(r.average_from && r.average_to ? formatSpan(r.average_from, r.average_to) : '');
  const before = $derived(r.previous_from && r.previous_to ? formatSpan(r.previous_from, r.previous_to) : '');
  const dollars = (cents: number) => (cents < 0 ? '-' : '') + formatHeadline(cents);
  const against = (f: Figures, other: number) =>
    f.amount === other ? t('spending.same') : t(f.amount > other ? 'spending.more' : 'spending.less', { amount: dollars(Math.abs(f.amount - other)) });

  /** One-off spending has its part only when there is some on the chart. */
  const parts = $derived<('fixed' | 'variable' | 'one_off')[]>(r.columns.some((c) => c.one_off) ? ['fixed', 'variable', 'one_off'] : ['fixed', 'variable']);
  const name = { fixed: 'import.fixed', variable: 'import.variable', one_off: 'spending.one_off', total: 'expenses.total' } as const;

  const any = (f: Figures) => f.amount !== 0 || !!f.average;

  let hover = $state<number | null>(null);
  let plotWidth = $state(0);
  const step = $derived((plotWidth - LABEL) / r.columns.length);
  function at(e: MouseEvent) {
    const i = Math.floor((e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left - LABEL) / step);
    return r.columns[i]?.recorded ? i : null;
  }

  function plot(): Plot.PlotOptions {
    const bars = r.columns.flatMap((c) => parts.map((part) => ({ col: c.from, part, v: c[part] }))).filter((b) => b.v !== 0);
    const [ink, ink2, sheet, fixed, variable, one_off] = ['ink', 'ink-2', 'sheet', 'chart-spent', 'chart-spent-mid', 'chart-spent-pale'].map(token);
    const fill = { fixed, variable, one_off };
    return {
      ...base(),
      marginLeft: LABEL,
      marginRight: 0,
      marginBottom: 12,
      x: { domain: r.columns.map((c) => c.from), label: null, axis: null, paddingInner: 0.3, paddingOuter: 0.15, round: false },
      y: { ...grid(4), label: null, tickFormat: (v: number) => formatAxis(v), nice: true, zero: true },
      marks: [
        Plot.barY(bars, Plot.stackY({ order: parts }, { x: 'col', y: 'v', z: 'part', fill: (d) => fill[d.part as keyof typeof fill], stroke: sheet, strokeWidth: 1 })),
        Plot.ruleY([0], { stroke: ink, strokeWidth: 2 }),
        !years && r.month_average != null ? Plot.ruleY([r.month_average], { stroke: ink2, strokeWidth: 1.5, strokeDasharray: '6 4' }) : null,
      ],
    };
  }
</script>

{#snippet versus(f: Figures, other: number)}
  <span class="cfp-num-lg" class:is-less={f.amount < other} class:is-more={f.amount > other}>{against(f, other)}</span>
{/snippet}

{#snippet than(f: Figures, other: number, basis: 'month' | 'year' | 'average')}
  {@const d = Math.round(f.amount / 100) - Math.round(other / 100)}
  <span class="cfp-caption"><span class:is-less={d < 0} class:is-more={d > 0}>
    {t(`spending.${d > 0 ? 'more' : d < 0 ? 'less' : 'same'}_${basis}`, { amount: dollars(Math.abs(d) * 100) })}
  </span></span>
{/snippet}

{#snippet part(label: string, f: Figures)}
  <div>
    <span class="cfp-label">{label}</span>
    <span class="cfp-num-lg">{dollars(f.amount)}</span>
    {#if f.previous != null}{@render than(f, f.previous, month ? 'month' : 'year')}{/if}
    {#if f.average != null}
      {#if month}{@render than(f, f.average, 'average')}
      {:else}<span class="cfp-caption">{t('spending.average_of', { amount: dollars(f.average) })}</span>{/if}
    {/if}
  </div>
{/snippet}

{#snippet leftOut()}
  {#if r.one_off || r.one_offs_left_out}<span class="cfp-caption">{t('spending.left_out')}</span>{/if}
{/snippet}

<div class="cfp-strip">
  <div>
    <span class="cfp-label">{t('spending.spent')}</span>
    <span class="cfp-num-xl">{dollars(r.spent)}</span>
    <span class="cfp-caption">{formatSpan(r.from, r.to)}</span>
    {#if r.one_off}<span class="cfp-caption">{t('spending.one_off_amount', { amount: dollars(r.one_off) })}</span>{/if}
  </div>
  {#if any(r.fixed) && any(r.variable)}
    {@render part(t('import.fixed'), r.fixed)}
    {@render part(t('import.variable'), r.variable)}
  {/if}
  {#if r.total.previous != null}
    <div>
      <span class="cfp-label">{t(month ? 'spending.compared_month' : 'spending.compared_year')}</span>
      {@render versus(r.total, r.total.previous)}
      <span class="cfp-caption">{t('spending.was', { amount: dollars(r.total.previous), period: before })}</span>
      {@render leftOut()}
    </div>
  {/if}
  {#if r.total.average != null}
    <div>
      {#if month}
        <span class="cfp-label">{t('spending.compared_average')}</span>
        {@render versus(r.total, r.total.average)}
        <span class="cfp-caption">
          {r.partial
            ? t('spending.average_days', { amount: dollars(r.total.average), day: Number(r.to.slice(8)) })
            : t('spending.average_over', { amount: dollars(r.total.average), period: averaged })}
        </span>
        {@render leftOut()}
      {:else}
        <span class="cfp-label">{t('spending.average')}</span>
        <span class="cfp-num-lg">{dollars(r.total.average)}</span>
        <span class="cfp-caption">{averaged}</span>
        {@render leftOut()}
      {/if}
    </div>
  {/if}
</div>

<section class="cfp-panel sheet">
  <header>
    <h2 class="cfp-heading">{t(years ? 'spending.yearly' : 'spending.monthly')}</h2>
    {#if month && ranges.length}
      <div class="ranges">
        {#each ranges as [n, name] (n)}
          <button class="cfp-btn" class:on={months === n} type="button" aria-pressed={months === n} onclick={() => (months = n)}>{t(name)}</button>
        {/each}
      </div>
    {/if}
    <ul class="legend">
      {#each parts as k (k)}<li><i class="sw {k}"></i>{t(name[k])}</li>{/each}
      {#if !years && r.month_average != null}<li><i class="avg"></i>{t('spending.average')}</li>{/if}
    </ul>
  </header>
  <!-- The sheet's column heads are the buttons for the keyboard. -->
  <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
  <div class="plot" class:hand={hover != null} bind:clientWidth={plotWidth}
    onpointermove={(e) => (hover = at(e))} onpointerleave={() => (hover = null)}
    onclick={(e) => { const i = at(e); if (i != null) choose(key(r.columns[i].from)); }}>
    {#each r.columns as c, i (c.from)}
      {#if hover === i || key(c.from) === period}<div class="band" style:left="{LABEL + i * step}px" style:width="{step}px"></div>{/if}
    {/each}
    {#if long && hover != null}
      {@const c = r.columns[hover]}
      <div class="tip" style:left="{LABEL + (hover + 0.5) * step}px" class:flip={hover >= r.columns.length / 2}>
        <p>{formatMonthYear(c.from)}</p>
        <table>
          <tbody>
            {#each [...parts, 'total'] as const as k (k)}
              <tr class={k}>
                <td><i class="sw {k}"></i>{t(name[k])}</td>
                <td class="r"><Amount cents={c[k]} whole /></td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
    <Chart {plot} height={220} label={t(years ? 'spending.yearly' : 'spending.monthly')} />
    {#if long}
      <div class="years">
        {#each r.columns as c, i (c.from)}
          {#if c.from.slice(5, 7) === '01' || (i === 0 && Number(c.from.slice(5, 7)) < 12)}
            <span style:left="{LABEL + i * step}px">{c.from.slice(0, 4)}</span>
          {/if}
        {/each}
      </div>
    {/if}
  </div>
  {#if !long}
  <table class="cfp-sheet cols" style="--label: {LABEL}px">
    <thead>
      <tr class="hdr">
        <th class="label"></th>
        {#each r.columns as c, i (c.from)}
          <th class="r" class:hot={hover === i || key(c.from) === period}>
            {#if c.recorded}
              <button type="button" aria-pressed={key(c.from) === period} onclick={() => choose(key(c.from))}>
                {years ? c.from.slice(0, 4) : formatMonth(c.from)}
                {#if !years}<span>{i === 0 || c.from.slice(5, 7) === '01' ? c.from.slice(0, 4) : ''}</span>{/if}
              </button>
            {:else}{formatMonth(c.from)}{/if}
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each [...parts, 'total'] as const as k (k)}
        <tr class={k === 'total' ? 'total' : ''}>
          <td>{t(name[k])}</td>
          {#each r.columns as c, i (c.from)}
            <td class="r" class:hot={hover === i || key(c.from) === period}>{#if c.recorded}<Amount cents={c[k]} whole />{/if}</td>
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
  {/if}
</section>

<style>
  .sheet { overflow: hidden; }
  .legend { display: flex; flex-wrap: wrap; gap: var(--space-1) var(--space-6); margin: 0; padding: 0; list-style: none; }
  .legend li { display: flex; align-items: center; gap: var(--space-2); }
  .sw { width: 14px; height: 14px; border-radius: 2px; }
  .sw.fixed { background: var(--chart-spent); }
  .sw.variable { background: var(--chart-spent-mid); }
  .sw.one_off { background: var(--chart-spent-pale); }
  .avg { width: 16px; border-top: 2px dashed var(--ink-2); }
  .ranges { display: flex; margin-left: auto; margin-right: var(--space-6); }
  .ranges .cfp-btn { height: 26px; padding: 0 var(--space-3); font-size: 12px; }
  .ranges .cfp-btn + .cfp-btn { border-left: 0; }
  .ranges .on { background: var(--ice-tint); color: var(--ice); }
  .years { position: relative; height: 28px; border-top: 1px solid var(--rule); }
  .years span { position: absolute; top: 0; bottom: 0; padding: 6px var(--space-2); border-left: 1px solid var(--rule-strong); font: 600 11px/16px var(--font-sans); color: var(--ink-3); }
  .tip { position: absolute; top: var(--space-3); z-index: 2; margin-left: 12px; pointer-events: none; background: var(--sheet); border: 1px solid var(--rule-strong); border-radius: var(--radius-2); box-shadow: var(--shadow-sheet); padding: var(--space-2) var(--space-3); font-size: 13px; white-space: nowrap; }
  .tip.flip { transform: translateX(calc(-100% - 24px)); }
  .tip p { margin: 0 0 var(--space-1); font-weight: 600; }
  .tip table { border-collapse: collapse; }
  .tip td { padding: 2px 0; }
  .tip td.r { padding-left: var(--space-6); text-align: right; }
  .tip .sw { display: inline-block; margin-right: var(--space-2); vertical-align: -2px; }
  .tip tr.total td { border-top: 1px solid var(--rule); font-weight: 600; }
  .plot { position: relative; padding-top: var(--space-3); }
  .hand { cursor: pointer; }
  .band { position: absolute; top: 0; bottom: 0; background: var(--ice-tint); pointer-events: none; }
  .plot :global(.chart) { position: relative; }
  .cols { table-layout: fixed; }
  .cols .label { width: var(--label); box-sizing: border-box; }
  .cols td, .cols th { padding-left: var(--space-2); padding-right: var(--space-2); }
  .cols .hot { background: var(--ice-tint); }
  .cols th { vertical-align: top; }
  .cols th button { all: unset; cursor: pointer; }
  .cols th button:hover { color: var(--ice); }
  .cols th button:focus-visible { outline: 2px solid var(--ice); outline-offset: 2px; }
  .cols th span { display: block; font-weight: 400; letter-spacing: 0; }
</style>
