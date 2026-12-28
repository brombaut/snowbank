<!-- Lines by month, each month taking an equal width. Two lines are shaded
     between: in the first's colour where it is above, in the second's where it
     is below. Clicking a month chooses it. -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import { formatMonth } from '../i18n';
  import Chart from './Chart.svelte';
  import { base, grid, token } from './chartStyle';

  let { months, lines, average, format, chosen, choose, height, label }: {
    /** First day of each month, oldest first. */
    months: string[];
    /** A value per month (null for none) and its colour token. */
    lines: { values: (number | null)[]; colour: string }[];
    average?: number | null;
    format: (v: number) => string;
    /** Index of the month shown, or null. */
    chosen: number | null;
    choose: (i: number) => void;
    height: number;
    label: string;
  } = $props();

  const [LEFT, RIGHT] = [64, 16]; // px
  let width = $state(0);
  let hover = $state<number | null>(null);
  const step = $derived((width - LEFT - RIGHT) / months.length);
  function at(e: MouseEvent) {
    const i = Math.floor((e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left - LEFT) / step);
    return i >= 0 && i < months.length ? i : null;
  }

  function plot(): Plot.PlotOptions {
    const rows = months.map((_, i) => ({ i, a: lines[0].values[i], b: lines[1]?.values[i] ?? null }));
    const both = rows.filter((r) => r.a != null && r.b != null);
    const long = months.length > 12;
    const [ink, ink2, sheet] = ['ink', 'ink-2', 'sheet'].map(token);
    return {
      ...base(),
      marginLeft: LEFT,
      marginRight: RIGHT,
      marginBottom: 28,
      x: {
        type: 'linear', domain: [-0.5, months.length - 0.5], label: null, tickSize: 0,
        ticks: months.map((_, i) => i).filter((i) => !long || months[i].slice(5, 7) === '01' || (i === 0 && Number(months[i].slice(5, 7)) < 11)),
        tickFormat: (i: number) => (long ? months[i].slice(0, 4) : formatMonth(months[i])),
      },
      y: { ...grid(4), label: null, zero: true, nice: true, tickFormat: format },
      marks: [
        lines.length === 2
          ? Plot.differenceY(both, { x: 'i', y1: 'b', y2: 'a', positiveFill: token(lines[0].colour), negativeFill: token(lines[1].colour), fillOpacity: 0.16, stroke: 'none' })
          : null,
        Plot.ruleY([0], { stroke: ink, strokeWidth: 2 }),
        average != null ? Plot.ruleY([average], { stroke: ink2, strokeWidth: 1.5, strokeDasharray: '6 4' }) : null,
        ...lines.flatMap((l) => {
          const points = l.values.map((v, i) => ({ i, v }));
          return [
            Plot.lineY(points, { x: 'i', y: 'v', stroke: token(l.colour), strokeWidth: 2.5 }),
            Plot.dot(points.filter((p) => p.v != null), { x: 'i', y: 'v', r: long ? 2.5 : 4, fill: token(l.colour), stroke: sheet, strokeWidth: 1.5 }),
          ];
        }),
      ],
    };
  }
</script>

<!-- The months in the sheet are the buttons for the keyboard. -->
<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
<div class="plot" bind:clientWidth={width} onpointermove={(e) => (hover = at(e))} onpointerleave={() => (hover = null)}
  onclick={(e) => { const i = at(e); if (i != null) choose(i); }}>
  {#each new Set([chosen, hover]) as i (i)}
    {#if i != null}<div class="band" style:left="{LEFT + i * step}px" style:width="{step}px"></div>{/if}
  {/each}
  <Chart {plot} {height} {label} />
</div>

<style>
  .plot { position: relative; padding-top: var(--space-3); cursor: pointer; }
  .band { position: absolute; top: 0; bottom: 0; background: var(--ice-tint); pointer-events: none; }
  .plot :global(.chart) { position: relative; }
</style>
