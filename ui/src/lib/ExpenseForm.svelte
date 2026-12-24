<!-- One expense's fields in a sheet row, to add one or edit one. Adding keeps
     the row open with the same date and category, ready for the next. -->
<script lang="ts">
  import type { Category, Expense, ExpenseEntry } from '../api';
  import { data } from '../data.svelte';
  import { t } from '../i18n';
  import { centsToInput, parseCents } from '../money';
  import CategoryOptions from './CategoryOptions.svelte';
  import DateInput from './DateInput.svelte';

  let { expense, categories, save, close, remove }: {
    expense?: Expense;
    categories: Category[];
    /** Resolves to whether it was saved. */
    save: (e: ExpenseEntry) => Promise<boolean>;
    close: () => void;
    remove?: () => void;
  } = $props();

  // The fields start from the expense and are the user's from then on.
  // svelte-ignore state_referenced_locally
  const start = expense;
  let date = $state(start?.date ?? new Date().toLocaleDateString('en-CA'));
  let amount = $state(start ? centsToInput(start.cents) : '');
  let category = $state<number | ''>(start?.category_id ?? '');
  let note = $state(start?.note ?? '');
  let account = $state<number | null>(start?.account_id ?? null);
  let amountInput: HTMLInputElement;
  const focus = (el: HTMLInputElement) => el.focus();

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    const cents = parseCents(amount);
    if (cents === null) {
      data.error = t('check_in.bad_amount', { value: amount });
      return;
    }
    const saved = await save({ date, cents, category_id: Number(category), note: note.trim() || null, account_id: account });
    if (saved && !start) {
      [amount, note] = ['', ''];
      amountInput.focus();
    }
  }
</script>

<form onsubmit={submit}>
  <span class="date"><DateInput bind:value={date} label={t('expenses.date')} /></span>
  <input class="cfp-input num amount" use:focus bind:this={amountInput} bind:value={amount} inputmode="decimal" required
    placeholder={t('expenses.amount')} aria-label={t('expenses.amount')} />
  <select class="cfp-input" aria-label={t('expenses.category')} required bind:value={category}>
    <option value="" disabled>{t('expenses.category')}</option>
    <CategoryOptions {categories} />
  </select>
  <input class="cfp-input grow" placeholder={t('expenses.note')} aria-label={t('expenses.note')} bind:value={note} />
  <select class="cfp-input" aria-label={t('expenses.account')} bind:value={account}>
    <option value={null}>{t('expenses.no_account')}</option>
    {#each data.nw?.accounts ?? [] as l (l.account.id)}<option value={l.account.id}>{l.account.name}</option>{/each}
  </select>
  <button class="cfp-btn primary" type="submit">{t(start ? 'accounts.save' : 'expenses.add')}</button>
  {#if remove}<button class="cfp-btn quiet" type="button" onclick={remove}>{t('check_in.delete')}</button>{/if}
  <button class="cfp-btn quiet" type="button" onclick={close}>{t(start ? 'accounts.cancel' : 'expenses.done')}</button>
</form>

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
  }
  .date {
    width: 116px;
  }
  .amount {
    width: 110px;
  }
  .grow {
    flex: 1;
    min-width: 160px;
  }
</style>
