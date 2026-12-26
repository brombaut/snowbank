<!-- How long each round amount invested took: investments over time as a line,
     a dot where each amount was reached, the time between them underneath on
     the same scale, then a card for each. Recorded figures only, no
     projections. -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import { getMilestones, type Milestones, type Stretch } from '../api';
  import { run } from '../data.svelte';
  import { formatAxis, formatDate, formatHeadline, formatMonthYear, formatWhole, t } from '../i18n';
  import Chart from '../lib/Chart.svelte';
  import { base, grid, token } from '../lib/chartStyle';

  let loaded = $state(false);
  let m = $state.raw<Milestones | null>(null);
  run(async () => {
    m = await getMilestones();
    loaded = true;
    return false;
  });

  const [LEFT, RIGHT] = [96, 24]; // px, the chart's margins, shared with the time row
  const short = (cents: number) => `$${formatAxis(cents)}`;
  const time = (n: number) => (n < 1 ? t('milestones.short') : n === 1 ? t('milestones.month') : t('milestones.months', { n }));
  const day = (iso: string) => Date.parse(iso);

  const last = $derived(m?.reached.at(-1));
  /** Nothing to show since a milestone reached at the last check-in. */
  const since = $derived(m && (m.since.months > 0 || !last) ? m.since : null);
  const sinceTitle = $derived(!m ? '' : last ? t('milestones.since', { amount: short(last.amount) }) : t('milestones.since_start', { month: formatMonthYear(m.since.from) }));
  const stretches = $derived([
    ...(m?.reached ?? []).map((x) => ({ key: x.amount, s: x.stretch, label: time(x.stretch.months) })),
    ...(since ? [{ key: 0, s: since, label: t('milestones.so_far', { time: time(since.months) }) }] : []),
  ]);
  const [first, end] = $derived(m ? [day(m.points[0].date), day(m.points.at(-1)!.date)] : [0, 1]);
  /** How far along the chart a date is, 0 to 1. */
  const along = (iso: string) => (day(iso) - first) / Math.max(1, end - first);

  /** Growth's part of a stretch, 0 to 1; a loss or a net withdrawal shows none of its colour. */
  const growthPart = (s: Stretch) => {
    const [p, g] = [Math.max(0, s.put_in), Math.max(0, s.growth)];
    return p + g ? g / (p + g) : 0;
  };

  function plot(): Plot.PlotOptions {
    const points = m!.points.map((p) => ({ x: new Date(p.date), y: p.investments }));
    // Several can be reached in one month: the dot is the highest.
    const dots = m!.reached.map((r) => ({ x: new Date(r.stretch.to), y: r.stretch.end, amount: r.amount })).filter((d, i, all) => +d.x !== +(all[i + 1]?.x ?? 0));
    const levels = m!.reached.map((r) => r.amount);
    const [ink, ink2, sheet, ice, tint, strong] = ['ink', 'ink-2', 'sheet', 'ice', 'ice-tint', 'rule-strong'].map(token);
    return {
      ...base(),
      marginLeft: LEFT,
      marginRight: RIGHT,
      marginTop: 24,
      marginBottom: 28,
      x: { type: 'utc', domain: [new Date(first), new Date(end)], label: null, ticks: 'year', tickFormat: '%Y', tickSize: 4 },
      y: { ...grid(4), label: null, zero: true, nice: true, tickFormat: (v: number) => formatAxis(v) },
      marks: [
        Plot.areaY(points, { x: 'x', y: 'y', fill: tint }),
        Plot.ruleY(levels, { stroke: strong, strokeWidth: 1 }),
        Plot.ruleX(dots, { x: 'x', y1: 0, y2: 'y', stroke: ink2, strokeWidth: 1, strokeDasharray: '4 3' }),
        Plot.lineY(points, { x: 'x', y: 'y', stroke: ice, strokeWidth: 2.5 }),
        Plot.ruleY([0], { stroke: ink, strokeWidth: 2 }),
        Plot.dot(dots, { x: 'x', y: 'y', r: 6, fill: sheet, stroke: ink, strokeWidth: 2 }),
        Plot.text(dots, {
          x: 'x', y: 'y', dx: -12, dy: -10, textAnchor: 'end', text: (d) => short(d.amount),
          fill: ink, fontFamily: token('font-mono'), fontSize: 15, fontWeight: 600, stroke: sheet, strokeWidth: 4,
        }),
      ],
    };
  }
</script>

{#snippet card(title: string, when: string, taken: string, s: Stretch)}
  <section class="cfp-panel">
    <header><h2 class="cfp-heading">{title}</h2><span class="cfp-caption">{when}</span></header>
    <div class="cfp-pad body">
      <span class="cfp-num-xl">{taken}</span>
      <div class="bar" aria-hidden="true">
        <i style:flex-grow={1 - growthPart(s)} style:background="var(--chart-invested)"></i><i style:flex-grow={growthPart(s)} style:background="var(--chart-growth)"></i>
      </div>
      <dl>
        {#each [['put_in', 'chart-invested', s.put_in], ['growth', 'chart-growth', s.growth]] as const as [k, colour, v] (k)}
          <div>
            <dt><i class="sw" style:background="var(--{colour})"></i>{t(`milestones.${k}`)}</dt>
            <dd class="cfp-num" class:is-neg={v < 0}>{v < 0 ? `(${formatWhole(v)})` : formatWhole(v)}</dd>
          </div>
        {/each}
      </dl>
      {#if growthPart(s) > 0}<span class="cfp-caption">{t('milestones.share', { n: Math.round(growthPart(s) * 100) })}</span>{/if}
    </div>
  </section>
{/snippet}

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('milestones.title')}</h1>
  </div>
</header>

{#if m}
  {#if m.points.length > 1}
    <section class="cfp-panel chart">
      <header><h2 class="cfp-heading">{t('milestones.chart')}</h2><span class="cfp-caption">{t('milestones.now', { amount: formatHeadline(m.since.end), date: formatDate(m.since.to) })}</span></header>
      <Chart {plot} height={320} label={t('milestones.chart')} />
      <div class="times" style:padding-left="{LEFT}px" style:padding-right="{RIGHT}px">
        <span class="cfp-label">{t('milestones.time')}</span>
        <div class="track">
          {#each stretches.filter((x) => x.s.months > 0) as x (x.key)}
            <span class:now={x.key === 0} style:left="{along(x.s.from) * 100}%" style:width="{(along(x.s.to) - along(x.s.from)) * 100}%">{x.label}</span>
          {/each}
        </div>
      </div>
    </section>
  {/if}
  <div class="cards">
    {#each m.reached as r (r.amount)}
      {@render card(short(r.amount), t('milestones.reached', { month: formatMonthYear(r.stretch.to) }), time(r.stretch.months), r.stretch)}
    {/each}
    {#if since}{@render card(sinceTitle, t('milestones.now', { amount: formatHeadline(since.end), date: formatDate(since.to) }), time(since.months), since)}{/if}
  </div>
{:else if loaded}
  <p class="cfp-caption">{t('milestones.empty')}</p>
{/if}

<style>
  .chart { overflow: hidden; }
  .times { position: relative; border-top: 1px solid var(--rule); }
  .times .cfp-label { position: absolute; left: var(--space-3); top: 6px; width: 70px; }
  .track { position: relative; height: 44px; }
  .track span { position: absolute; top: 0; bottom: 0; display: flex; align-items: center; justify-content: center; overflow: hidden; border-right: 1px solid var(--rule-strong); font: 600 13px/18px var(--font-mono); text-align: center; }
  .track span:first-child { border-left: 1px solid var(--rule-strong); }
  .track .now { color: var(--ink-2); font-weight: 500; border-right: 0; }
  .cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: var(--space-6); }
  .body { display: flex; flex-direction: column; gap: var(--space-3); }
  .bar { display: flex; height: 12px; }
  .bar i { flex: 0 1 0; }
  .sw { display: inline-block; width: 14px; height: 14px; border-radius: 2px; margin-right: var(--space-2); vertical-align: -2px; }
  dl { margin: 0; }
  dl div { display: flex; justify-content: space-between; padding: var(--space-1) 0; }
  dd { margin: 0; }
</style>
