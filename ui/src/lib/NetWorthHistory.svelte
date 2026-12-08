<!-- Net worth at each month end, by account: assets stacked above zero and
     liabilities below, in each account's colour, with net worth as an ink line. -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import type { Account, HistoryPoint } from '../api';
  import { formatAxis, formatMonthYear, t } from '../i18n';
  import Chart from './Chart.svelte';
  import Swatch from './Swatch.svelte';
  import { base, grid, token } from './chartStyle';

  /** `accounts` in display order: the stack follows it, bottom up. */
  let { points, accounts }: { points: HistoryPoint[]; accounts: Account[] } = $props();

  // Only accounts with a value at some point in the range.
  const shown = $derived(accounts.filter((a) => points.some((p) => p.accounts.some((v) => v.account_id === a.id && v.value !== 0))));

  function plot(): Plot.PlotOptions {
    const date = (iso: string) => new Date(`${iso}T00:00:00Z`);
    // Every account at every month (0 when it has no balance yet), so each band is continuous.
    const rows = points.flatMap((p) =>
      shown.map((a, order) => ({
        date: date(p.to),
        id: a.id,
        order,
        v: p.accounts.find((v) => v.account_id === a.id)?.value ?? 0,
        fill: token(`account-${a.colour}`),
      })),
    );
    return {
      ...base(),
      x: { type: 'utc', label: null, tickSize: 0, ticks: 'quarter', tickFormat: (d: Date) => (d.getUTCMonth() === 0 ? String(d.getUTCFullYear()) : formatMonthYear(d.toISOString().slice(0, 10)).slice(0, 3)) },
      y: { ...grid(5), label: null, tickFormat: formatAxis, nice: true },
      marks: [
        Plot.areaY(rows, { x: 'date', y: 'v', z: 'id', order: 'order', fill: 'fill', fillOpacity: 0.85, stroke: token('sheet'), strokeWidth: 1 }),
        Plot.ruleY([0], { stroke: token('ink-3') }),
        Plot.lineY(points, { x: (p: HistoryPoint) => date(p.to), y: 'net_worth', stroke: token('ink'), strokeWidth: 2 }),
      ],
    };
  }
</script>

<section class="cfp-panel">
  <header>
    <h2 class="cfp-heading">{t('chart.over_time')}</h2>
    <span class="cfp-caption">{t('chart.over_time_caption')}</span>
  </header>
  <div class="cfp-pad">
    <Chart {plot} height={260} label={t('chart.over_time')} />
    <ul class="legend cfp-caption">
      <li><i class="line"></i>{t('chart.net_worth')}</li>
      {#each shown as a (a.id)}<li><Swatch colour={a.colour} />{a.name}</li>{/each}
    </ul>
  </div>
</section>

<style>
  .legend { display: flex; flex-wrap: wrap; gap: var(--space-2) var(--space-4); list-style: none; margin: var(--space-3) 0 0; padding: 0; }
  .legend li { display: flex; align-items: center; }
  .line { display: inline-block; width: 14px; height: 2px; background: var(--ink); margin-right: var(--space-2); }
</style>
