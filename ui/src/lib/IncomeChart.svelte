<!-- Where income went: a stacked bar per month (or per year over all dates)
     over a sheet of the same figures. A line across each bar marks the income:
     the bar ends at it, or passes it when more went out than came in. The chart's margin matches the sheet's first
     column, so each bar sits over its column. Clicking a column chooses it. -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import type { FlowMonth } from '../api';
  import { formatAxis, formatMonth, t } from '../i18n';
  import Amount from './Amount.svelte';
  import Chart from './Chart.svelte';
  import { base, grid, token } from './chartStyle';
  import { available, flowParts } from './flowParts';

  let { columns, years, period, choose }: { columns: FlowMonth[]; years: boolean; period: string; choose: (period: string) => void } = $props();

  const LABEL = 200; // px, the sheet's first column
  const key = (from: string) => from.slice(0, years ? 4 : 7);
  const parts = $derived(flowParts.filter((p) => columns.some((c) => c.flow[p.key] !== 0)));
  const employer = $derived(columns.some((c) => c.flow.employer !== 0));
  const title = $derived(t(years ? 'flow.yearly' : 'flow.monthly'));

  let hover = $state<number | null>(null);
  let width = $state(0);
  const step = $derived((width - LABEL) / columns.length);
  function at(e: MouseEvent) {
    const i = Math.floor((e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left - LABEL) / step);
    return i >= 0 && i < columns.length ? i : null;
  }

  function plot(): Plot.PlotOptions {
    const bars = columns.flatMap((c) => parts.map((p) => ({ col: c.from, key: p.key as string, v: c.flow[p.key] }))).filter((b) => (b.key === 'left' ? b.v > 0 : b.v !== 0));
    const fill = Object.fromEntries(parts.map((p) => [p.key, token(p.fill)]));
    const [ink, sheet] = ['ink', 'sheet'].map(token);
    return {
      ...base(),
      marginLeft: LABEL,
      marginRight: 0,
      marginBottom: 12,
      x: { domain: columns.map((c) => c.from), label: null, axis: null, paddingInner: 0.3, paddingOuter: 0.15, round: false },
      y: { ...grid(5), label: null, tickFormat: (v: number) => formatAxis(v), nice: true, zero: true },
      marks: [
        Plot.barY(bars, Plot.stackY({ order: parts.map((p) => p.key) }, { x: 'col', y: 'v', z: 'key', fill: (d) => fill[d.key], stroke: sheet, strokeWidth: 1 })),
        Plot.ruleY([0], { stroke: ink, strokeWidth: 2 }),
        ...[{ stroke: sheet, strokeWidth: 6 }, { stroke: ink, strokeWidth: 3 }].map((line) =>
          Plot.tickY(columns, { x: 'from', y: (c: FlowMonth) => c.flow.income, inset: -6, ...line })),
      ],
    };
  }
</script>

<section class="cfp-panel sheet">
  <header>
    <h2 class="cfp-heading">{title}</h2>
    <ul class="legend">
      {#each parts as p (p.key)}<li><i class="sw" style:background="var(--{p.fill})"></i>{t(`flow.${p.key}`)}</li>{/each}
      <li><i class="line"></i>{t('flow.income')}</li>
    </ul>
  </header>
  <div class="scroll"><div class:wide={columns.length > 6}>
    <!-- The sheet's column heads are the buttons for the keyboard. -->
    <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
    <div class="plot" bind:clientWidth={width} onpointermove={(e) => (hover = at(e))} onpointerleave={() => (hover = null)}
      onclick={(e) => { const i = at(e); if (i != null) choose(key(columns[i].from)); }}>
      {#each columns as c, i (c.from)}
        {#if hover === i || key(c.from) === period}<div class="band" style:left="{LABEL + i * step}px" style:width="{step}px"></div>{/if}
      {/each}
      <Chart {plot} height={280} label={title} />
    </div>
    <table class="cfp-sheet cols" style="--label: {LABEL}px">
      <thead>
        <tr class="hdr">
          <th class="label"></th>
          {#each columns as c, i (c.from)}
            <th class="r" class:hot={hover === i || key(c.from) === period}>
              <button type="button" aria-pressed={key(c.from) === period} onclick={() => choose(key(c.from))}>
                {years ? c.from.slice(0, 4) : formatMonth(c.from)}
                {#if c.partial}<span>{t('flow.so_far')}</span>
                {:else if !years}<span>{i === 0 || c.from.slice(5, 7) === '01' ? c.from.slice(0, 4) : ''}</span>{/if}
              </button>
            </th>
          {/each}
        </tr>
      </thead>
      <tbody>
        <!-- Read as a sum: income, less what went out, could be invested; less what was, went to cash. -->
        {@render row(t('flow.income'), (c) => c.flow.income, 'start')}
        {#each parts.filter((p) => p.key !== 'left' && p.key !== 'own') as p (p.key)}{@render row(`− ${t(`flow.${p.key}`)}`, (c) => c.flow[p.key])}{/each}
        {@render row(`= ${t('flow.available')}`, (c) => available(c.flow), 'total')}
        {@render row(`− ${t('flow.own')}`, (c) => c.flow.own)}
        {@render row(`= ${t('flow.left_or_short')}`, (c) => c.flow.left, 'total', (c) => available(c.flow) >= 0)}
        {#if employer}{@render row(t('flow.employer'), (c) => c.flow.employer)}{/if}
        <tr>
          <td>{t('flow.rate')}</td>
          {#each columns as c, i (c.from)}<td class="r cfp-num" class:hot={hover === i || key(c.from) === period}>{c.flow.rate == null ? '—' : `${c.flow.rate.toFixed(1)}%`}</td>{/each}
        </tr>
      </tbody>
    </table>
  </div></div>
</section>

{#snippet row(name: string, f: (c: FlowMonth) => number, cls = '', plain: (c: FlowMonth) => boolean = () => false)}
  <tr class={cls}>
    <td>{name}</td>
    {#each columns as c, i (c.from)}<td class="r" class:hot={hover === i || key(c.from) === period}><Amount cents={f(c)} whole plain={plain(c)} /></td>{/each}
  </tr>
{/snippet}

<style>
  .sheet { overflow: hidden; }
  .legend { display: flex; flex-wrap: wrap; gap: var(--space-1) var(--space-6); margin: 0; padding: 0; list-style: none; }
  .legend li { display: flex; align-items: center; gap: var(--space-2); }
  .sw { width: 14px; height: 14px; border-radius: 2px; }
  .line { width: 18px; border-top: 3px solid var(--ink); }
  .scroll { overflow-x: auto; }
  .wide { min-width: 960px; }
  .plot { position: relative; padding-top: var(--space-3); cursor: pointer; }
  .band { position: absolute; top: 0; bottom: 0; background: var(--ice-tint); pointer-events: none; }
  .plot :global(.chart) { position: relative; }
  .start { font-weight: 600; }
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
