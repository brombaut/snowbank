<script lang="ts">
  import { fillBills, getCashFlow, kinds, type CashFlow, type Flow } from '../api';
  import { data } from '../data.svelte';
  import { formatAxis, formatHeadline, formatMonthYear, formatSpan, t, type Key } from '../i18n';
  import Amount from '../lib/Amount.svelte';
  import FlowChart from '../lib/FlowChart.svelte';

  /** '2026-11' or '2026'; '' until the first answer names the last month that is over. */
  let period = $state('');
  /** How many months the charts show; all is more than anyone has. */
  const ALL = 1200;
  let count = $state(12);
  let loaded = $state(false);
  let r = $state.raw<CashFlow | null>(null);

  /** Bills that have come due count as spent; recorded once, before the first figures. */
  const filled = fillBills();

  $effect(() => {
    let current = true;
    const [p, n] = [period, count];
    filled.then(() => getCashFlow(p, n)).then(
      (x) => {
        if (!current) return;
        [r, loaded] = [x, true];
        if (x && !period) period = x.from.slice(0, 7);
      },
      (e) => current && (data.error = String(e.message ?? e)),
    );
    return () => (current = false);
  });

  const month = $derived(period.length === 7);
  /** Every month with pay between the first and last, newest first, by year. */
  const years = $derived.by(() => {
    const out = new Map<string, string[]>();
    if (!r) return [];
    const [from, to] = [r.recorded_from.slice(0, 7), r.recorded_to.slice(0, 7)];
    for (let [y, m] = to.split('-').map(Number); ; m === 1 ? (y--, (m = 12)) : m--) {
      const key = `${y}-${String(m).padStart(2, '0')}`;
      if (key < from) break;
      out.set(String(y), [...(out.get(String(y)) ?? []), key]);
    }
    return [...out];
  });
  const recorded = $derived(years.reduce((a, [, list]) => a + list.length, 0));
  const ranges = $derived<(readonly [number, Key])[]>(
    recorded <= 12
      ? []
      : [
          ...([[12, 'chart.range_1y'], [24, 'chart.range_2y'], [36, 'chart.range_3y'], [60, 'chart.range_5y']] as const).filter(([n]) => n < recorded),
          [ALL, 'chart.range_all'] as const,
        ],
  );

  const dollars = (cents: number) => (cents < 0 ? '-' : '') + formatHeadline(cents);
  const percent = (v: number | null | undefined) => (v == null ? '—' : `${v.toFixed(1)}%`);
  const points = (v: number) => t('pay.points', { n: v.toFixed(1) });

  const tiles = $derived(
    (['invested', 'take_home', 'spent', 'left'] as const).map((k) => ({ k, value: (f: Flow) => Math.round(f[k] / 100) * 100, format: dollars, up: k !== 'spent' })),
  );
  const months = $derived(r?.months ?? []);
  const chosen = $derived.by(() => {
    const i = months.findIndex((m) => m.from.slice(0, 7) === period);
    return i < 0 ? null : i;
  });
  const choose = (i: number) => (period = months[i].from.slice(0, 7));
  const other = $derived(months.some((m) => m.flow.other !== 0));
  const shownKinds = $derived(kinds.filter((k) => months.some((m) => m.flow.by_kind.some((x) => x.kind === k))));
  const ofKind = (f: Flow, k: string) => f.by_kind.find((x) => x.kind === k)?.cents ?? 0;
</script>

<!-- "$43 less than last month": green when that is the better way, red when not. -->
{#snippet than(now: number, then: number, basis: 'month' | 'year' | 'average', format: (v: number) => string, up: boolean)}
  {@const d = now - then}
  {@const same = format(Math.abs(d)) === format(0)}
  <span class="cfp-caption"><span class:is-good={!same && d > 0 === up} class:is-bad={!same && d > 0 !== up}>
    {t(`spending.${same ? 'same' : d > 0 ? 'more' : 'less'}_${basis}`, { amount: format(Math.abs(d)) })}
  </span></span>
{/snippet}

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('flow.title')}</h1>
  </div>
  {#if years.length}
    <div class="tools">
      {#if month && ranges.length}
        <div class="ranges">
          {#each ranges as [n, name] (n)}
            <button class="cfp-btn" class:on={count === n} type="button" aria-pressed={count === n} onclick={() => (count = n)}>{t(name)}</button>
          {/each}
        </div>
      {/if}
      <select class="cfp-input" aria-label={t('expenses.period')} bind:value={period}>
        {#each years as [year, list] (year)}
          <optgroup label={year}>
            <option value={year}>{t('expenses.all_of', { name: year })}</option>
            {#each list as m (m)}<option value={m}>{formatMonthYear(`${m}-01`)}</option>{/each}
          </optgroup>
        {/each}
      </select>
    </div>
  {/if}
</header>

{#if r}
  {@const compared = !r.partial}
  <div class="cfp-strip">
    <div>
      <span class="cfp-label">{t('flow.rate')}</span>
      <span class="cfp-num-xl">{percent(r.total.rate)}</span>
      <span class="cfp-caption">{formatSpan(r.from, r.to)}{r.partial ? `, ${t('flow.so_far')}` : ''}</span>
      {#if compared && r.total.rate != null}
        {#if r.previous?.rate != null}{@render than(r.total.rate, r.previous.rate, month ? 'month' : 'year', points, true)}{/if}
        {#if month && r.average?.rate != null}{@render than(r.total.rate, r.average.rate, 'average', points, true)}{/if}
      {/if}
    </div>
    {#each tiles as x (x.k)}
      <div>
        <span class="cfp-label">{t(`flow.${x.k}`)}</span>
        <span class="cfp-num-lg">{x.format(r.total[x.k])}</span>
        {#if compared}
          {#if r.previous}{@render than(x.value(r.total), x.value(r.previous), month ? 'month' : 'year', x.format, x.up)}{/if}
          {#if r.average}
            {#if month}{@render than(x.value(r.total), x.value(r.average), 'average', x.format, x.up)}
            {:else}<span class="cfp-caption">{t('flow.average', { amount: x.format(r.average[x.k]) })}</span>{/if}
          {/if}
        {/if}
      </div>
    {/each}
  </div>

  <section class="cfp-panel sheet">
    <header>
      <h2 class="cfp-heading">{t('flow.lines')}</h2>
      <ul class="legend">
        <li><i class="line" style:background="var(--chart-pay)"></i>{t('flow.take_home')}</li>
        <li><i class="line" style:background="var(--chart-spent)"></i>{t('flow.spent')}</li>
      </ul>
    </header>
    <FlowChart months={months.map((m) => m.from)} height={260} label={t('flow.lines')} format={(v) => formatAxis(v)} {chosen} {choose}
      lines={[{ values: months.map((m) => m.flow.take_home), colour: 'chart-pay' }, { values: months.map((m) => m.flow.spent), colour: 'chart-spent' }]} />
  </section>

  <section class="cfp-panel sheet">
    <header>
      <h2 class="cfp-heading">{t('flow.rate')}</h2>
      {#if r.average}<ul class="legend"><li><i class="avg"></i>{t('flow.average_rate')} {percent(r.average.rate)}</li></ul>{/if}
    </header>
    <FlowChart months={months.map((m) => m.from)} height={180} label={t('flow.rate')} format={(v) => `${v}%`} average={r.average?.rate} {chosen} {choose}
      lines={[{ values: months.map((m) => m.flow.rate ?? null), colour: 'chart-invested' }]} />
  </section>

  <section class="cfp-panel sheet">
    <header><h2 class="cfp-heading">{t('flow.by_month')}</h2></header>
    <div class="scroll">
      <table class="cfp-sheet">
        <thead>
          <tr class="hdr">
            <th>{t('flow.month')}</th>
            <th class="r">{t('flow.take_home')}</th>
            {#if other}<th class="r">{t('flow.other')}</th>{/if}
            <th class="r">{t('flow.spent')}</th><th class="r">{t('flow.left')}</th>
            {#each shownKinds as k (k)}<th class="r">{t(`kind.${k}`)}</th>{/each}
            <th class="r">{t('flow.invested')}</th><th class="r">{t('flow.gross')}</th><th class="r">{t('flow.rate')}</th>
          </tr>
        </thead>
        <tbody>
          {#each [...months].reverse() as m (m.from)}
            {@render row(m.flow, m.from.slice(0, 7), m.partial)}
          {/each}
          {#if r.average}
            <tr class="total"><td>{t('spending.average')}</td>{@render cells(r.average)}</tr>
          {/if}
        </tbody>
      </table>
    </div>
  </section>
{:else if loaded}
  <p class="cfp-caption">{t('flow.empty')}</p>
{/if}

{#snippet row(f: Flow, key: string, partial: boolean)}
  <tr class:sel={key === period}>
    <td class="nowrap">
      <button type="button" aria-pressed={key === period} onclick={() => (period = key)}>{formatMonthYear(`${key}-01`)}{partial ? `, ${t('flow.so_far')}` : ''}</button>
    </td>
    {@render cells(f)}
  </tr>
{/snippet}

{#snippet cells(f: Flow)}
  <td class="r"><Amount cents={f.take_home} whole /></td>
  {#if other}<td class="r"><Amount cents={f.other} whole /></td>{/if}
  <td class="r"><Amount cents={f.spent} whole /></td>
  <td class="r"><Amount cents={f.left} whole /></td>
  {#each shownKinds as k (k)}<td class="r"><Amount cents={ofKind(f, k)} whole /></td>{/each}
  <td class="r"><Amount cents={f.invested} whole /></td>
  <td class="r"><Amount cents={f.gross} whole /></td>
  <td class="r cfp-num">{percent(f.rate)}</td>
{/snippet}

<style>
  .sheet { overflow: hidden; }
  .scroll { overflow-x: auto; }
  .tools { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--space-2); }
  .ranges { display: flex; }
  .ranges .cfp-btn + .cfp-btn { border-left: 0; }
  .ranges .on { background: var(--ice-tint); color: var(--ice); }
  .legend { display: flex; flex-wrap: wrap; gap: var(--space-1) var(--space-6); margin: 0; padding: 0; list-style: none; }
  .legend li { display: flex; align-items: center; gap: var(--space-2); }
  .line { width: 16px; height: 3px; }
  .avg { width: 16px; border-top: 2px dashed var(--ink-2); }
  .nowrap { white-space: nowrap; }
  td button { all: unset; cursor: pointer; }
  td button:hover { color: var(--ice); }
  td button:focus-visible { outline: 2px solid var(--ice); outline-offset: 2px; }
</style>
