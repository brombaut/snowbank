<!-- One expense's fields, to add one or edit one. Adding keeps the form open on
     the same date, ready for the next: a note used before brings its category,
     and the categories used most lately are buttons under the fields. -->
<script lang="ts">
  import type { Category, Expense, ExpenseEntry } from '../api';
  import { data } from '../data.svelte';
  import { t } from '../i18n';
  import { centsToInput, parseCents } from '../money';
  import CategoryOptions from './CategoryOptions.svelte';
  import DateInput from './DateInput.svelte';

  let { expense, history = [], categories, save, close, remove }: {
    expense?: Expense;
    /** Recorded expenses, newest first, for notes and categories used before. */
    history?: Expense[];
    categories: Category[];
    /** Resolves to whether it was saved. */
    save: (e: ExpenseEntry) => Promise<boolean>;
    /** Closes the form when editing; adding is closed from its panel. */
    close?: () => void;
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
  let oneOff = $state(start?.one_off ?? false);
  /** Whether the user chose the category, which a note then leaves alone. */
  let chosen = $state(!!start);
  let saving = false;
  let amountInput: HTMLInputElement;
  let submitButton: HTMLButtonElement;
  const uid = $props.id();
  const focus = (el: HTMLInputElement) => el.focus();

  /** Notes used before, as last written, with their category then; newest first. */
  const notes = $derived.by(() => {
    const m = new Map<string, { note: string; category: number }>();
    for (const e of history) {
      const key = e.note?.toLowerCase();
      if (key && !m.has(key)) m.set(key, { note: e.note!, category: e.category_id });
    }
    return m;
  });
  /** The varying categories used most in the last 300 expenses. */
  const frequent = $derived.by(() => {
    const n = new Map<number, number>();
    for (const e of history.slice(0, 300)) n.set(e.category_id, (n.get(e.category_id) ?? 0) + 1);
    return categories.filter((c) => !c.fixed && n.has(c.id)).sort((a, b) => n.get(b.id)! - n.get(a.id)!).slice(0, 10);
  });

  function noted() {
    if (!chosen) category = notes.get(note.trim().toLowerCase())?.category ?? '';
  }

  function choose(id: number) {
    [category, chosen] = [id, true];
    submitButton.focus();
  }

  function moveDay(by: number) {
    const d = new Date(`${date}T00:00:00Z`);
    if (Number.isNaN(d.getTime())) return;
    d.setUTCDate(d.getUTCDate() + by);
    date = d.toISOString().slice(0, 10);
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (saving) return;
    const cents = parseCents(amount);
    if (cents === null) {
      data.error = t('check_in.bad_amount', { value: amount });
      return;
    }
    saving = true;
    const saved = await save({ date, cents, category_id: Number(category), note: note.trim() || null, account_id: account, one_off: oneOff });
    saving = false;
    if (saved && !start) {
      [amount, note, category, chosen, oneOff] = ['', '', '', false, false];
      amountInput.focus();
    }
  }
</script>

<form onsubmit={submit}>
  <span class="date">
    {#if !start}<button class="cfp-btn" type="button" aria-label={t('expenses.day_before')} onclick={() => moveDay(-1)}>−</button>{/if}
    <span class="day"><DateInput bind:value={date} label={t('expenses.date')} /></span>
    {#if !start}<button class="cfp-btn" type="button" aria-label={t('expenses.day_after')} onclick={() => moveDay(1)}>+</button>{/if}
  </span>
  <input class="cfp-input num amount" use:focus bind:this={amountInput} bind:value={amount} inputmode="decimal" required
    placeholder={t('expenses.amount')} aria-label={t('expenses.amount')} />
  <input class="cfp-input grow" list="{uid}-notes" autocomplete="off" placeholder={t('expenses.note')} aria-label={t('expenses.note')} bind:value={note} oninput={noted} />
  <datalist id="{uid}-notes">
    {#each notes.values() as n (n.note)}<option value={n.note}></option>{/each}
  </datalist>
  <select class="cfp-input" aria-label={t('expenses.category')} required bind:value={category} onchange={() => (chosen = true)}>
    <option value="" disabled>{t('expenses.category')}</option>
    <CategoryOptions {categories} />
  </select>
  <select class="cfp-input" aria-label={t('expenses.account')} bind:value={account}>
    <option value={null}>{t('expenses.no_account')}</option>
    {#each data.nw?.accounts ?? [] as l (l.account.id)}<option value={l.account.id}>{l.account.name}</option>{/each}
  </select>
  <label class="once"><input type="checkbox" bind:checked={oneOff} />{t('expenses.one_off')}</label>
  <button class="cfp-btn primary" type="submit" bind:this={submitButton}>{t(start ? 'accounts.save' : 'expenses.add')}</button>
  {#if remove}<button class="cfp-btn quiet" type="button" onclick={remove}>{t('check_in.delete')}</button>{/if}
  {#if close}<button class="cfp-btn quiet" type="button" onclick={close}>{t('accounts.cancel')}</button>{/if}
  {#if !start && frequent.length}
    <div class="frequent">
      {#each frequent as c (c.id)}
        <button class="cfp-btn" class:on={category === c.id} type="button" aria-pressed={category === c.id} onclick={() => choose(c.id)}>{c.name}</button>
      {/each}
    </div>
  {/if}
</form>

<style>
  form,
  .frequent {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
  }
  .frequent {
    width: 100%;
  }
  .frequent .cfp-btn {
    height: 26px;
    font-size: 13px;
  }
  .once {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    white-space: nowrap;
  }
  .once input {
    accent-color: var(--ice);
  }
  .on {
    background: var(--ice-tint);
    color: var(--ice);
  }
  .date {
    display: flex;
  }
  .day {
    width: 116px;
  }
  .date .cfp-btn {
    padding: 0 var(--space-2);
  }
  .amount {
    width: 110px;
  }
  .grow {
    flex: 1;
    min-width: 160px;
  }
</style>
