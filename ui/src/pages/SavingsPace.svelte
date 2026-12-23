<script lang="ts">
  import type { Snippet } from 'svelte';
  import * as Plot from '@observablehq/plot';
  import { getPace, getPaceAssumptions, putPaceAssumptions, type AssetMix, type Pace } from '../api';
  import { data } from '../data.svelte';
  import { daysBetween, formatAxis, formatHeadline, formatMonths, formatMonthYear, formatWhole, t } from '../i18n';
  import { centsToInput, parseCents } from '../money';
    import Chart from '../lib/Chart.svelte';
  import Swatch from '../lib/Swatch.svelte';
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
  // The year's range, as on Net worth: January to the last month with a change.
  const yearReturn = $derived(pace?.returns.years.find((r) => r.year === year));
  const end = $derived(pace?.projection.at(-1));
  const milestones = $derived(pace?.milestones ?? []);
  const next = $derived(milestones.find((m) => m.projected));
  const longest = $derived(Math.max(1, ...milestones.map((m) => m.months)));
  /** Growth's part of a milestone's bar, 0 to 1; a loss or a net withdrawal shows none of its colour. */
  const growthPart = (m: (typeof milestones)[number]) => {
    const [p, g] = [Math.max(0, m.put_in), Math.max(0, m.growth)];
    return p + g ? g / (p + g) : 0;
  };
  // Columns: past year ends (the last 5 for a projection of 5 years or less,
  // else all), now, then every year up to 10 years, every 5 up to 30, else
  // every 10; always the last.
  const LABEL = 160; // px, the sheet's first column; the chart's left margin matches it
  const COL = 84; // px, the narrowest a column gets before the chart and sheet scroll sideways
  const cols = $derived.by(() => {
    const pts = pace?.projection ?? [];
    const n = pts.length - 1;
    const step = n <= 10 ? 1 : n <= 30 ? 5 : 10;
    const past = (pace?.past ?? []).slice(n <= 5 ? -5 : 0).map((p) => ({ ...p, projected: false }));
    const ahead = pts.filter((_, i) => i % step === 0 || i === n).map((p, i) => ({ ...p, projected: i > 0 }));
    return [...past, ...ahead].map((p) => ({ ...p, label: p.date.slice(0, 4), growth: p.investments - p.put_in }));
  });

  const firstAhead = $derived(cols.find((c) => c.projected));
  // Investment accounts with a balance in any column, largest last recorded first.
  const accts = $derived.by(() => {
    const ids = [...new Set(cols.flatMap((c) => c.accounts.filter((a) => a.investments || a.put_in).map((a) => a.account_id)))];
    const last = cols.findLast((c) => c.accounts.length)?.accounts ?? [];
    const value = (id: number) => last.find((a) => a.account_id === id)?.investments ?? 0;
    return ids.sort((a, b) => value(b) - value(a)).map((id) => ({ id, account: data.nw?.accounts.find((l) => l.account.id === id)?.account }));
  });

  // Amounts in thousands once any reaches a million, so the columns stay narrow.
  const inK = $derived(cols.some((c) => c.investments >= 100_000_000));
  const cell = (cents: number) => (inK ? `${formatWhole(Math.round(cents / 100_000) * 100)}k` : formatWhole(cents));
  /** A sheet amount: market growth can be negative. */
  const amount = (cents: number) => `${cents < 0 ? '−' : ''}${cell(cents)}`;

  /** "+7.8%" */
  const pct = (v: number) => `${v < 0 ? '−' : '+'}${Math.abs(v).toFixed(1)}%`;
  /** A column's return: the year's recorded return, or the assumed one ahead. */
  const ret = (c: (typeof cols)[number]) => {
    // Ahead: the rate the bars grow at, after fees and inflation (today's dollars).
    if (c.projected) return pace ? (100 * (1 + (Number(pace.assumptions.return_pct) - Number(pace.assumptions.fees_pct)) / 100)) / (1 + Number(pace.assumptions.inflation_pct) / 100) - 100 : null;
    const y = pace?.returns.years.find((r) => String(r.year) === c.label);
    return y ? Number(y.pct) : null;
  };

  // Stacked bars over the sheet's columns: put in, with growth on top.
  function plot(width: number): Plot.PlotOptions {
    const step = (width - LABEL) / Math.max(1, cols.length);
    const ahead = cols.find((c) => c.projected);
    const bars = cols.flatMap((c) => [
      { col: c.label, key: 'put_in', v: c.put_in, projected: c.projected },
      { col: c.label, key: 'growth', v: c.growth, projected: c.projected },
    ]);
    const [invested, growth, sheet] = ['chart-invested', 'chart-growth', 'sheet'].map(token);
    return {
      ...base(),
      marginLeft: LABEL,
      marginRight: 0,
      marginTop: 12,
      marginBottom: 8,
      // No band padding: each band is exactly one sheet column; the bars inset instead.
      x: { domain: cols.map((c) => c.label), label: null, axis: null, padding: 0 },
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
      <span class="cfp-label">{t('pace.return_year', { year })}</span>
      {#if yearReturn}
        <span class="cfp-num-xl" class:is-neg={Number(yearReturn.pct) < 0}>{pct(Number(yearReturn.pct))}</span>
        <span class="cfp-caption">{t('pace.return_year_caption')}</span>
      {:else}
        <span class="cfp-num-xl dash">—</span>
      {/if}
    </div>
    {#if pace.runway}
      <div>
        <span class="cfp-label">{t('pace.runway')}</span>
        {#if pace.runway.runs_out}
          <span class="cfp-num-xl is-pencil">{formatMonthYear(pace.runway.runs_out)}</span>
        {:else}
          <span class="cfp-num-lg is-pencil">{t('pace.runway_never')}</span>
        {/if}
        <span class="cfp-caption">{t('pace.runway_caption', { available: formatWhole(pace.runway.available), yearly: formatWhole(pace.runway.yearly) })}</span>
      </div>
    {/if}
    {#if next && pace.projection[0]}
      <div>
        <span class="cfp-label">{t('pace.next_milestone', { amount: `$${formatAxis(next.amount)}` })}</span>
        <span class="cfp-num-xl is-pencil">{formatMonthYear(next.date)}</span>
        <span class="cfp-caption">{t('pace.next_milestone_caption', { time: formatMonths(Math.round(daysBetween(pace.projection[0].date, next.date) / 30.4375)) })}</span>
      </div>
    {/if}
    {#if end}
      <div>
        <span class="cfp-label">{pace.age_at_end != null ? t('pace.at_pace_age', { age: pace.age_at_end }) : t('pace.at_pace', { years: pace.assumptions.years })}</span>
        <span class="cfp-num-xl is-pencil">{formatHeadline(end.investments)}</span>
        <span class="cfp-caption">{t('pace.at_pace_caption', { put_in: formatWhole(end.put_in), growth: formatWhole(end.investments - end.put_in) })}</span>
      </div>
    {/if}
  </div>

  <div class="split">
    <section class="cfp-panel">
      <header><h2 class="cfp-heading">{t('pace.projection')}</h2><span class="cfp-caption">{t('pace.projection_caption')}</span></header>
      {#snippet step(i: number, f: (p: (typeof cols)[number]) => number)}
        {#if i > 0}
          {@const d = f(cols[i]) - f(cols[i - 1])}
          <span class="cfp-num step" class:is-neg={d < 0}>{d < 0 ? '−' : '+'}{cell(d)}</span>
        {/if}
      {/snippet}
      <!-- Chart and sheet scroll sideways together once the columns no longer fit. -->
      <div class="wide"><div style:min-width="{LABEL + cols.length * COL}px">
      <div class="plot"><Chart {plot} height={320} label={t('pace.projection')} /></div>
      <table class="cfp-sheet cols" style="--label: {LABEL}px">
        <thead>
          <tr class="hdr">
            <th class="label"></th>
            {#each cols as c (c.label)}<th class="r" class:ahead={c === firstAhead}>{c.label}</th>{/each}
          </tr>
        </thead>
        <tbody>
          {#if born != null}
            <tr class="age"><td>{t('pace.col.age')}</td>{#each cols as c (c.label)}<td class="r" class:ahead={c === firstAhead}><span class="cfp-num">{Number(c.label) - born}</span></td>{/each}</tr>
          {/if}
          <tr><td><i class="sw" style:background="var(--chart-invested)"></i>{t('pace.put_in')}</td>{#each cols as c, i (c.label)}<td class="r" class:ahead={c === firstAhead}><span class="cfp-num" class:is-pencil={c.projected}>{cell(c.put_in)}</span>{@render step(i, (p) => p.put_in)}</td>{/each}</tr>
          <tr><td><i class="sw" style:background="var(--chart-growth)"></i>{t('pace.growth')}</td>{#each cols as c, i (c.label)}<td class="r" class:ahead={c === firstAhead}><span class="cfp-num" class:is-pencil={c.projected} class:is-neg={c.growth < 0}>{amount(c.growth)}</span>{@render step(i, (p) => p.growth)}</td>{/each}</tr>
          <tr><td>{t('pace.return_row')}</td>{#each cols as c (c.label)}{@const r = ret(c)}<td class="r" class:ahead={c === firstAhead}>{#if r != null}<span class="cfp-num" class:is-pencil={c.projected} class:is-neg={!c.projected && r < 0}>{pct(r)}</span>{/if}</td>{/each}</tr>
          <tr class="total"><td>{t('pace.col.investments')}</td>{#each cols as c (c.label)}<td class="r" class:ahead={c === firstAhead}><span class="cfp-num" class:is-pencil={c.projected}>{cell(c.investments)}</span></td>{/each}</tr>
        </tbody>
        {#if accts.length > 1}
          <!-- Each account, recorded columns only: no projection per account. -->
          {#snippet acctRow(id: number, label: Snippet | string, f: (a: { investments: number; put_in: number }) => number, cls: string)}
            <tr class={cls}><td>{#if typeof label === 'string'}{label}{:else}{@render label()}{/if}</td>{#each cols as c, i (c.label)}{@const a = c.accounts.find((x) => x.account_id === id)}<td class="r" class:ahead={c === firstAhead}>{#if a}<span class="cfp-num" class:is-neg={f(a) < 0}>{amount(f(a))}</span>{@render step(i, (p) => { const x = p.accounts.find((y) => y.account_id === id); return x ? f(x) : 0; })}{/if}</td>{/each}</tr>
          {/snippet}
          <tbody class="accts">
            {#each accts as a (a.id)}
              {#snippet name()}{#if a.account}<Swatch colour={a.account.colour} />{a.account.name}{/if}{/snippet}
              {@render acctRow(a.id, name, (x) => x.investments, 'grp')}
              {@render acctRow(a.id, t('pace.put_in'), (x) => x.put_in, 'in put')}
              {@render acctRow(a.id, t('pace.growth'), (x) => x.investments - x.put_in, 'in grow')}
            {/each}
          </tbody>
        {/if}
      </table>
      </div></div>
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

  {#if milestones.length}
    <section class="cfp-panel">
      <header><h2 class="cfp-heading">{t('pace.milestones')}</h2><span class="cfp-caption">{t('pace.milestones_caption')}</span></header>
      <div class="wide">
        <table class="cfp-sheet milestones">
          <thead>
            <tr class="hdr">
              <th>{t('pace.milestone')}</th>
              <th class="r">{t('pace.reached')}</th>
              <th class="r">{t('pace.time_taken')}</th>
              <th class="bar" aria-hidden="true"></th>
              <th class="r"><i class="sw" style:background="var(--chart-invested)"></i>{t('pace.put_in')}</th>
              <th class="r"><i class="sw" style:background="var(--chart-growth)"></i>{t('pace.growth')}</th>
            </tr>
          </thead>
          <tbody>
            {#each milestones as m (m.amount)}
              <tr class:first-ahead={m === next}>
                <td><span class="cfp-num">{formatHeadline(m.amount)}</span></td>
                <td class="r"><span class="cfp-num" class:is-pencil={m.projected}>{formatMonthYear(m.date)}</span></td>
                <td class="r"><span class="cfp-num" class:is-pencil={m.projected}>{formatMonths(m.months)}</span></td>
                <td class="bar" aria-hidden="true">
                  <div class="time" class:projected={m.projected} style:width="{(100 * m.months) / longest}%">
                    <i style:flex-grow={1 - growthPart(m)} style:background="var(--chart-invested)"></i><i style:flex-grow={growthPart(m)} style:background="var(--chart-growth)"></i>
                  </div>
                </td>
                {#each [m.put_in, m.growth] as v, i (i)}
                  <td class="r"><span class="cfp-num" class:is-pencil={m.projected} class:is-neg={v < 0}>{v < 0 ? '−' : ''}{formatWhole(v)}</span></td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </section>
  {/if}
{/if}

<style>
  /* Five figures don't fit one row in a narrower window: wrap, with hairlines between cells. */
  @media (max-width: 1300px) {
    .cfp-strip { grid-auto-flow: row; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); overflow: hidden; }
    .cfp-strip > div { border-left: 0; box-shadow: -1px -1px 0 var(--rule); }
  }
  .milestones { min-width: 720px; }
  .milestones th, .milestones td { white-space: nowrap; }
  .milestones .bar { width: 50%; padding-left: var(--space-6); padding-right: var(--space-6); }
  .milestones .first-ahead td { border-top: 2px dashed var(--ink-3); }
  .time { display: flex; height: 16px; min-width: 2px; }
  .time i { flex: 0 1 0; }
  .time.projected { opacity: 0.6; }
  .dash { color: var(--ink-3); }
  .split { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: var(--space-6); align-items: start; }
  .fields { display: flex; flex-direction: column; gap: var(--space-4); }
  .unit { border-right: 0 !important; border-left: 1px solid var(--rule); }
  input.default::placeholder { color: var(--ink-2); opacity: 1; }
  .notes { border-top: 1px solid var(--rule); padding-top: var(--space-3); }
  .notes .cfp-ref { vertical-align: baseline; }
  .split > .cfp-panel:first-child { overflow: hidden; }
  .plot { padding-top: var(--space-4); }
  .wide { overflow-x: auto; }
  /* Below 1700px the sheet needs the full width: assumptions move under it, fields in a row. */
  @media (max-width: 1700px) {
    .split { grid-template-columns: minmax(0, 1fr); }
    .fields { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); align-items: start; gap: var(--space-4) var(--space-6); }
    .fields .notes { grid-column: 1 / -1; }
  }
  .cols { table-layout: fixed; }
  .cols .label { width: var(--label); box-sizing: border-box; }
  .cols td, .cols th { padding-left: var(--space-2); padding-right: var(--space-2); }
  .cols tr.total td { font-weight: 600; }
  .cols tr.age td { color: var(--ink-2); }
  .accts tr:first-child td { border-top: var(--space-6) solid var(--paper); }
  /* A faint wash of each series' colour, so put in and growth read apart. */
  .accts tr.put td { background: color-mix(in srgb, var(--chart-invested) 24%, transparent); }
  .accts tr.grow td { background: color-mix(in srgb, var(--chart-growth) 30%, transparent); }
  .accts tr.in td:first-child { padding-left: var(--space-6); color: var(--ink-2); }
  .cols .ahead { border-left: 2px dashed var(--ink-3); }
  .step { display: block; font-size: 11px; color: var(--ink-2); }
  .step.is-neg { color: var(--debit); }
  .sw { display: inline-block; width: 14px; height: 14px; border-radius: 2px; margin-right: var(--space-2); vertical-align: -2px; }
  .num { text-align: right; font-family: var(--font-mono); }
</style>
