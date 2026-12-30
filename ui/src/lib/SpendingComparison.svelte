<!-- Each group's spending in the period as a bar, with a mark at what it is
     compared with: the average month on the chart for a month, the year before for a
     year. A group opens to its categories. -->
<script lang="ts">
  import type { Figures, Spending } from '../api';
  import { formatSpan, formatWhole, t } from '../i18n';
  import Amount from './Amount.svelte';

  let { report: r, month, open: startOpen, pick }: {
    report: Spending;
    month: boolean;
    open: boolean;
    /** Shows a category's expenses. */
    pick: (category_id: number) => void;
  } = $props();

  let toggled = $state<Record<string, boolean>>({});
  const isOpen = (g: string) => toggled[g] ?? startOpen;

  const average = $derived(t(month && r.partial ? 'spending.average_so_far' : 'spending.average'));
  const basis = (f: Figures) => (month ? f.average : f.previous);
  const compared = $derived(basis(r.total) != null);
  const max = $derived(Math.max(1, ...r.groups.flatMap((g) => [g.figures.amount, basis(g.figures) ?? 0])));
  const pct = (cents: number) => `${(Math.max(0, cents) / max) * 100}%`;
  const difference = (f: Figures) => f.amount - (basis(f) ?? 0);
</script>

{#snippet cells(f: Figures)}
  <td class="chart">
    <div class="bar">
      <b style:width={pct(f.amount)}></b>
      {#if compared}<i style:left={pct(basis(f) ?? 0)}></i>{/if}
    </div>
  </td>
  <td class="r"><Amount cents={f.amount} whole /></td>
  {#if r.total.previous != null}<td class="r"><Amount cents={f.previous} whole /></td>{/if}
  {#if r.total.average != null}<td class="r"><Amount cents={f.average} whole /></td>{/if}
  {#if compared}
    {@const d = Math.round(difference(f) / 100) * 100}
    <td class="r cfp-num"><span class:is-less={d < 0} class:is-more={d > 0}>{d === 0 ? '—' : t(d > 0 ? 'spending.more' : 'spending.less', { amount: formatWhole(d) })}</span></td>
  {/if}
{/snippet}

<section class="cfp-panel sheet">
  <header>
    <h2 class="cfp-heading">{t('spending.by_category')}</h2>
    {#if compared}<span class="key"><i></i>{month ? average : t('spending.year_before')}</span>{/if}
  </header>
  <table class="cfp-sheet">
    <thead>
      <tr class="hdr">
        <th>{t('expenses.category')}</th>
        <th></th>
        <th class="r">{formatSpan(r.from, r.to)}</th>
        {#if r.previous_from && r.previous_to}<th class="r">{formatSpan(r.previous_from, r.previous_to)}</th>{/if}
        {#if r.total.average != null}<th class="r">{average}</th>{/if}
        {#if compared}<th class="r">{t(month ? 'spending.vs_average' : 'spending.vs_year')}</th>{/if}
      </tr>
    </thead>
    <tbody>
      {#each r.groups as g (g.group)}
        <tr class="group">
          <td>
            <button type="button" aria-expanded={isOpen(g.group)} onclick={() => (toggled[g.group] = !isOpen(g.group))}>
              <span class="mark" class:down={isOpen(g.group)}></span>{g.group}
            </button>
          </td>
          {@render cells(g.figures)}
        </tr>
        {#if isOpen(g.group)}
          {#each g.categories as c (c.category_id)}
            <tr class="category"><td><button type="button" onclick={() => pick(c.category_id)}>{c.name}</button></td>{@render cells(c.figures)}</tr>
          {/each}
        {/if}
      {/each}
      <tr class="total">
        <td>{t(r.one_off ? 'spending.regular' : 'expenses.total')}</td><td></td>
        <td class="r"><Amount cents={r.total.amount} whole /></td>
        {#if r.total.previous != null}<td class="r"><Amount cents={r.total.previous} whole /></td>{/if}
        {#if r.total.average != null}<td class="r"><Amount cents={r.total.average} whole /></td>{/if}
        {#if compared}
          {@const d = Math.round(difference(r.total) / 100) * 100}
          <td class="r cfp-num"><span class:is-less={d < 0} class:is-more={d > 0}>{d === 0 ? '—' : t(d > 0 ? 'spending.more' : 'spending.less', { amount: formatWhole(d) })}</span></td>
        {/if}
      </tr>
      {#if r.one_off}
        {@const rest = Number(r.total.previous != null) + Number(r.total.average != null) + Number(compared)}
        <tr><td>{t('spending.one_off')}</td><td></td><td class="r"><Amount cents={r.one_off} whole /></td>{#if rest}<td colspan={rest}></td>{/if}</tr>
        <tr class="total"><td>{t('expenses.total')}</td><td></td><td class="r"><Amount cents={r.spent} whole /></td>{#if rest}<td colspan={rest}></td>{/if}</tr>
      {/if}
    </tbody>
  </table>
</section>

<style>
  .sheet { overflow: hidden; }
  .chart { width: 32%; }
  .bar { position: relative; height: 12px; }
  .bar b { position: absolute; inset: 0 auto 0 0; background: var(--chart-spent); }
  .category .bar { height: 8px; }
  .category .bar b { background: var(--chart-spent-mid); }
  .bar i { position: absolute; top: -4px; bottom: -4px; width: 2px; margin-left: -1px; background: var(--ink); }
  .key { display: flex; align-items: center; gap: var(--space-2); }
  .key i { width: 2px; height: 16px; background: var(--ink); }
  td button { all: unset; cursor: pointer; }
  .group button { font-weight: 600; }
  .category button { text-decoration: underline; text-decoration-color: var(--rule-strong); text-underline-offset: 3px; }
  td button:hover { color: var(--ice); }
  td button:focus-visible { outline: 2px solid var(--ice); outline-offset: 2px; }
  .mark { display: inline-block; margin-right: var(--space-2); border: 4px solid transparent; border-left: 6px solid var(--ink-3); border-right: 0; }
  .mark.down { transform: rotate(90deg); }
  .category td { color: var(--ink-2); }
  .category td:first-child { padding-left: 34px; }
  td.r, td:first-child { white-space: nowrap; }
</style>
