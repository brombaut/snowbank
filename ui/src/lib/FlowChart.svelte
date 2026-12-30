<!-- A line by month (or year), each taking an equal width. Clicking one chooses it. -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import { formatMonth } from '../i18n';
  import Chart from './Chart.svelte';
  import { base, grid, token } from './chartStyle';

  let { columns, values, colour, years, average, format, chosen, choose, height, label }: {
    /** First day of each month or year, oldest first. */
    columns: string[];
    /** A value for each; null for none. */
    values: (number | null)[];
    /** The line's colour token. */
    colour: string;
    years: boolean;
    average?: number | null;
    format: (v: number) => string;
    /** Index of the column shown, or null. */
    chosen: number | null;
    choose: (i: number) => void;
    height: number;
    label: string;
  } = $props();

  const [LEFT, RIGHT] = [64, 16]; // px
  let width = $state(0);
  let hover = $state<number | null>(null);
  const step = $derived((width - LEFT - RIGHT) / columns.length);
  function at(e: MouseEvent) {
    const i = Math.floor((e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left - LEFT) / step);
    return i >= 0 && i < columns.length ? i : null;
  }

  function plot(): Plot.PlotOptions {
    const points = values.map((v, i) => ({ i, v }));
    const [ink, ink2, sheet] = ['ink', 'ink-2', 'sheet'].map(token);
    return {
      ...base(),
      marginLeft: LEFT,
      marginRight: RIGHT,
      marginBottom: 28,
      x: {
        type: 'linear', domain: [-0.5, columns.length - 0.5], label: null, tickSize: 0,
        ticks: columns.map((_, i) => i),
        tickFormat: (i: number) => (years ? columns[i].slice(0, 4) : formatMonth(columns[i])),
      },
      y: { ...grid(4), label: null, zero: true, nice: true, tickFormat: format },
      marks: [
        Plot.ruleY([0], { stroke: ink, strokeWidth: 2 }),
        average != null ? Plot.ruleY([average], { stroke: ink2, strokeWidth: 1.5, strokeDasharray: '6 4' }) : null,
        Plot.lineY(points, { x: 'i', y: 'v', stroke: token(colour), strokeWidth: 2.5 }),
        Plot.dot(points.filter((p) => p.v != null), { x: 'i', y: 'v', r: 4, fill: token(colour), stroke: sheet, strokeWidth: 1.5 }),
      ],
    };
  }
</script>

<!-- The columns of the sheet are the buttons for the keyboard. -->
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
