<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import { getPace, getPaceAssumptions, putPaceAssumptions, type AssetMix, type Pace } from '../api';
  import { data } from '../data.svelte';
  import { formatDayMonth, formatHeadline, formatMonth, formatWhole, t } from '../i18n';
  import { centsToInput, parseCents } from '../money';
  import Amount from '../lib/Amount.svelte';
  import Chart from '../lib/Chart.svelte';
  import { base, grid, token } from '../lib/chartStyle';

  // Edited assumptions, kept in the data folder; blank means the default.
  let loaded = $state(false);
  let lastSaved = '';
  let mix = $state<AssetMix>('balanced');
  let ret = $state('');
  let fees = $state('');
  let inflation = $state('');
  let monthly = $state('');
  let pace = $state<Pace | null>(null);
  let problem = $state('');

  getPaceAssumptions().then((a) => {
    [mix, ret, fees, inflation] = [a.mix ?? 'balanced', a.return_pct ?? '', a.fees_pct ?? '', a.inflation_pct ?? ''];
    monthly = a.monthly_savings != null ? centsToInput(a.monthly_savings) : '';
    lastSaved = JSON.stringify(current());
    loaded = true;
  });

  const current = () => ({
    mix: mix === 'balanced' ? null : mix,
    return_pct: ret.trim() || null,
    fees_pct: fees.trim() || null,
    inflation_pct: inflation.trim() || null,
    monthly_savings: monthly.trim() ? parseCents(monthly) : null,
  });

  // Save what changed, then show the pace with it.
  let seq = 0;
  $effect(() => {
    const saved = current();
    if (!loaded) return;
    const mine = ++seq;
    const timer = setTimeout(async () => {
      try {
        if (JSON.stringify(saved) !== lastSaved) {
          await putPaceAssumptions(saved);
          lastSaved = JSON.stringify(saved);
        }
        const p = await getPace();
        if (mine === seq) [pace, problem] = [p, ''];
      } catch (e) {
        if (mine === seq) problem = e instanceof Error ? e.message : String(e);
      }
    }, 200);
    return () => clearTimeout(timer);
  });

  const reset = () => ([ret, fees, inflation, monthly] = ['', '', '', '']);
  const year = new Date().getFullYear();
  /** The calendar year, Jan to Dec; months still to come are blank. */
  const calendar = $derived(
    Array.from({ length: 12 }, (_, i) => {
      const prefix = `${year}-${String(i + 1).padStart(2, '0')}`;
      return { label: formatMonth(`${prefix}-01`), month: pace?.months.find((m) => m.to.startsWith(prefix)) };
    }),
  );
  const hasEmployer = $derived(calendar.some((c) => c.month?.employer));
  const lastCheckIn = $derived(data.checkIns.at(-1)?.date);
  const end = $derived(pace?.projection.at(-1));
  const endLabel = $derived(
    end ? (pace?.age_at_end != null ? t('pace.end_age', { age: pace.age_at_end, amount: formatHeadline(end.net_worth) }) : t('pace.end', { year: end.date.slice(0, 4), amount: formatHeadline(end.net_worth) })) : '',
  );

  /** Axis labels with $: "$500k", "$2.0M". */
  const money = (cents: number) => {
    const d = cents / 100;
    return Math.abs(d) >= 1_000_000 ? `$${(d / 1_000_000).toFixed(1)}M` : `$${Math.round(d / 1000)}k`;
  };

  function plot(): Plot.PlotOptions {
    const toDate = (iso: string) => new Date(`${iso}T00:00:00Z`);
    const recorded = data.history.filter((p) => p.recorded).map((p) => ({ date: toDate(p.to), v: p.net_worth }));
    const projected = (pace?.projection ?? []).map((p) => ({ date: toDate(p.date), v: p.net_worth }));
    const now = projected[0];
    const last = projected.at(-1);
    const [ink, ink2, ink3, pencil, sheet] = ['ink', 'ink-2', 'ink-3', 'pencil', 'sheet'].map(token);
    return {
      ...base(),
      marginTop: 28,
      marginLeft: 52,
      x: { type: 'utc', label: null, tickSize: 0, ticks: 7 },
      y: { ...grid(5), label: null, tickFormat: money, domain: [0, Math.max(...projected.map((p) => p.v), ...recorded.map((p) => p.v)) * 1.08] },
      marks: [
        now ? Plot.ruleX([now.date], { stroke: ink3, strokeDasharray: '2 3' }) : null,
        now ? Plot.text([now], { x: 'date', frameAnchor: 'top', dy: -18, dx: -6, textAnchor: 'end', text: () => t('pace.recorded'), fill: ink2, fontFamily: token('font-sans') }) : null,
        now ? Plot.text([now], { x: 'date', frameAnchor: 'top', dy: -18, dx: 6, textAnchor: 'start', text: () => t('pace.projected'), fill: pencil, fontStyle: 'italic', fontFamily: token('font-sans') }) : null,
        Plot.lineY(recorded, { x: 'date', y: 'v', stroke: ink, strokeWidth: 2 }),
        Plot.lineY(projected, { x: 'date', y: 'v', stroke: pencil, strokeWidth: 2, strokeDasharray: '5 4' }),
        now ? Plot.dot([now], { x: 'date', y: 'v', r: 3.5, fill: ink }) : null,
        last ? Plot.dot([last], { x: 'date', y: 'v', r: 4, fill: sheet, stroke: pencil, strokeWidth: 2 }) : null,
        last ? Plot.text([last], { x: 'date', y: 'v', text: () => endLabel, dy: -14, dx: -8, textAnchor: 'end', fill: pencil, fontStyle: 'italic', fontFamily: token('font-sans') }) : null,
      ],
    };
  }
</script>

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('pace.title')}</h1>
  </div>
</header>

{#if problem}<div class="cfp-note over" role="alert">{problem}</div>{/if}

{#if pace}
  <div class="cfp-strip">
    <div>
      <span class="cfp-label">{t('pace.average')}</span>
      {#if pace.average != null}
        <span class="cfp-num-xl" class:is-neg={pace.average < 0}>{pace.average < 0 ? `(${formatHeadline(pace.average)})` : formatHeadline(pace.average)}</span>
        <span class="cfp-caption">
          {pace.average_employer ? t('pace.incl_employer', { amount: formatWhole(pace.average_employer) }) : t('pace.average_over', { n: pace.average_months })}
        </span>
      {:else}
        <span class="cfp-num-xl dash">—</span>
        <span class="cfp-caption">{t('pace.no_average')}</span>
      {/if}
    </div>
    <div>
      <span class="cfp-label">{t('pace.this_year', { year })}</span>
      <Amount cents={pace.saved_this_year} size="lg" />
      {#if lastCheckIn?.startsWith(String(year))}<span class="cfp-caption">{t('pace.this_year_range', { to: formatDayMonth(lastCheckIn) })}</span>{/if}
    </div>
    {#if end}
      <div>
        <span class="cfp-label">{pace.age_at_end != null ? t('pace.at_pace_age', { age: pace.age_at_end }) : t('pace.at_pace', { years: pace.assumptions.years })}</span>
        <span class="cfp-num-lg is-pencil">{formatHeadline(end.net_worth)}</span>
        <span class="cfp-caption">{t('pace.at_pace_caption', { year: end.date.slice(0, 4) })}</span>
      </div>
    {/if}
  </div>

  <section class="cfp-panel sheet">
    <header><h2 class="cfp-heading">{t('pace.months')} · {year}</h2><span class="cfp-caption">{t('pace.months_caption')}</span></header>
    <table class="cfp-sheet months">
      <thead>
        <tr class="hdr"><th class="label"></th>{#each calendar as c (c.label)}<th class="r">{c.label}</th>{/each}</tr>
      </thead>
      <tbody>
        <tr>
          <td>{t('pace.saved')}</td>
          {#each calendar as c (c.label)}<td class="r">{#if c.month}<Amount cents={c.month.saved} whole />{/if}</td>{/each}
        </tr>
        {#if hasEmployer}
          <tr class="employer">
            <td>{t('pace.of_which_employer')}</td>
            {#each calendar as c (c.label)}<td class="r">{#if c.month?.saved != null}<Amount cents={c.month.employer} whole />{/if}</td>{/each}
          </tr>
        {/if}
      </tbody>
    </table>
  </section>

  <div class="split">
    <section class="cfp-panel">
      <header><h2 class="cfp-heading">{t('pace.projection')}</h2><span class="cfp-caption">{t('pace.projection_caption')}</span></header>
      <div class="cfp-pad"><Chart {plot} height={360} label={t('pace.projection')} /></div>
    </section>

    <section class="cfp-panel">
      <header><h2 class="cfp-heading">{t('pace.assumptions')}</h2><button class="cfp-btn quiet" type="button" onclick={reset}>{t('pace.reset')}</button></header>
      <div class="cfp-pad fields">
        <label class="cfp-field">
          <span class="cfp-label">{t('pace.mix')}</span>
          <select class="cfp-input" bind:value={mix} onchange={() => (ret = '')}>
            {#each ['conservative', 'balanced', 'growth', 'all_equity'] as const as m (m)}<option value={m}>{t(`pace.mix.${m}`)}</option>{/each}
          </select>
        </label>
        {#snippet pct(label: string, value: string, def: string, set: (v: string) => void, ref: string)}
          <label class="cfp-field">
            <span class="cfp-label">{label}{#if ref}<span class="cfp-ref">{ref}</span>{/if}</span>
            <span class="cfp-affix">
              <input class:default={!value} placeholder={Number(def).toFixed(2)} value={value} oninput={(e) => set(e.currentTarget.value)} inputmode="decimal" />
              <span class="unit">%</span>
            </span>
          </label>
        {/snippet}
        {@render pct(t('pace.return'), ret, pace.defaults.return_pct, (v) => (ret = v), '1')}
        {@render pct(t('pace.fees'), fees, pace.defaults.fees_pct, (v) => (fees = v), '')}
        {@render pct(t('pace.inflation'), inflation, pace.defaults.inflation_pct, (v) => (inflation = v), '1')}
        <label class="cfp-field">
          <span class="cfp-label">{t('pace.monthly')}</span>
          <span class="cfp-affix"><span>$</span><input class:default={!monthly} placeholder={formatWhole(pace.defaults.monthly_savings)} bind:value={monthly} inputmode="decimal" /></span>
          {#if !monthly && pace.average_months}<span class="cfp-caption">{t('pace.monthly_default', { n: pace.average_months })}</span>{/if}
        </label>
        <p class="cfp-caption notes">
          <span class="cfp-ref">1</span> {t('pace.source', { source: pace.guidelines.source })} {t('pace.ours_short')} {t('pace.pretax')}
        </p>
      </div>
    </section>
  </div>
{/if}

<style>
  .sheet { overflow: hidden; }
  .dash { color: var(--ink-3); }
  .months { table-layout: fixed; }
  .months .label { width: 16%; }
  .employer td { color: var(--ink-2); }
  .employer :global(.cfp-num) { color: var(--ink-2); }
  .split { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: var(--space-6); align-items: start; }
  .fields { display: flex; flex-direction: column; gap: var(--space-4); }
  .unit { border-right: 0 !important; border-left: 1px solid var(--rule); }
  input.default::placeholder { color: var(--ink-2); opacity: 1; }
  .notes { border-top: 1px solid var(--rule); padding-top: var(--space-3); }
  .notes .cfp-ref { vertical-align: baseline; }
</style>
