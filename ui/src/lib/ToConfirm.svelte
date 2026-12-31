<!-- Expenses that bills filled in, to confirm as they are or at another amount. -->
<script lang="ts">
  import { confirmExpense, deleteExpense, type Category, type Expense } from '../api';
  import { data } from '../data.svelte';
  import { formatDate, t } from '../i18n';
  import { centsToInput, parseCents } from '../money';

  let { expenses, byId, act }: {
    expenses: Expense[];
    byId: Map<number, Category>;
    act: (action: () => Promise<unknown>) => Promise<boolean>;
  } = $props();

  /** Amounts typed over, by expense id. */
  let typed = $state<Record<number, string>>({});

  function confirm(list: Expense[]) {
    const amounts: [number, number][] = [];
    for (const e of list) {
      const cents = typed[e.id] === undefined ? e.cents : parseCents(typed[e.id]);
      if (cents === null) {
        data.error = t('check_in.bad_amount', { value: typed[e.id] });
        return;
      }
      amounts.push([e.id, cents]);
    }
    // Oldest first, so that a bill keeps its latest amount.
    act(async () => {
      for (const [id, cents] of amounts.reverse()) await confirmExpense(id, cents);
    });
  }
</script>

<section class="cfp-panel sheet">
  <header>
    <h2 class="cfp-heading">{t('bills.to_confirm')}</h2>
    {#if expenses.length > 1}<button class="cfp-btn primary" type="button" onclick={() => confirm(expenses)}>{t('bills.confirm_all')}</button>{/if}
  </header>
  <table class="cfp-sheet">
    <tbody>
      {#each expenses as e (e.id)}
        {@const c = byId.get(e.category_id)}
        <tr class="flag">
          <td class="nowrap">{formatDate(e.date)}</td>
          <td class="wide"><span class="group">{c?.group} →</span> {c?.name}{e.note ? `, ${e.note}` : ''}</td>
          <td class="r nowrap">
            <form onsubmit={(x) => (x.preventDefault(), confirm([e]))}>
              <input class="cfp-input num" inputmode="decimal" aria-label="{t('expenses.amount')}, {c?.name}"
                value={typed[e.id] ?? centsToInput(e.cents)} oninput={(x) => (typed[e.id] = x.currentTarget.value)} />
              <button class="cfp-btn" type="submit">{t('bills.confirm')}</button>
              <button class="cfp-btn quiet" type="button" onclick={() => act(() => deleteExpense(e.id))}>{t('check_in.delete')}</button>
            </form>
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</section>

<style>
  .sheet { overflow: hidden; }
  .wide { width: 100%; }
  .group { color: var(--ink-3); }
  .nowrap { white-space: nowrap; }
  form { display: flex; justify-content: flex-end; align-items: center; gap: var(--space-2); }
  input { width: 110px; }
</style>
