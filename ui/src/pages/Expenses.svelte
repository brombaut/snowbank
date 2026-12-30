<script lang="ts">
  import { addExpense, deleteExpense, fillBills, getBills, getCategories, getExpenses, getSpending, markOneOff, updateExpense, type Bills, type Category, type Expense, type ExpenseEntry, type Spending } from '../api';
  import { byGroup } from '../categories';
  import { data, run } from '../data.svelte';
  import { formatAmount, formatDate, formatMonthYear, t } from '../i18n';
  import Amount from '../lib/Amount.svelte';
  import BillSheet from '../lib/BillSheet.svelte';
  import CategorySheet from '../lib/CategorySheet.svelte';
  import ExpenseForm from '../lib/ExpenseForm.svelte';
  import SpendingComparison from '../lib/SpendingComparison.svelte';
  import SpendingSummary from '../lib/SpendingSummary.svelte';
  import { search } from '../search';
  import Tabs from '../lib/Tabs.svelte';
  import ToConfirm from '../lib/ToConfirm.svelte';

  /** '' for the overview, 'list', 'bills' or 'categories'. */
  let { view }: { view: string } = $props();
  const list = $derived(view === 'list');
  /** The views of expenses themselves, with their period and category. */
  const records = $derived(view === '' || list);
  let expenses = $state.raw<Expense[]>([]);
  let categories = $state.raw<Category[]>([]);
  let bills = $state.raw<Bills>({ bills: [], suggested: [] });
  let loaded = $state(false);

  /** What the dates start with: '' for all, '2026' or '2026-11'. */
  let period = $state('');
  /** 'all', 'g:Food' for a group, or a category id. */
  let filter = $state('all');
  /** Words to find among all expenses, whatever the period and category. */
  let typed = $state('');
  const searching = $derived(list && typed.trim() !== '');
  type Column = 'date' | 'category' | 'note' | 'account' | 'cents';
  let sort = $state<{ by: Column; up: boolean }>({ by: 'date', up: false });
  /** Rows shown until the rest is asked for. */
  const FIRST = 200;
  let every = $state(false);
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
  const listed = $derived(searching ? search(expenses, typed, byId, accountName) : expenses.filter((e) => e.date.startsWith(period) && inFilter(e.category_id)));
  /** Sorted; expenses come newest first, which ties keep. Empty text goes last. */
  const shown = $derived.by(() => {
    const { by, up } = sort;
    if (by === 'date') return up ? listed.toReversed() : listed;
    if (by === 'cents') return listed.toSorted((a, b) => (up ? 1 : -1) * (a.cents - b.cents));
    const text = (e: Expense) => {
      const c = byId.get(e.category_id);
      return by === 'category' ? `${c?.group} ${c?.name}` : by === 'note' ? (e.note ?? '') : accountName(e.account_id);
    };
    const keys = new Map(listed.map((e) => [e.id, text(e)]));
    return listed.toSorted((a, b) => {
      const [x, y] = [keys.get(a.id)!, keys.get(b.id)!];
      return x && y ? (up ? 1 : -1) * compare(x, y) : Number(!x) - Number(!y);
    });
  });
  // A different list starts from its first rows again.
  $effect(() => {
    void [typed, period, filter];
    every = false;
  });
  const compare = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true }).compare;
  /** Sorts by a column, text from A and the rest from the newest or largest; again to reverse. */
  const sortBy = (by: Column) => (sort = { by, up: sort.by === by ? !sort.up : by !== 'date' && by !== 'cents' });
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
            <span class="group">{c?.group} →</span> {c?.name}{#if !e.confirmed}<span class="cfp-caption">, {t('bills.to_confirm')}</span>{/if}{#if e.one_off}<span class="cfp-caption">, {t('expenses.one_off')}</span>{/if}
            <button class="cfp-btn quiet small" type="button" onclick={() => ([editing, deleting] = [key, null])}>{t('accounts.edit')}</button>
            <button class="cfp-btn quiet small" type="button" onclick={() => act(() => markOneOff([e.id], !e.one_off))}>{t(e.one_off ? 'expenses.not_one_off' : 'expenses.one_off')}</button>
          </td>
          <td class="note">{e.note ?? ''}</td>
          <td>{accountName(e.account_id)}</td>
          <td class="r"><Amount cents={e.cents} /></td>
        </tr>
      {/if}
    {/each}
{/snippet}

{#snippet head(sorts: boolean)}
  <thead>
    <tr class="hdr">
      {#each [['date', 'expenses.date'], ['category', 'expenses.category'], ['note', 'expenses.note'], ['account', 'expenses.account'], ['cents', 'expenses.amount']] as const as [by, name] (by)}
        {@const on = sorts && sort.by === by}
        <th class:r={by === 'cents'} aria-sort={on ? (sort.up ? 'ascending' : 'descending') : undefined}>
          {#if sorts}<button class="sort" type="button" onclick={() => sortBy(by)}>{t(name)}<span class="arrow" class:on aria-hidden="true">{on && sort.up ? '↑' : '↓'}</span></button>{:else}{t(name)}{/if}
        </th>
      {/each}
    </tr>
  </thead>
{/snippet}

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('expenses.title')}</h1>
  </div>
  <div class="tools">
    {#if records && expenses.length}
      {#if list}<input class="cfp-input find" type="search" autocomplete="off" placeholder={t('expenses.search')} aria-label={t('expenses.search')} bind:value={typed} />{/if}
      <select class="cfp-input" aria-label={t('expenses.category')} disabled={searching} bind:value={filter}>
        <option value="all">{t('expenses.all_categories')}</option>
        {#each byGroup(categories) as [group, list] (group)}
          <optgroup label={group}>
            <option value="g:{group}">{t('expenses.all_of', { name: group })}</option>
            {#each list as c (c.id)}<option value={String(c.id)}>{c.name}</option>{/each}
          </optgroup>
        {/each}
      </select>
      <select class="cfp-input" aria-label={t('expenses.period')} disabled={searching} bind:value={period}>
        <option value="">{t('expenses.all_dates')}</option>
        {#each months as [year, list] (year)}
          <optgroup label={year}>
            <option value={year}>{t('expenses.all_of', { name: year })}</option>
            {#each [...list] as m (m)}<option value={m}>{formatMonthYear(`${m}-01`)}</option>{/each}
          </optgroup>
        {/each}
      </select>
    {/if}
    {#if records && !adding}
      <button class="cfp-btn primary" type="button" onclick={() => ([adding, editing, deleting] = [true, null, null])}>{t('expenses.add')}</button>
    {/if}
  </div>
</header>
<Tabs page="expenses" on={view} tabs={[
  { path: '', name: t('tab.overview') }, { path: 'list', name: t('expenses.view.list') },
  { path: 'bills', name: t('expenses.view.bills') }, { path: 'categories', name: t('expenses.view.categories') },
]} />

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
      {#if fresh.length}<table class="cfp-sheet">{@render head(false)}<tbody>{@render rows(fresh, 'new')}</tbody></table>{/if}
    </section>
  {/if}
  {#if unconfirmed.length && !searching}<ToConfirm expenses={unconfirmed} {byId} {act} />{/if}
  {#if !list && report}
    <SpendingSummary {report} {period} choose={(p) => (period = p)} {ranges} bind:months={months_shown} />
    {#if !/^\d+$/.test(filter)}
      {#key filter}<SpendingComparison {report} month={period.length === 7} open={filter !== 'all'} pick={(id) => { filter = String(id); location.hash = '#/expenses/list'; }} />{/key}
    {/if}
  {/if}
  {#if list || !expenses.length}
  <section class="cfp-panel sheet">
    <header><h2 class="cfp-heading">{t(searching ? 'expenses.found' : 'expenses.title')}</h2>
      {#if (searching || filter !== 'all') && shown.length}
        {@const all = shown.every((e) => e.one_off)}
        <button class="cfp-btn quiet marks" type="button" onclick={() => act(() => markOneOff(shown.map((e) => e.id), !all))}>{t(all ? 'expenses.unmark_all' : 'expenses.mark_all')}</button>
      {/if}
      <span class="cfp-meta">
        <span><span class="cfp-label">{t('expenses.title')}</span> <span class="cfp-num">{shown.length}</span></span>
        <span><span class="cfp-label">{t('expenses.total')}</span> <Amount cents={shown.reduce((a, e) => a + e.cents, 0)} /></span>
      </span>
    </header>
    <table class="cfp-sheet">
      {@render head(true)}
      <tbody>
        {@render rows(every ? shown : shown.slice(0, FIRST), 'list')}
        {#if !every && shown.length > FIRST}
          <tr><td colspan="5"><button class="cfp-btn quiet" type="button" onclick={() => (every = true)}>{t('expenses.show_all', { n: shown.length })}</button></td></tr>
        {/if}
        {#if !shown.length}
          <tr><td colspan="5" class="cfp-caption">{t(searching ? 'expenses.none_found' : 'expenses.empty')}</td></tr>
        {/if}
      </tbody>
    </table>
  </section>
  {/if}
{/if}

<style>
  .sheet {
    overflow: hidden;
  }
  .tools {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  .marks {
    margin-left: auto;
    margin-right: var(--space-4);
  }
  .find {
    width: 150px;
  }
  .tools select {
    max-width: 140px;
  }
  .sort {
    all: unset;
    cursor: pointer;
    white-space: nowrap;
  }
  .sort:focus-visible {
    outline: 2px solid var(--ice);
    outline-offset: 2px;
  }
  .arrow {
    margin-left: var(--space-1);
    visibility: hidden;
  }
  .r .sort {
    display: inline-flex;
    flex-direction: row-reverse;
  }
  .r .arrow {
    margin: 0 var(--space-1) 0 0;
  }
  .arrow.on {
    visibility: visible;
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
