<!-- What was spent in the period next to the period before and the monthly
     average, then a bar per month (or per year over all dates), fixed and
     variable, over a sheet of the same figures. Choosing a column shows its
     month or year. The chart's margin matches the sheet's first column, so
     each bar sits over its column. -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import type { Figures, Spending } from '../api';
  import { formatAxis, formatHeadline, formatMonth, formatSpan, t } from '../i18n';
  import Amount from './Amount.svelte';
  import Chart from './Chart.svelte';
  import { base, grid, token } from './chartStyle';

  let { report: r, period, choose }: { report: Spending; period: string; choose: (period: string) => void } = $props();

  const LABEL = 120; // px, the sheet's first column
  const years = $derived(period === '');
  const key = (from: string) => from.slice(0, years ? 4 : 7);
  const averaged = $derived(r.average_from && r.average_to ? formatSpan(r.average_from, r.average_to) : '');
  const before = $derived(r.previous_from && r.previous_to ? formatSpan(r.previous_from, r.previous_to) : '');
  const dollars = (cents: number) => (cents < 0 ? '-' : '') + formatHeadline(cents);
  const against = (f: Figures, other: number) =>
    f.amount === other ? t('spending.same') : t(f.amount > other ? 'spending.more' : 'spending.less', { amount: dollars(Math.abs(f.amount - other)) });

  const any = (f: Figures) => f.amount !== 0 || !!f.average;

  let hover = $state<number | null>(null);
  let plotWidth = $state(0);
  const step = $derived((plotWidth - LABEL) / r.columns.length);
  function at(e: MouseEvent) {
    const i = Math.floor((e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left - LABEL) / step);
    return r.columns[i]?.recorded ? i : null;
  }

  function plot(): Plot.PlotOptions {
    const bars = r.columns.flatMap((c) => [{ col: c.from, part: 'fixed', v: c.fixed }, { col: c.from, part: 'variable', v: c.variable }]).filter((b) => b.v !== 0);
    const [ink, ink2, sheet, fixed, variable] = ['ink', 'ink-2', 'sheet', 'ice', 'ice-mid'].map(token);
    return {
      ...base(),
      marginLeft: LABEL,
      marginRight: 0,
      marginBottom: 12,
      x: { domain: r.columns.map((c) => c.from), label: null, axis: null, paddingInner: 0.3, paddingOuter: 0.15, round: false },
      y: { ...grid(4), label: null, tickFormat: (v: number) => formatAxis(v), nice: true, zero: true },
      marks: [
        Plot.barY(bars, Plot.stackY({ order: ['fixed', 'variable'] }, { x: 'col', y: 'v', z: 'part', fill: (d) => (d.part === 'fixed' ? fixed : variable), stroke: sheet, strokeWidth: 1 })),
        Plot.ruleY([0], { stroke: ink, strokeWidth: 2 }),
        !years && r.total.average != null ? Plot.ruleY([r.total.average], { stroke: ink2, strokeWidth: 1.5, strokeDasharray: '6 4' }) : null,
      ],
    };
  }
</script>

{#snippet part(label: string, f: Figures)}
  <div>
    <span class="cfp-label">{label}</span>
    <span class="cfp-num-lg">{dollars(f.amount)}</span>
    {#if f.average != null}<span class="cfp-caption">{t('spending.average_of', { amount: dollars(f.average) })}</span>{/if}
  </div>
{/snippet}

<div class="cfp-strip">
  <div>
    <span class="cfp-label">{t('spending.spent')}</span>
    <span class="cfp-num-xl">{dollars(r.total.amount)}</span>
    <span class="cfp-caption">{formatSpan(r.from, r.to)}</span>
  </div>
  {#if r.total.previous != null}
    <div>
      <span class="cfp-label">{t('spending.compared', { period: before })}</span>
      <span class="cfp-num-lg">{against(r.total, r.total.previous)}</span>
      <span class="cfp-caption">{t('spending.was', { amount: dollars(r.total.previous) })}</span>
    </div>
  {/if}
  {#if r.total.average != null}
    <div>
      {#if period.length === 7}
        <span class="cfp-label">{t('spending.compared_average')}</span>
        <span class="cfp-num-lg">{against(r.total, r.total.average)}</span>
        <span class="cfp-caption">
          {r.partial
            ? t('spending.average_days', { amount: dollars(r.total.average), day: Number(r.to.slice(8)) })
            : t('spending.average_over', { amount: dollars(r.total.average), period: averaged })}
        </span>
      {:else}
        <span class="cfp-label">{t('spending.average')}</span>
        <span class="cfp-num-lg">{dollars(r.total.average)}</span>
        <span class="cfp-caption">{averaged}</span>
      {/if}
    </div>
  {/if}
  {#if any(r.fixed) && any(r.variable)}
    {@render part(t('import.fixed'), r.fixed)}
    {@render part(t('import.variable'), r.variable)}
  {/if}
</div>

<section class="cfp-panel sheet">
  <header>
    <h2 class="cfp-heading">{t(years ? 'spending.yearly' : 'spending.monthly')}</h2>
    <ul class="legend">
      <li><i class="sw fixed"></i>{t('import.fixed')}</li>
      <li><i class="sw variable"></i>{t('import.variable')}</li>
      {#if !years && r.total.average != null}<li><i class="avg"></i>{t(r.partial && period.length === 7 ? 'spending.average_so_far' : 'spending.average')}</li>{/if}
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
    <Chart {plot} height={220} label={t(years ? 'spending.yearly' : 'spending.monthly')} />
  </div>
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
      {#each ['fixed', 'variable', 'total'] as const as k (k)}
        <tr class={k === 'total' ? 'total' : ''}>
          <td>{t(k === 'total' ? 'expenses.total' : `import.${k}`)}</td>
          {#each r.columns as c, i (c.from)}
            <td class="r" class:hot={hover === i || key(c.from) === period}>{#if c.recorded}<Amount cents={c[k]} whole />{/if}</td>
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
</section>

<style>
  .sheet { overflow: hidden; }
  .legend { display: flex; flex-wrap: wrap; gap: var(--space-1) var(--space-6); margin: 0; padding: 0; list-style: none; }
  .legend li { display: flex; align-items: center; gap: var(--space-2); }
  .sw { width: 14px; height: 14px; border-radius: 2px; }
  .fixed { background: var(--ice); }
  .variable { background: var(--ice-mid); }
  .avg { width: 16px; border-top: 2px dashed var(--ink-2); }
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
