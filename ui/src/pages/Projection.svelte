<!-- Where investments go from here: the months the next round amounts are
     reached, then investments by year with the assumptions beside the chart.
     In today's dollars. -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';
  import { getPace, getPaceAssumptions, putPaceAssumptions, type AssetMix, type Pace } from '../api';
  import { data } from '../data.svelte';
  import { formatAxis, formatMonths, formatMonthYear, formatWhole, t } from '../i18n';
  import { centsToInput, parseCents } from '../money';
  import Amount from '../lib/Amount.svelte';
  import Chart from '../lib/Chart.svelte';
  import { base, grid, token } from '../lib/chartStyle';

  // Edited assumptions, kept in the data folder; blank means the default.
  let loaded = $state(false);
  let lastSaved = '';
  let mix = $state<AssetMix>('balanced');
  let retPct = $state('');
  let fees = $state('');
  let inflation = $state('');
  let monthly = $state('');
  // Projection length, typed as an age when the birth year is known, else years.
  let span = $state('');
  const year = new Date().getFullYear();
  const born = data.profile?.birth_year ?? null;
  const ageNow = born != null ? year - born : null;
  let pace = $state<Pace | null>(null);
  let problem = $state('');

  getPaceAssumptions().then((a) => {
    [mix, retPct, fees, inflation] = [a.mix ?? 'balanced', a.return_pct ?? '', a.fees_pct ?? '', a.inflation_pct ?? ''];
    monthly = a.monthly_savings != null ? centsToInput(a.monthly_savings) : '';
    span = a.years != null ? String(a.years + (ageNow ?? 0)) : '';
    lastSaved = JSON.stringify(current());
    loaded = true;
  });

  const current = () => ({
    mix: mix === 'balanced' ? null : mix,
    return_pct: retPct.trim() || null,
    fees_pct: fees.trim() || null,
    inflation_pct: inflation.trim() || null,
    monthly_savings: monthly.trim() ? parseCents(monthly) : null,
    years: span.trim() ? Number(span) - (ageNow ?? 0) : null,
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

  const reset = () => ([retPct, fees, inflation, monthly, span] = ['', '', '', '', '']);
  // Columns: past year ends (the last 5 for a projection of 5 years or less,
  // else all), now, then every year up to 10 years, every 5 up to 30, else
  // every 10; always the last.
  const LEFT = 72; // px, the chart's left margin
  const cols = $derived.by(() => {
    const pts = pace?.projection ?? [];
    const n = pts.length - 1;
    const step = n <= 10 ? 1 : n <= 30 ? 5 : 10;
    const past = (pace?.past ?? []).slice(n <= 5 ? -5 : 0).map((p) => ({ ...p, projected: false }));
    const ahead = pts.filter((_, i) => i % step === 0 || i === n).map((p, i) => ({ ...p, projected: i > 0 }));
    return [...past, ...ahead].map((p) => ({ ...p, label: p.date.slice(0, 4), growth: p.investments - p.put_in }));
  });

  /** "+7.8%" */
  const pct = (v: number) => `${v < 0 ? '−' : '+'}${Math.abs(v).toFixed(1)}%`;
  /** A column's return: the year's recorded return, or the assumed one ahead. */
  const ret = (c: (typeof cols)[number]) => {
    // Ahead: the rate the bars grow at, after fees and inflation (today's dollars).
    if (c.projected) return pace ? (100 * (1 + (Number(pace.assumptions.return_pct) - Number(pace.assumptions.fees_pct)) / 100)) / (1 + Number(pace.assumptions.inflation_pct) / 100) - 100 : null;
    const y = pace?.returns.years.find((r) => String(r.year) === c.label);
    return y ? Number(y.pct) : null;
  };

  let hover = $state<number | null>(null);
  let width = $state(0);
  const step = $derived((width - LEFT) / Math.max(1, cols.length));
  function onmove(e: PointerEvent) {
    const i = Math.floor((e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left - LEFT) / step);
    hover = i >= 0 && i < cols.length ? i : null;
  }

  // Stacked bars, one per year: put in, with growth on top.
  function plot(width: number): Plot.PlotOptions {
    const step = (width - LEFT) / Math.max(1, cols.length);
    const ahead = cols.find((c) => c.projected);
    const bars = cols.flatMap((c) => [
      { col: c.label, key: 'put_in', v: c.put_in, projected: c.projected },
      { col: c.label, key: 'growth', v: c.growth, projected: c.projected },
    ]);
    const [invested, growth, sheet] = ['chart-invested', 'chart-growth', 'sheet'].map(token);
    return {
      ...base(),
      marginLeft: LEFT,
      marginRight: 0,
      marginTop: 12,
      marginBottom: 28,
      // No band padding: the bars inset instead, so hovering covers the whole width.
      x: { domain: cols.map((c) => c.label), label: null, tickSize: 0, padding: 0 },
      y: { ...grid(5), label: null, tickFormat: (c: number) => `$${formatAxis(c)}`, nice: true },
      marks: [
        // Today | ahead: a rule between the last recorded column and the first projected one.
        ahead ? Plot.ruleX([ahead.label], { dx: -step / 2, stroke: token('ink-3'), strokeDasharray: '3 3' }) : null,
        Plot.barY(bars, Plot.stackY({ order: ['put_in', 'growth'] }, { x: 'col', y: 'v', z: 'key', insetLeft: step * 0.15, insetRight: step * 0.15, fill: (d) => (d.key === 'put_in' ? invested : growth), fillOpacity: (d) => (d.projected ? 0.6 : 1), stroke: sheet, strokeWidth: 1 })),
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
  {#if pace.ahead.length}
    <div class="cfp-strip">
      {#each pace.ahead as m (m.amount)}
        <div>
          <span class="cfp-label">{t('pace.ahead', { amount: `$${formatAxis(m.amount)}` })}</span>
          <span class="cfp-num-xl is-pencil">{formatMonthYear(m.date)}</span>
          <span class="cfp-caption">{t('pace.ahead_in', { time: formatMonths(m.months) })}</span>
        </div>
      {/each}
    </div>
  {/if}

  <div class="split">
    <section class="cfp-panel sheet">
      <header>
        <h2 class="cfp-heading">{t('pace.projection')}</h2>
        <ul class="legend">
          <li><i class="sw" style:background="var(--chart-invested)"></i>{t('pace.put_in')}</li>
          <li><i class="sw" style:background="var(--chart-growth)"></i>{t('pace.growth')}</li>
          <li><i class="sw ahead"></i>{t('pace.projected')}</li>
        </ul>
      </header>
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="plot" bind:clientWidth={width} onpointermove={onmove} onpointerleave={() => (hover = null)}>
        {#if hover != null}<div class="band" style:left="{LEFT + hover * step}px" style:width="{step}px"></div>{/if}
        <Chart {plot} height={520} label={t('pace.projection')} />
        {#if hover != null && cols[hover]}
          {@const c = cols[hover]}
          {@const y = ret(c)}
          <div class="tip" style:left="{LEFT + (hover + 0.5) * step}px" class:flip={hover >= cols.length / 2}>
            <p class="tip-head">{c.label}{c.projected ? ` · ${t('pace.projected').toLowerCase()}` : ''}{born != null ? ` · ${t('pace.age', { age: Number(c.label) - born })}` : ''}</p>
            <table>
              <tbody>
                <tr><td><i class="sw" style:background="var(--chart-growth)"></i>{t('pace.growth')}</td><td class="r"><Amount cents={c.growth} whole /></td></tr>
                <tr><td><i class="sw" style:background="var(--chart-invested)"></i>{t('pace.put_in')}</td><td class="r"><Amount cents={c.put_in} whole /></td></tr>
                <tr class="total"><td>{t('pace.col.investments')}</td><td class="r"><Amount cents={c.investments} whole /></td></tr>
                {#if y != null}<tr><td>{t('pace.return_row')}</td><td class="r cfp-num">{pct(y)}</td></tr>{/if}
              </tbody>
            </table>
          </div>
        {/if}
      </div>
    </section>

    <section class="cfp-panel">
      <header><h2 class="cfp-heading">{t('pace.assumptions')}</h2><button class="cfp-btn quiet" type="button" onclick={reset}>{t('pace.reset')}</button></header>
      <div class="cfp-pad fields">
        <label class="cfp-field">
          <span class="cfp-label">{t('pace.mix')}</span>
          <select class="cfp-input" bind:value={mix} onchange={() => (retPct = '')}>
            {#each ['conservative', 'balanced', 'growth', 'all_equity'] as const as m (m)}<option value={m}>{t(`pace.mix.${m}`)}</option>{/each}
          </select>
        </label>
        {#snippet pctField(label: string, value: string, def: string, set: (v: string) => void, ref: string, note = '')}
          <label class="cfp-field">
            <span class="cfp-label">{label}{#if ref}<span class="cfp-ref">{ref}</span>{/if}</span>
            <span class="cfp-affix">
              <input class:default={!value} placeholder={Number(def).toFixed(2)} value={value} oninput={(e) => set(e.currentTarget.value)} inputmode="decimal" />
              <span class="unit">%</span>
            </span>
            {#if note}<span class="cfp-caption">{note}</span>{/if}
          </label>
        {/snippet}
        {@render pctField(t('pace.return'), retPct, pace.defaults.return_pct, (v) => (retPct = v), '1',
          pace.returns.five_year_pct != null ? t('pace.yours_five', { pct: pct(Number(pace.returns.five_year_pct)) })
          : pace.returns.annual_pct != null && pace.returns.since ? t('pace.yours', { year: pace.returns.since.slice(0, 4), pct: pct(Number(pace.returns.annual_pct)) }) : '')}
        {@render pctField(t('pace.fees'), fees, pace.defaults.fees_pct, (v) => (fees = v), '')}
        {@render pctField(t('pace.inflation'), inflation, pace.defaults.inflation_pct, (v) => (inflation = v), '1')}
        <label class="cfp-field">
          <span class="cfp-label">{t('pace.monthly')}</span>
          <span class="cfp-affix"><span>$</span><input class:default={!monthly} placeholder={formatWhole(pace.defaults.monthly_savings)} bind:value={monthly} inputmode="decimal" /></span>
          {#if !monthly && pace.average_months}<span class="cfp-caption">{t('pace.monthly_default', { n: pace.average_months })}</span>{/if}
        </label>
        <label class="cfp-field">
          <span class="cfp-label">{ageNow != null ? t('pace.to_age') : t('pace.years')}</span>
          <input class="cfp-input num" class:default={!span} placeholder={String((ageNow ?? 0) + pace.defaults.years)} bind:value={span} inputmode="numeric" />
        </label>
        <p class="cfp-caption notes">
          <span class="cfp-ref">1</span> {t('pace.source', { source: pace.guidelines.source })}
        </p>
      </div>
    </section>
  </div>
{/if}

<style>
  .sheet { overflow: hidden; }
  .split { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: var(--space-6); align-items: start; }
  .fields { display: flex; flex-direction: column; gap: var(--space-4); }
  .unit { border-right: 0 !important; border-left: 1px solid var(--rule); }
  input.default::placeholder { color: var(--ink-2); opacity: 1; }
  .notes { border-top: 1px solid var(--rule); padding-top: var(--space-3); }
  .notes .cfp-ref { vertical-align: baseline; }
  @media (max-width: 1150px) {
    .split { grid-template-columns: minmax(0, 1fr); }
  }
  .legend { display: flex; flex-wrap: wrap; gap: var(--space-1) var(--space-6); margin: 0; padding: 0; list-style: none; }
  .sw { display: inline-block; width: 14px; height: 14px; border-radius: 2px; margin-right: var(--space-2); vertical-align: -2px; }
  .sw.ahead { background: linear-gradient(135deg, var(--chart-invested) 50%, var(--chart-growth) 50%); opacity: 0.6; }
  .plot { position: relative; padding: var(--space-4) 0 var(--space-2); }
  .plot :global(.chart) { position: relative; }
  .band { position: absolute; top: 0; bottom: 0; background: var(--ice-tint); pointer-events: none; }
  .tip { position: absolute; top: var(--space-4); z-index: 2; margin-left: 14px; pointer-events: none; background: var(--sheet); border: 1px solid var(--rule-strong); border-radius: var(--radius-2); box-shadow: var(--shadow-sheet); padding: var(--space-2) var(--space-3); font-size: 13px; white-space: nowrap; }
  .tip.flip { transform: translateX(calc(-100% - 28px)); }
  .tip-head { margin: 0 0 var(--space-1); font-weight: 600; }
  .tip table { border-collapse: collapse; }
  .tip td { padding: 2px 0; }
  .tip td.r { padding-left: var(--space-6); text-align: right; }
  .tip tr.total td { font-weight: 600; border-top: 1px solid var(--rule); }
  .num { text-align: right; font-family: var(--font-mono); }
</style>
