<!-- Each account's value at every month end in the range, stacked: assets
     above zero and liabilities below, in each account's colour, with net
     worth as an ink line. Bands tall enough are named at their right end;
     the sheet under the chart keys the rest by swatch. Hovering shows a rule
     at the nearest month end and a box with each account's value there
     (docs/design/screens/NetWorth). -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import type { Account, HistoryPoint } from '../api';
  import { formatAxis, formatMonth, formatMonthYear, t } from '../i18n';
  import Amount from './Amount.svelte';
  import Chart from './Chart.svelte';
  import Swatch from './Swatch.svelte';
  import { base, token } from './chartStyle';

  /** `accounts` in display order: the stack follows it, bottom up. */
  let { points, accounts }: { points: HistoryPoint[]; accounts: Account[] } = $props();

  const LEFT = 56;
  const RIGHT = 180;
  const TOP = 16;
  const BOTTOM = 28;
  const HEIGHT = 320;
  const GAP = 16;

  const valueOf = (p: HistoryPoint, id: number) => p.accounts.find((v) => v.account_id === id)?.value ?? 0;
  const debt = (a: Account) => a.kind === 'loan' || a.kind === 'credit_card';
  // Only accounts with a value at some point in the range.
  const shown = $derived(accounts.filter((a) => points.some((p) => valueOf(p, a.id) !== 0)));
  // Top down as stacked: assets, then liabilities below zero.
  const listed = $derived([...shown.filter((a) => !debt(a)).toReversed(), ...shown.filter(debt)]);
  const date = (iso: string) => new Date(`${iso}T00:00:00Z`);
  const long = $derived(points.length > 37);

  /** The y domain: rounded up to a tick at the top, just below the lowest debt at the bottom. */
  const scale = $derived.by(() => {
    const sums = points.map((p) => shown.reduce((s, a) => { const v = valueOf(p, a.id); return v > 0 ? [s[0] + v, s[1]] : [s[0], s[1] + v]; }, [0, 0]));
    const hi = Math.max(1, ...sums.map((s) => s[0]), ...points.map((p) => p.net_worth));
    const lo = Math.min(0, ...sums.map((s) => s[1]), ...points.map((p) => p.net_worth));
    const raw = (hi - lo) / 4;
    const mag = 10 ** Math.floor(Math.log10(raw));
    const step = [1, 2, 2.5, 5, 10].map((m) => m * mag).find((s) => s >= raw)!;
    const top = Math.ceil(hi / step) * step;
    const bottom = lo < 0 ? lo - (top - lo) * 0.04 : 0;
    const ticks = Array.from({ length: Math.floor(top / step) - Math.ceil(bottom / step) + 1 }, (_, i) => (Math.ceil(bottom / step) + i) * step);
    return { top, bottom, ticks };
  });
  const yOf = (v: number) => TOP + ((scale.top - v) / (scale.top - scale.bottom)) * (HEIGHT - TOP - BOTTOM);

  let width = $state(0);
  const xOf = (i: number) => {
    const [a, b] = [date(points[0].to).getTime(), date(points.at(-1)!.to).getTime()];
    return LEFT + (b === a ? 0 : ((date(points[i].to).getTime() - a) / (b - a)) * (width - LEFT - RIGHT));
  };

  /** Names at the right end, in the middle of each band tall enough, never closer than GAP. */
  const labels = $derived.by(() => {
    const last = points.at(-1);
    if (!last) return [];
    let up = 0;
    let down = 0;
    const bands = shown.map((a) => {
      const v = valueOf(last, a.id);
      const [from, to] = v >= 0 ? [up, (up += v)] : [down, (down += v)];
      return { a, y: yOf((from + to) / 2), h: Math.abs(yOf(from) - yOf(to)) };
    }).filter((b) => b.h >= 12);
    // The net worth name sits just above its line, so it holds the first place.
    const kept: { a?: Account; y: number }[] = [{ y: yOf(last.net_worth) - 10 }];
    for (const b of bands.sort((x, y) => x.y - y.y)) if (b.y - kept.at(-1)!.y >= GAP) kept.push(b);
    return kept.slice(1) as { a: Account; y: number }[];
  });

  let hover = $state<number | null>(null);
  function onmove(e: PointerEvent) {
    if (points.length < 2) return;
    const x = e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left;
    let best = 0;
    points.forEach((_, i) => { if (Math.abs(xOf(i) - x) < Math.abs(xOf(best) - x)) best = i; });
    hover = best;
  }

  function plot(): Plot.PlotOptions {
    // Every account at every month end (0 before its first balance), so each band is continuous.
    const rows = points.flatMap((p) =>
      shown.map((a, order) => ({ date: date(p.to), id: a.id, order, v: valueOf(p, a.id), fill: token(`account-${a.colour}`) })),
    );
    // A year or less labels every month end with its month; up to three years,
    // every third (January by its year); longer ranges label years.
    const month = (d: Date) => formatMonth(d.toISOString().slice(0, 10));
    const ends = points.map((p) => date(p.to));
    const x = long
      ? { type: 'utc' as const, label: null, tickSize: 0, ticks: 'year' as const, tickFormat: (d: Date) => String(d.getUTCFullYear()) }
      : points.length > 13
        ? { type: 'utc' as const, label: null, tickSize: 0, ticks: ends.filter((d) => d.getUTCMonth() % 3 === 0), tickFormat: (d: Date) => (d.getUTCMonth() === 0 ? String(d.getUTCFullYear()) : month(d)) }
        : { type: 'utc' as const, label: null, tickSize: 0, ticks: ends, tickFormat: month };
    const [ink, rule, sheet] = ['ink', 'rule', 'sheet'].map(token);
    return {
      ...base(),
      marginLeft: LEFT,
      marginRight: RIGHT,
      marginTop: TOP,
      marginBottom: BOTTOM,
      x,
      y: { domain: [scale.bottom, scale.top], ticks: scale.ticks, tickSize: 0, label: null, tickFormat: (v: number) => (v === 0 ? '' : formatAxis(v)) },
      marks: [
        Plot.ruleY(scale.ticks, { stroke: rule }),
        Plot.areaY(rows, { x: 'date', y: 'v', z: 'id', order: 'order', fill: 'fill', stroke: sheet, strokeWidth: 1, curve: 'monotone-x' }),
        Plot.ruleY([0], { stroke: ink, strokeWidth: 2 }),
        // Zero stands out: a 2px ink baseline and its label in ink, not the muted axis grey.
        Plot.text([0], { y: (d) => d, frameAnchor: 'left', dx: -9, textAnchor: 'end', text: () => '0', fill: ink, fontWeight: 700, fontFamily: token('font-mono'), fontSize: 11 }),
        Plot.lineY(points, { x: (p: HistoryPoint) => date(p.to), y: 'net_worth', stroke: sheet, strokeWidth: 5, curve: 'monotone-x' }),
        Plot.lineY(points, { x: (p: HistoryPoint) => date(p.to), y: 'net_worth', stroke: ink, strokeWidth: 2, curve: 'monotone-x' }),
      ],
    };
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="plot" bind:clientWidth={width} onpointermove={onmove} onpointerleave={() => (hover = null)}>
  <Chart {plot} height={HEIGHT} label={t('net_worth.accounts')} />
  {#if width && points.length > 1}
    <ul class="names" aria-hidden="true">
      <li class="nw" style:top="{yOf(points.at(-1)!.net_worth) - 18}px" style:left="{width - RIGHT + 12}px"><i class="line"></i>{t('chart.net_worth')}</li>
      {#each labels as l (l.a.id)}
        <li style:top="{l.y}px" style:left="{width - RIGHT + 12}px"><Swatch colour={l.a.colour} />{l.a.name}</li>
      {/each}
    </ul>
  {/if}
  {#if hover != null}
    {@const p = points[hover]}
    <div class="rule" style:left="{xOf(hover)}px" style:top="{TOP}px" style:height="{HEIGHT - TOP - BOTTOM}px"></div>
    <div class="ring" style:left="{xOf(hover)}px" style:top="{yOf(p.net_worth)}px"></div>
    <div class="tip" style:left="{xOf(hover)}px" class:flip={xOf(hover) > (width - RIGHT) / 2}>
      <p class="tip-head">{formatMonthYear(p.to)}</p>
      <table>
        <tbody>
          {#each listed.filter((a) => valueOf(p, a.id) !== 0) as a (a.id)}
            <tr><td><Swatch colour={a.colour} />{a.name}</td><td class="r"><Amount cents={valueOf(p, a.id)} whole /></td></tr>
          {/each}
          <tr class="total"><td><i class="line"></i>{t('chart.net_worth')}</td><td class="r"><Amount cents={p.net_worth} whole /></td></tr>
        </tbody>
      </table>
    </div>
  {/if}
</div>

<style>
  .plot { position: relative; padding: var(--space-4) 0 var(--space-3); border-bottom: 1px solid var(--rule); }
  .plot :global(.chart) { position: relative; }
  .names { position: absolute; inset: var(--space-4) 0 auto 0; margin: 0; padding: 0; list-style: none; pointer-events: none; }
  .names li { position: absolute; transform: translateY(-50%); display: flex; align-items: center; font-size: 12px; line-height: 1; color: var(--ink-2); white-space: nowrap; max-width: 168px; overflow: hidden; text-overflow: ellipsis; }
  .names li.nw { color: var(--ink); font-weight: 600; transform: none; }
  .line { display: inline-block; flex: none; width: 14px; height: 0; border-top: 2px solid var(--ink); margin-right: var(--space-2); vertical-align: 4px; }
  .rule { position: absolute; margin-top: var(--space-4); width: 0; border-left: 1px dashed var(--ink-2); pointer-events: none; z-index: 1; }
  .ring { position: absolute; margin-top: var(--space-4); width: 10px; height: 10px; border-radius: 50%; background: var(--sheet); border: 2px solid var(--ink); transform: translate(-50%, -50%); pointer-events: none; z-index: 1; }
  .tip { position: absolute; top: var(--space-4); z-index: 2; margin-left: 14px; pointer-events: none; background: var(--sheet); border: 1px solid var(--rule-strong); border-radius: var(--radius-2); box-shadow: var(--shadow-sheet); padding: var(--space-2) var(--space-3); font-size: 13px; white-space: nowrap; }
  .tip.flip { transform: translateX(calc(-100% - 28px)); }
  .tip-head { margin: 0 0 var(--space-1); font-weight: 600; }
  .tip table { border-collapse: collapse; }
  .tip td { padding: 2px 0; }
  .tip td.r { padding-left: var(--space-6); text-align: right; }
  .tip tr.total td { font-weight: 600; border-top: 1px solid var(--rule); }
</style>
