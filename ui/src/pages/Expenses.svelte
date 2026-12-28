<script lang="ts">
  import { addExpense, deleteExpense, fillBills, getBills, getCategories, getExpenses, getSpending, updateExpense, type Bills, type Category, type Expense, type ExpenseEntry, type Spending } from '../api';
  import { byGroup } from '../categories';
  import { data, run } from '../data.svelte';
  import { formatAmount, formatDate, formatMonthYear, t } from '../i18n';
  import Amount from '../lib/Amount.svelte';
  import BillSheet from '../lib/BillSheet.svelte';
  import CategorySheet from '../lib/CategorySheet.svelte';
  import ExpenseForm from '../lib/ExpenseForm.svelte';
  import SpendingComparison from '../lib/SpendingComparison.svelte';
  import SpendingSummary from '../lib/SpendingSummary.svelte';
  import ToConfirm from '../lib/ToConfirm.svelte';

  let view = $state<'expenses' | 'bills' | 'categories'>('expenses');
  let expenses = $state.raw<Expense[]>([]);
  let categories = $state.raw<Category[]>([]);
  let bills = $state.raw<Bills>({ bills: [], suggested: [] });
  let loaded = $state(false);

  /** What the dates start with: '' for all, '2026' or '2026-11'. */
  let period = $state('');
  /** 'all', 'g:Food' for a group, or a category id. */
  let filter = $state('all');
  let adding = $state(false);
  /** Ids added while the form is open. */
  let added = $state.raw<number[]>([]);
  /** The list and id of the row being edited or deleted. */
  let editing = $state<string | null>(null);
  let deleting = $state<string | null>(null);

  /** The latest month with expenses, which come newest first. */
  const latest = () => expenses[0]?.date.slice(0, 7) ?? '';

  async function load() {
    await fillBills();
    [categories, expenses, bills] = await Promise.all([getCategories(), getExpenses(), getBills()]);
  }

  // Opens on the latest month with expenses.
  run(async () => {
    await load();
    period = latest();
    loaded = true;
    return false;
  });

  /** Runs an API action and reloads this page's records, which no other page's figures use. */
  async function act(action: () => Promise<unknown>) {
    await run(async () => {
      await action();
      await load();
      return false;
    });
    return !data.error;
  }

  const byId = $derived(new Map(categories.map((c) => [c.id, c])));
  const accountName = (id: number | null | undefined) => data.nw?.accounts.find((l) => l.account.id === id)?.account.name ?? '';
  const counts = $derived.by(() => {
    const m = new Map<number, number>();
    for (const e of expenses) m.set(e.category_id, (m.get(e.category_id) ?? 0) + 1);
    return m;
  });
  /** Year -> its months with expenses, newest first. */
  const months = $derived.by(() => {
    const m = new Map<string, Set<string>>();
    for (const { date } of expenses) m.set(date.slice(0, 4), (m.get(date.slice(0, 4)) ?? new Set()).add(date.slice(0, 7)));
    return [...m];
  });

  const inFilter = (id: number) => filter === 'all' || filter === String(id) || filter === `g:${byId.get(id)?.group}`;
  const shown = $derived(expenses.filter((e) => e.date.startsWith(period) && inFilter(e.category_id)));
  const fresh = $derived(added.flatMap((id) => expenses.find((e) => e.id === id) ?? []));
  const unconfirmed = $derived(expenses.filter((e) => !e.confirmed));
  const signed = (cents: number) => (cents < 0 ? '-' : '') + formatAmount(cents);

  // A period with nothing left falls back to the latest month, a category that
  // no longer exists to all.
  $effect(() => {
    if (!loaded) return;
    if (period && !expenses.some((e) => e.date.startsWith(period))) period = latest();
    if (filter !== 'all' && !categories.some((c) => inFilter(c.id))) filter = 'all';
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
  // The figures for the period and category shown, again whenever a record changes.
  $effect(() => {
    if (!loaded || !expenses.length) {
      report = null;
      return;
    }
    let current = true;
    getSpending(period, filter, months_shown).then(
      (r) => current && (report = r),
      (e) => current && (data.error = String(e.message ?? e)),
    );
    return () => (current = false);
  });

  /** Shows a saved expense if the period or category shown would leave it out. */
  function reveal(e: ExpenseEntry) {
    if (!e.date.startsWith(period)) period = e.date.slice(0, 7);
    if (!inFilter(e.category_id)) filter = 'all';
  }

  async function add(e: ExpenseEntry) {
    const ok = await act(async () => {
      const { id } = await addExpense(e);
      added = [id, ...added];
    });
    if (ok) reveal(e);
    return ok;
  }

  async function update(id: number, e: ExpenseEntry) {
    const ok = await act(() => updateExpense(id, e));
    if (ok) {
      editing = null;
      reveal(e);
    }
    return ok;
  }
</script>

<!-- `where` tells apart an expense shown in two lists. -->
{#snippet rows(list: Expense[], where: string)}
    {#each list as e (e.id)}
      {@const key = `${where} ${e.id}`}
      {@const c = byId.get(e.category_id)}
      {#if editing === key}
        <tr class="sel">
          <td colspan="5">
            <ExpenseForm expense={e} {categories} history={expenses} save={(x) => update(e.id, x)} close={() => (editing = null)}
              remove={() => ([editing, deleting] = [null, key])} />
          </td>
        </tr>
      {:else if deleting === key}
        <tr class="err">
          <td colspan="4">{t('expenses.delete_confirm', { category: c?.name ?? '', amount: signed(e.cents), date: formatDate(e.date) })}</td>
          <td class="r nowrap">
            <button class="cfp-btn" type="button" onclick={() => act(() => deleteExpense(e.id)).then((ok) => ok && (deleting = null))}>{t('expenses.delete_yes')}</button>
            <button class="cfp-btn quiet" type="button" onclick={() => (deleting = null)}>{t('accounts.cancel')}</button>
          </td>
        </tr>
      {:else}
        <tr>
          <td class="nowrap">{formatDate(e.date)}</td>
          <td>
            <span class="group">{c?.group} →</span> {c?.name}{#if !e.confirmed}<span class="cfp-caption">, {t('bills.to_confirm')}</span>{/if}
            <button class="cfp-btn quiet small" type="button" onclick={() => ([editing, deleting] = [key, null])}>{t('accounts.edit')}</button>
          </td>
          <td class="note">{e.note ?? ''}</td>
          <td>{accountName(e.account_id)}</td>
          <td class="r"><Amount cents={e.cents} /></td>
        </tr>
      {/if}
    {/each}
{/snippet}

{#snippet head()}
  <thead>
    <tr class="hdr">
      <th>{t('expenses.date')}</th><th>{t('expenses.category')}</th><th>{t('expenses.note')}</th>
      <th>{t('expenses.account')}</th><th class="r">{t('expenses.amount')}</th>
    </tr>
  </thead>
{/snippet}

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('expenses.title')}</h1>
  </div>
  <div class="tools">
    {#if view === 'expenses' && expenses.length}
      <select class="cfp-input" aria-label={t('expenses.category')} bind:value={filter}>
        <option value="all">{t('expenses.all_categories')}</option>
        {#each byGroup(categories) as [group, list] (group)}
          <optgroup label={group}>
            <option value="g:{group}">{t('expenses.all_of', { name: group })}</option>
            {#each list as c (c.id)}<option value={String(c.id)}>{c.name}</option>{/each}
          </optgroup>
        {/each}
      </select>
      <select class="cfp-input" aria-label={t('expenses.period')} bind:value={period}>
        <option value="">{t('expenses.all_dates')}</option>
        {#each months as [year, list] (year)}
          <optgroup label={year}>
            <option value={year}>{t('expenses.all_of', { name: year })}</option>
            {#each [...list] as m (m)}<option value={m}>{formatMonthYear(`${m}-01`)}</option>{/each}
          </optgroup>
        {/each}
      </select>
    {/if}
    <div class="views">
      {#each ['expenses', 'bills', 'categories'] as const as v (v)}
        <button class="cfp-btn" class:on={view === v} type="button" aria-pressed={view === v} onclick={() => (view = v)}>{t(`expenses.view.${v}`)}</button>
      {/each}
    </div>
    {#if view === 'expenses' && !adding}
      <button class="cfp-btn primary" type="button" onclick={() => ([adding, editing, deleting] = [true, null, null])}>{t('expenses.add')}</button>
    {/if}
  </div>
</header>

{#if loaded && view === 'categories'}
  <CategorySheet {categories} {counts} {act} />
{:else if loaded && view === 'bills'}
  <BillSheet {bills} {categories} {byId} {act} />
{:else if loaded}
  {#if adding}
    <section class="cfp-panel sheet">
      <header><h2 class="cfp-heading">{t('expenses.new')}</h2>
        <button class="cfp-btn quiet" type="button" onclick={() => ([adding, added] = [false, []])}>{t('expenses.done')}</button>
      </header>
      <div class="entry"><ExpenseForm {categories} history={expenses} save={add} /></div>
      {#if fresh.length}<table class="cfp-sheet">{@render head()}<tbody>{@render rows(fresh, 'new')}</tbody></table>{/if}
    </section>
  {/if}
  {#if unconfirmed.length}<ToConfirm expenses={unconfirmed} {byId} {act} />{/if}
  {#if report}
    <SpendingSummary {report} {period} choose={(p) => (period = p)} {ranges} bind:months={months_shown} />
    {#if !/^\d+$/.test(filter)}
      {#key filter}<SpendingComparison {report} month={period.length === 7} open={filter !== 'all'} />{/key}
    {/if}
  {/if}
  <section class="cfp-panel sheet">
    <header><h2 class="cfp-heading">{t('expenses.title')}</h2><span class="cfp-num">{shown.length}</span></header>
    <table class="cfp-sheet">
      {@render head()}
      <tbody>
        {@render rows(shown, 'list')}
        {#if !shown.length}
          <tr><td colspan="5" class="cfp-caption">{t('expenses.empty')}</td></tr>
        {/if}
      </tbody>
    </table>
  </section>
{/if}

<style>
  .sheet {
    overflow: hidden;
  }
  .tools,
  .views {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  .views {
    flex-wrap: nowrap;
    gap: 0;
  }
  .views .cfp-btn + .cfp-btn {
    border-left: 0;
  }
  .views .on {
    background: var(--ice-tint);
    color: var(--ice);
  }
  .entry {
    padding: var(--space-3) var(--space-4);
  }
  .group {
    color: var(--ink-3);
  }
  .note {
    overflow-wrap: anywhere;
  }
  .nowrap {
    white-space: nowrap;
  }
  .small {
    height: 22px;
    font-size: 12px;
    margin-left: var(--space-2);
    visibility: hidden;
  }
  tr:hover .small,
  .small:focus-visible {
    visibility: visible;
  }
</style>
