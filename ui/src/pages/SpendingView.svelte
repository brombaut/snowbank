<!-- A view of Cash flow: what was spent, by month and by category. -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import { fillBills, getCategories, getExpenses, getSpending, type Category, type Expense, type Spending } from '../api';
  import { data, run } from '../data.svelte';
  import { t } from '../i18n';
  import SpendingComparison from '../lib/SpendingComparison.svelte';
  import SpendingFilter from '../lib/SpendingFilter.svelte';
  import SpendingSummary from '../lib/SpendingSummary.svelte';

  let { tabs }: { tabs: Snippet } = $props();

  let expenses = $state.raw<Expense[]>([]);
  let categories = $state.raw<Category[]>([]);
  let loaded = $state(false);
  /** What the dates start with: '' for all, '2026' or '2026-11'. */
  let period = $state('');
  /** 'all', 'g:Food' for a group, or a category id. */
  let filter = $state('all');

  // Opens on the latest month with expenses.
  run(async () => {
    await fillBills();
    [categories, expenses] = await Promise.all([getCategories(), getExpenses()]);
    period = expenses[0]?.date.slice(0, 7) ?? '';
    loaded = true;
    return false;
  });

  /** How many months the chart shows; all is more than anyone has. */
  const ALL = 1200;
  let months_shown = $state(12);
  /** Months from the first expense to the last. */
  const recorded = $derived.by(() => {
    if (!expenses.length) return 0;
    const n = (d: string) => Number(d.slice(0, 4)) * 12 + Number(d.slice(5, 7));
    return n(expenses[0].date) - n(expenses[expenses.length - 1].date) + 1;
  });
  /** The ranges that show less than everything, then all. */
  const ranges = $derived(
    recorded <= 12
      ? []
      : [
          ...([[12, 'chart.range_1y'], [24, 'chart.range_2y'], [36, 'chart.range_3y'], [60, 'chart.range_5y']] as const).filter(([n]) => n < recorded),
          [ALL, 'chart.range_all'] as const,
        ],
  );

  let report = $state.raw<Spending | null>(null);
  // The figures for the period and category shown.
  $effect(() => {
    if (!loaded || !expenses.length) return;
    let current = true;
    getSpending(period, filter, months_shown).then(
      (r) => current && (report = r),
      (e) => current && (data.error = String(e.message ?? e)),
    );
    return () => (current = false);
  });
</script>

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('flow.title')}</h1>
  </div>
  {#if expenses.length}<div class="tools"><SpendingFilter {expenses} {categories} bind:period bind:filter /></div>{/if}
</header>
{@render tabs()}

{#if report}
  <SpendingSummary {report} {period} choose={(p) => (period = p)} {ranges} bind:months={months_shown} />
  {#if !/^\d+$/.test(filter)}
    {#key filter}<SpendingComparison {report} month={period.length === 7} open={filter !== 'all'} pick={(id) => (location.hash = `#/expenses/list/${period || 'all'}/${id}`)} />{/key}
  {/if}
{:else if loaded && !expenses.length}
  <p class="cfp-caption">{t('expenses.empty')}</p>
{/if}

<style>
  .tools { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--space-2); }
</style>
