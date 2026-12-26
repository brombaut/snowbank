<!-- A year's pay next to the same days of the year before, then where gross pay
     went: a bar per month (or per year over all years) over a sheet of the same
     figures. The chart's margin matches the sheet's first column, so each bar
     sits over its column. -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import type { PayReport } from '../api';
  import { formatAxis, formatHeadline, formatMonth, formatSpan, t } from '../i18n';
  import Amount from './Amount.svelte';
  import Chart from './Chart.svelte';
  import { base, grid, token } from './chartStyle';

  let { report: r, years }: { report: PayReport; years: boolean } = $props();

  const LABEL = 120; // px, the sheet's first column
  const parts = ['take_home', 'taxes', 'deductions'] as const;
  const colours = { take_home: 'chart-pay', taxes: 'chart-pay-mid', deductions: 'chart-pay-pale' };
  const before = $derived(r.previous_from && r.previous_to ? formatSpan(r.previous_from, r.previous_to) : '');
  const dollars = (cents: number) => (cents < 0 ? '-' : '') + formatHeadline(cents);
  const percent = (v: number | null | undefined) => (v == null ? '—' : `${v.toFixed(1)}%`);
  const points = (v: number) => t('pay.points', { n: v.toFixed(1) });
  /** "$375 less than Jan – Nov 2025" */
  function against(now: number, then: number, format: (v: number) => string) {
    const amount = format(Math.abs(now - then));
    return t(amount === format(0) ? 'pay.same' : now > then ? 'pay.more' : 'pay.less', { amount, period: before });
  }
  const title = $derived(t(years ? 'pay.yearly' : 'pay.monthly'));

  function plot(): Plot.PlotOptions {
    const bars = r.columns.flatMap((c) => parts.map((part) => ({ col: c.from, part, v: c.split[part] }))).filter((b) => b.v !== 0);
    const [ink, sheet] = ['ink', 'sheet'].map(token);
    return {
      ...base(),
      marginLeft: LABEL,
      marginRight: 0,
      marginBottom: 12,
      x: { domain: r.columns.map((c) => c.from), label: null, axis: null, paddingInner: 0.3, paddingOuter: 0.15, round: false },
      y: { ...grid(4), label: null, tickFormat: (v: number) => formatAxis(v), nice: true, zero: true },
      marks: [
        Plot.barY(bars, Plot.stackY({ order: [...parts] }, { x: 'col', y: 'v', z: 'part', fill: (d) => token(colours[d.part as keyof typeof colours]), stroke: sheet, strokeWidth: 1 })),
        Plot.ruleY([0], { stroke: ink, strokeWidth: 2 }),
      ],
    };
  }
</script>

<div class="cfp-strip">
  <div>
    <span class="cfp-label">{t('pay.gross')}</span>
    <span class="cfp-num-xl">{dollars(r.total.gross)}</span>
    <span class="cfp-caption">{formatSpan(r.from, r.to)}</span>
    {#if r.previous}<span class="cfp-caption">{against(r.total.gross, r.previous.gross, dollars)}</span>{/if}
  </div>
  {#each ['take_home', 'taxes'] as const as k (k)}
    <div>
      <span class="cfp-label">{t(`pay.${k}`)}</span>
      <span class="cfp-num-lg">{dollars(r.total[k])}</span>
      {#if r.previous}<span class="cfp-caption">{against(r.total[k], r.previous[k], dollars)}</span>{/if}
    </div>
  {/each}
  <div>
    <span class="cfp-label">{t('pay.kept')}</span>
    <span class="cfp-num-lg">{percent(r.total.kept)}</span>
    {#if r.previous?.kept != null && r.total.kept != null}<span class="cfp-caption">{against(r.total.kept, r.previous.kept, points)}</span>{/if}
  </div>
</div>

<section class="cfp-panel sheet">
  <header>
    <h2 class="cfp-heading">{title}</h2>
    <ul class="legend">
      {#each parts as p (p)}<li><i class="sw" style:background="var(--{colours[p]})"></i>{t(`pay.${p}`)}</li>{/each}
    </ul>
  </header>
  <div class="scroll"><div class:months={!years}>
  <div class="plot"><Chart {plot} height={220} label={title} /></div>
  <table class="cfp-sheet cols" style="--label: {LABEL}px">
    <thead>
      <tr class="hdr">
        <th class="label"></th>
        {#each r.columns as c, i (c.from)}
          <th class="r">
            {years ? c.from.slice(0, 4) : formatMonth(c.from)}
            {#if !years && i === 0}<span>{c.from.slice(0, 4)}</span>{/if}
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each [...parts, 'gross'] as const as k (k)}
        <tr class={k === 'gross' ? 'total' : ''}>
          <td>{t(`pay.${k}`)}</td>
          {#each r.columns as c (c.from)}<td class="r">{#if c.recorded}<Amount cents={c.split[k]} whole />{/if}</td>{/each}
        </tr>
      {/each}
      <tr>
        <td>{t('pay.kept')}</td>
        {#each r.columns as c (c.from)}<td class="r cfp-num">{c.recorded ? percent(c.split.kept) : ''}</td>{/each}
      </tr>
    </tbody>
  </table>
  </div></div>
</section>

<style>
  .sheet { overflow: hidden; }
  .legend { display: flex; flex-wrap: wrap; gap: var(--space-1) var(--space-6); margin: 0; padding: 0; list-style: none; }
  .legend li { display: flex; align-items: center; gap: var(--space-2); }
  .sw { width: 14px; height: 14px; border-radius: 2px; }
  .scroll { overflow-x: auto; }
  .months { min-width: 880px; }
  .plot { padding-top: var(--space-3); }
  .cols { table-layout: fixed; }
  .cols .label { width: var(--label); box-sizing: border-box; }
  .cols td, .cols th { padding-left: var(--space-2); padding-right: var(--space-2); }
  .cols th { vertical-align: top; }
  .cols th span { display: block; font-weight: 400; letter-spacing: 0; }
</style>
