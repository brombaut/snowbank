<!-- Where net worth's change came from, one column per month (or per year
     over long ranges; docs/design/screens/NetWorth): stacked bars of
     investment contributions (navy), chequing, savings and cards (light
     blue), debt paid (mid blue), market growth (green), not split (band), with a ringed dot at the net change, a dashed
     line at the average change over the range and a rose line for the
     rolling 3-month (or 3-year) average, over a
     sheet of the same figures with the total in the last column. Hovering a
     column shows that column of the sheet beside it, with each part's
     colour. The chart's margins match the sheet's first and last columns so
     each bar sits over its column. -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import type { HistoryPoint } from '../api';
  import { invested, savedIn, tracksMovements } from '../data.svelte';
  import { formatAxis, t, type Key } from '../i18n';
  import Amount from './Amount.svelte';
  import Chart from './Chart.svelte';
  import { base, grid, token } from './chartStyle';

  type Column = { label: string; pts: HistoryPoint[] };
  let { columns, lead = [], unit, total }: { columns: Column[]; lead?: Column[]; unit: 'month' | 'year'; total: string } = $props();

  const LABEL = 210; // px, the sheet's first column
  const TOTAL = 110; // px, the sheet's total column
  const HEIGHT = 240;

  const cash = savedIn((k) => !tracksMovements(k) && k !== 'loan');
  const debt = savedIn((k) => k === 'loan');
  const growth = (p: HistoryPoint) => p.growth;
  const unsplit = (p: HistoryPoint) => p.unsplit;
  const change = (p: HistoryPoint) => p.change;

  const all = $derived(columns.flatMap((c) => c.pts));
  const has = (f: (p: HistoryPoint) => number) => all.some((p) => f(p) !== 0);
  const sumOf = (pts: HistoryPoint[], f: (p: HistoryPoint) => number) => pts.reduce((a, p) => a + f(p), 0);
  const active = (c: Column) => c.pts.some((p) => p.change !== 0 || p.put_in !== 0 || p.growth !== 0 || p.unsplit !== 0);

  /** Sheet rows, in order; `fill` marks a stacked part of the bar and is its colour token. */
  type Row = { key: Key; f: (p: HistoryPoint) => number; fill?: string; cls?: string; show: boolean };
  const rows = $derived(([
    { key: 'chart.saved_invested', f: invested, fill: 'chart-invested', cls: 'lead', show: true },
    { key: 'pace.of_which_employer', f: (p: HistoryPoint) => p.employer, cls: 'part', show: has((p) => p.employer) },
    { key: 'chart.saved_cash', f: cash, fill: 'chart-cash', show: true },
    { key: 'chart.saved_debt', f: debt, fill: 'chart-debt', show: has(debt) },
    { key: 'chart.put_in', f: (p: HistoryPoint) => p.put_in, cls: 'sub', show: true },
    { key: 'chart.growth', f: growth, fill: 'chart-growth', show: true },
    { key: 'chart.unsplit', f: unsplit, fill: 'band', show: has(unsplit) },
  ] as Row[]).filter((r) => r.show));
  const parts = $derived(rows.filter((r) => r.fill && has(r.f)));

  const mean = (cols: Column[]) => {
    const on = cols.filter(active);
    return on.length ? Math.round(on.reduce((a, c) => a + sumOf(c.pts, change), 0) / on.length) : null;
  };
  /** Average change per active column over the range. */
  const average = $derived(mean(columns));
  /** Average change over each column and the two before it (from `lead` at the start). */
  const rolling = $derived(columns.map((c, i) => (active(c) ? mean([...lead, ...columns].slice(Math.max(0, i + lead.length - 2), i + lead.length + 1)) : null)));
  const averageKey = $derived<Key>(unit === 'month' ? 'chart.average_month' : 'chart.average_year');
  const rollingKey = $derived<Key>(unit === 'month' ? 'chart.rolling_month' : 'chart.rolling_year');

  let hover = $state<number | null>(null);
  let plotWidth = $state(0);
  const step = $derived((plotWidth - LABEL - TOTAL) / columns.length);
  function onmove(e: PointerEvent) {
    const x = e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left;
    const i = Math.floor((x - LABEL) / step);
    hover = i >= 0 && i < columns.length && active(columns[i]) ? i : null;
  }

  function plot(): Plot.PlotOptions {
    const cols = columns.filter(active);
    const bars = cols.flatMap((c) => parts.map((s) => ({ col: c.label, key: s.key, v: sumOf(c.pts, s.f) })).filter((r) => r.v !== 0));
    const nets = cols.map((c) => ({ col: c.label, v: sumOf(c.pts, change) }));
    const fill = Object.fromEntries(parts.map((s) => [s.key, token(s.fill!)]));
    const [ink, ink2, ink3, sheet, rose] = ['ink', 'ink-2', 'ink-3', 'sheet', 'chart-rolling'].map(token);
    const rolls = columns.map((c, i) => ({ col: c.label, v: rolling[i] })).filter((r) => r.v != null);
    return {
      ...base(),
      marginLeft: LABEL,
      marginRight: TOTAL,
      marginTop: 12,
      marginBottom: 12,
      x: { domain: columns.map((c) => c.label), label: null, axis: null, padding: 0.3 },
      y: { ...grid(4), label: null, tickFormat: (v: number) => (v === 0 ? '' : formatAxis(v)), nice: true },
      marks: [
        Plot.barY(bars, Plot.stackY({ order: parts.map((s) => s.key) }, {
          x: 'col', y: 'v', z: 'key', fill: (d) => fill[d.key], stroke: (d) => (d.key === 'chart.unsplit' ? ink3 : sheet), strokeWidth: 1,
        })),
        Plot.ruleY([0], { stroke: ink, strokeWidth: 2 }),
        // Zero stands out: a 2px ink baseline and its label in ink, not the muted axis grey.
        Plot.text([0], { y: (d) => d, frameAnchor: 'left', dx: -9, textAnchor: 'end', text: () => '0', fill: ink, fontWeight: 700, fontFamily: token('font-mono'), fontSize: 11 }),
        average != null ? Plot.ruleY([average], { stroke: ink2, strokeWidth: 1.5, strokeDasharray: '6 4' }) : null,
        average != null ? Plot.text([average], { y: (d) => d, frameAnchor: 'right', dx: 8, textAnchor: 'start', text: () => t(averageKey), fill: ink2, fontFamily: token('font-sans'), fontSize: 12 }) : null,
        Plot.lineY(rolls, { x: 'col', y: 'v', stroke: rose, strokeWidth: 2, curve: 'monotone-x' }),
        Plot.dot(rolls, { x: 'col', y: 'v', r: 3, fill: rose }),
        Plot.dot(nets, { x: 'col', y: 'v', r: 5, fill: sheet, stroke: ink, strokeWidth: 2 }),
      ],
    };
  }
</script>

{#snippet swatch(fill: string | undefined)}
  {#if fill}<i class="sw" style:background="var(--{fill})" class:edge={fill === 'band'}></i>{:else}<i class="sw none"></i>{/if}
{/snippet}

<section class="cfp-panel sheet">
  <header><h2 class="cfp-heading">{t('chart.monthly')}</h2></header>
  <ul class="legend">
    {#each parts as s (s.key)}<li>{@render swatch(s.fill)}{t(s.key)}</li>{/each}
    <li><i class="dot"></i>{t('chart.change')}</li>
    <li><i class="avg"></i>{t(averageKey)}</li>
    <li><i class="roll"></i>{t(rollingKey)}</li>
  </ul>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="plot" bind:clientWidth={plotWidth} onpointermove={onmove} onpointerleave={() => (hover = null)}>
    {#if hover != null}
      {@const c = columns[hover]}
      <div class="band" style:left="{LABEL + hover * step}px" style:width="{step}px"></div>
      <div class="tip" style:left="{LABEL + (hover + 0.5) * step}px" class:flip={hover >= columns.length / 2}>
        <p class="tip-head">{c.label}</p>
        <table>
          <tbody>
            {#each rows as r (r.key)}
              <tr class={r.cls}><td>{@render swatch(r.fill)}{t(r.key)}</td><td class="r"><Amount cents={sumOf(c.pts, r.f)} whole /></td></tr>
            {/each}
            <tr class="total"><td><i class="dot"></i>{t('chart.change')}</td><td class="r"><Amount cents={sumOf(c.pts, change)} change whole /></td></tr>
            <tr class="avgrow"><td><i class="roll"></i>{t(rollingKey)}</td><td class="r"><Amount cents={rolling[hover]} change whole /></td></tr>
            <tr><td><i class="avg"></i>{t(averageKey)}</td><td class="r"><Amount cents={average} change whole /></td></tr>
          </tbody>
        </table>
      </div>
    {/if}
    <Chart {plot} height={HEIGHT} label={t('chart.monthly')} />
  </div>
  <table class="cfp-sheet cols" style="--label: {LABEL}px; --total: {TOTAL}px">
    <thead>
      <tr class="hdr">
        <th class="label"></th>
        {#each columns as c, i (c.label)}<th class="r" class:hot={hover === i}>{c.label}</th>{/each}
        <th class="r total-col">{total}</th>
      </tr>
    </thead>
    <tbody>
      {#each rows as r (r.key)}
        <tr class={r.cls}>
          <td>{@render swatch(r.fill)}{t(r.key)}</td>
          {#each columns as c, i (c.label)}<td class="r" class:hot={hover === i}>{#if active(c)}<Amount cents={sumOf(c.pts, r.f)} whole />{/if}</td>{/each}
          <td class="r total-col"><Amount cents={sumOf(all, r.f)} whole /></td>
        </tr>
      {/each}
      <tr class="total">
        <td><i class="dot"></i>{t('chart.change')}</td>
        {#each columns as c, i (c.label)}<td class="r" class:hot={hover === i}>{#if active(c)}<Amount cents={sumOf(c.pts, change)} change whole />{/if}</td>{/each}
        <td class="r total-col"><Amount cents={sumOf(all, change)} change whole /></td>
      </tr>
      <tr class="avgrow">
        <td><i class="roll"></i>{t(rollingKey)}</td>
        {#each columns as c, i (c.label)}<td class="r" class:hot={hover === i}>{#if rolling[i] != null}<Amount cents={rolling[i]} change whole />{/if}</td>{/each}
        <td class="r total-col"></td>
      </tr>
      <tr>
        <td><i class="avg"></i>{t(averageKey)}</td>
        {#each columns as c, i (c.label)}<td class="r" class:hot={hover === i}></td>{/each}
        <td class="r total-col"><Amount cents={average} change whole /></td>
      </tr>
    </tbody>
  </table>
</section>

<style>
  .legend { display: flex; flex-wrap: wrap; gap: var(--space-2) var(--space-6); margin: 0; padding: var(--space-3) var(--space-4) 0; list-style: none; font-size: 14px; color: var(--ink); }
  .legend li { display: flex; align-items: center; gap: var(--space-2); }
  .sw { display: inline-block; flex: none; width: 14px; height: 14px; border-radius: 2px; margin-right: var(--space-2); vertical-align: -2px; }
  .legend .sw { margin-right: 0; }
  .sw.edge { box-shadow: inset 0 0 0 1px var(--ink-3); }
  .sw.none { visibility: hidden; }
  .dot { display: inline-block; flex: none; width: 10px; height: 10px; border-radius: 50%; border: 2px solid var(--ink); background: var(--sheet); margin-right: var(--space-2); vertical-align: -1px; }
  .legend .dot, .legend .avg, .legend .roll { margin-right: 0; }
  .avg, .roll { display: inline-block; flex: none; width: 16px; height: 0; margin-right: var(--space-2); vertical-align: 4px; }
  .avg { border-top: 2px dashed var(--ink-2); }
  .roll { border-top: 2px solid var(--chart-rolling); }
  .tip tr.avgrow td { border-top: 1px solid var(--rule); }
  .plot { position: relative; padding-top: var(--space-3); }
  .band { position: absolute; top: 0; bottom: 0; background: var(--ice-tint); pointer-events: none; }
  .plot :global(.chart) { position: relative; }
  .tip { position: absolute; top: var(--space-3); z-index: 2; margin-left: 12px; pointer-events: none; background: var(--sheet); border: 1px solid var(--rule-strong); border-radius: var(--radius-2); box-shadow: var(--shadow-sheet); padding: var(--space-2) var(--space-3); font-size: 13px; white-space: nowrap; }
  .tip.flip { transform: translateX(calc(-100% - 24px)); }
  .tip-head { margin: 0 0 var(--space-1); font-weight: 600; }
  .tip table { border-collapse: collapse; }
  .tip td { padding: 2px 0; }
  .tip td.r { padding-left: var(--space-6); text-align: right; }
  .tip tr.lead td, .tip tr.sub td, .tip tr.total td { font-weight: 600; }
  .tip tr.sub td, .tip tr.total td { border-top: 1px solid var(--rule); }
  .tip tr.part td:first-child { padding-left: 22px; color: var(--ink-2); }
  .cols { table-layout: fixed; }
  .cols .label { width: var(--label); box-sizing: border-box; }
  .cols .total-col { width: var(--total); box-sizing: border-box; }
  .cols td, .cols th { padding-left: var(--space-2); padding-right: var(--space-2); }
  .cols td.hot, .cols th.hot { background: var(--ice-tint); }
  .cols tr.lead td { font-weight: 600; }
  .cols tr.part td:first-child { padding-left: 30px; color: var(--ink-2); }
</style>
