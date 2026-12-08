<!-- Net worth at each month end: one ink line. -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import type { HistoryPoint } from '../api';
  import { formatAxis, formatMonthYear, t } from '../i18n';
  import Chart from './Chart.svelte';
  import { base, grid, token } from './chartStyle';

  let { points }: { points: HistoryPoint[] } = $props();

  function plot(): Plot.PlotOptions {
    const rows = points.map((p) => ({ date: new Date(`${p.to}T00:00:00Z`), v: p.net_worth }));
    return {
      ...base(),
      x: { type: 'utc', label: null, tickSize: 0, ticks: 'quarter', tickFormat: (d: Date) => (d.getUTCMonth() === 0 ? String(d.getUTCFullYear()) : formatMonthYear(d.toISOString().slice(0, 10)).slice(0, 3)) },
      y: { ...grid(4), label: null, tickFormat: formatAxis, nice: true },
      marks: [
        Plot.lineY(rows, { x: 'date', y: 'v', stroke: token('ink'), strokeWidth: 2 }),
      ],
    };
  }
</script>

<section class="cfp-panel">
  <header>
    <h2 class="cfp-heading">{t('chart.over_time')}</h2>
    <span class="cfp-caption">{t('chart.over_time_caption')}</span>
  </header>
  <div class="cfp-pad"><Chart {plot} height={180} label={t('chart.over_time')} /></div>
</section>
