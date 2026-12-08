<!-- Where each month's change came from, over the calendar year
     (docs/design/screens/NetWorth): money put in (solid ice), market growth
     (ice outline), market loss (debit), change not split (band). -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import type { HistoryPoint } from '../api';
  import { formatAxis, formatMonth, t } from '../i18n';
  import Chart from './Chart.svelte';
  import { base, grid, token } from './chartStyle';

  let { points, year }: { points: HistoryPoint[]; year: number } = $props();

  const months = Array.from({ length: 12 }, (_, i) => formatMonth(`${year}-${String(i + 1).padStart(2, '0')}-01`));
  const hasLoss = $derived(points.some((p) => p.growth < 0));
  const hasUnsplit = $derived(points.some((p) => p.unsplit !== 0));

  function plot(): Plot.PlotOptions {
    const [ice, sheet, debit, debitTint, band, ink3] = ['ice', 'sheet', 'debit', 'debit-tint', 'band', 'ink-3'].map(token);
    const style = {
      put_in: { fill: ice, stroke: ice },
      growth: { fill: sheet, stroke: ice },
      loss: { fill: debitTint, stroke: debit },
      unsplit: { fill: band, stroke: ink3 },
    };
    const rows = points.flatMap((p) => {
      const month = formatMonth(p.to);
      return [
        { month, kind: 'put_in' as const, v: p.put_in },
        { month, kind: p.growth < 0 ? ('loss' as const) : ('growth' as const), v: p.growth },
        { month, kind: 'unsplit' as const, v: p.unsplit },
      ].filter((r) => r.v !== 0);
    });
    return {
      ...base(),
      x: { domain: months, label: null, tickSize: 0, padding: 0.4 },
      y: { ...grid(4), label: null, tickFormat: formatAxis, nice: true },
      marks: [
        Plot.barY(rows, {
          x: 'month',
          y: 'v',
          fill: (d) => style[d.kind as keyof typeof style].fill,
          stroke: (d) => style[d.kind as keyof typeof style].stroke,
          strokeWidth: 1,
          inset: 0.5,
        }),
        Plot.ruleY([0], { stroke: token('ink') }),
      ],
    };
  }
</script>

<section class="cfp-panel">
  <header>
    <h2 class="cfp-heading">{t('chart.monthly')} · {year}</h2>
    <span class="cfp-caption legend">
      <span><i class="sw put"></i> {t('chart.put_in')}</span>
      <span><i class="sw growth"></i> {t('chart.growth')}</span>
      {#if hasLoss}<span><i class="sw loss"></i> {t('chart.loss')}</span>{/if}
      {#if hasUnsplit}<span><i class="sw unsplit"></i> {t('chart.unsplit')}</span>{/if}
    </span>
  </header>
  <div class="cfp-pad"><Chart {plot} height={220} label={`${t('chart.monthly')} · ${year}`} /></div>
</section>

<style>
  .legend { display: flex; gap: var(--space-4); }
  .sw { display: inline-block; width: 10px; height: 10px; vertical-align: -1px; border: 1px solid; }
  .put { background: var(--ice); border-color: var(--ice); }
  .growth { background: var(--sheet); border-color: var(--ice); }
  .loss { background: var(--debit-tint); border-color: var(--debit); }
  .unsplit { background: var(--band); border-color: var(--ink-3); }
</style>
