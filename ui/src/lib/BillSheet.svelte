<!-- Recurring bills: add, edit, delete, and ones the expenses suggest. -->
<script lang="ts">
  import { addBill, deleteBill, updateBill, type Bills, type BillEntry, type Category } from '../api';
  import { accountOptions, data } from '../data.svelte';
  import { formatDate, t } from '../i18n';
  import { centsToInput, parseCents } from '../money';
  import Amount from './Amount.svelte';
  import AccountSelect from './AccountSelect.svelte';
  import Swatch from './Swatch.svelte';
  import CategoryOptions from './CategoryOptions.svelte';
  import DateInput from './DateInput.svelte';

  let { bills, categories, byId, act }: {
    bills: Bills;
    categories: Category[];
    byId: Map<number, Category>;
    act: (action: () => Promise<unknown>) => Promise<boolean>;
  } = $props();

  type Fields = { id: number | null; category: number | ''; note: string; account: number | null; amount: string; months: number; next: string };
  let editing = $state<Fields | null>(null);
  let deleting = $state<number | null>(null);
  const focus = (el: HTMLSelectElement) => el.focus();
  const every = [1, 2, 3, 6, 12] as const;

  const blank = (): Fields => ({ id: null, category: '', note: '', account: null, amount: '', months: 1, next: new Date().toLocaleDateString('en-CA') });
  const fieldsOf = (b: Bills['bills'][number]): Fields => ({
    id: b.id, category: b.category_id, note: b.note ?? '', account: b.account_id ?? null, amount: centsToInput(b.cents), months: b.months, next: b.next,
  });

  async function save(e: SubmitEvent) {
    e.preventDefault();
    const f = editing!;
    const cents = parseCents(f.amount);
    if (cents === null) {
      data.error = t('check_in.bad_amount', { value: f.amount });
      return;
    }
    const body: BillEntry = { category_id: Number(f.category), note: f.note.trim() || null, account_id: f.account, cents, months: f.months, next: f.next };
    if (await act(() => (f.id === null ? addBill(body) : updateBill(f.id, body)))) editing = null;
  }

  const addAll = () => act(async () => {
    for (const b of bills.suggested) await addBill(b);
  });
</script>

{#snippet fields(f: Fields)}
  <form onsubmit={save}>
    <select class="cfp-input" use:focus aria-label={t('expenses.category')} required bind:value={f.category}>
      <option value="" disabled>{t('expenses.category')}</option>
      <CategoryOptions {categories} />
    </select>
    <input class="cfp-input grow" placeholder={t('expenses.note')} aria-label={t('expenses.note')} bind:value={f.note} />
    <input class="cfp-input num amount" inputmode="decimal" required placeholder={t('expenses.amount')} aria-label={t('expenses.amount')} bind:value={f.amount} />
    <select class="cfp-input" aria-label={t('bills.every')} bind:value={f.months}>
      {#each every as n (n)}<option value={n}>{t(`bills.every_${n}`)}</option>{/each}
    </select>
    <label class="next"><span class="cfp-label">{t('bills.next')}</span><span class="date"><DateInput bind:value={f.next} label={t('bills.next')} /></span></label>
    <AccountSelect label={t('expenses.account')} bind:value={f.account} options={[{ value: null, label: t('expenses.no_account') }, ...accountOptions()]} />
    <button class="cfp-btn primary" type="submit">{t(f.id === null ? 'bills.add' : 'accounts.save')}</button>
    {#if f.id !== null}<button class="cfp-btn quiet" type="button" onclick={() => ([editing, deleting] = [null, f.id])}>{t('check_in.delete')}</button>{/if}
    <button class="cfp-btn quiet" type="button" onclick={() => (editing = null)}>{t('accounts.cancel')}</button>
  </form>
{/snippet}

{#snippet name(b: { category_id: number })}
  {@const c = byId.get(b.category_id)}
  <span class="group">{c?.group} →</span> {c?.name}
{/snippet}

<!-- Everything after the category, in the form's order. -->
{#snippet rest(b: Omit<BillEntry, 'category_id'>)}
  {@const a = data.nw?.accounts.find((l) => l.account.id === b.account_id)?.account}
  <td class="note">{b.note ?? ''}</td>
  <td class="r"><Amount cents={b.cents} /></td>
  <td class="nowrap">{every.includes(b.months as 1) ? t(`bills.every_${b.months as 1}`) : t('bills.every_n', { n: b.months })}</td>
  <td class="nowrap">{formatDate(b.next)}</td>
  <td>{#if a}<Swatch colour={a.colour} />{a.name}{/if}</td>
{/snippet}

{#snippet head()}
  <thead>
    <tr class="hdr"><th>{t('expenses.category')}</th><th>{t('expenses.note')}</th><th class="r">{t('expenses.amount')}</th><th>{t('bills.every')}</th><th>{t('bills.next')}</th><th>{t('expenses.account')}</th></tr>
  </thead>
{/snippet}

<section class="cfp-panel sheet">
  <header><h2 class="cfp-heading">{t('bills.title')}</h2><span class="cfp-num">{bills.bills.length}</span></header>
  <table class="cfp-sheet">
    {@render head()}
    <tbody>
      <tr class="add" class:open={editing?.id === null}>
        <td colspan="6">
          {#if editing?.id === null}
            {@render fields(editing)}
          {:else}
            <button class="cfp-btn quiet" type="button" onclick={() => ([editing, deleting] = [blank(), null])}>+ {t('bills.add')}</button>
          {/if}
        </td>
      </tr>
      {#each bills.bills as b (b.id)}
        {#if editing?.id === b.id}
          <tr class="sel"><td colspan="6">{@render fields(editing)}</td></tr>
        {:else if deleting === b.id}
          <tr class="err">
            <td colspan="4">{t('bills.delete_confirm', { name: byId.get(b.category_id)?.name ?? '' })}</td>
            <td class="r nowrap" colspan="2">
              <button class="cfp-btn" type="button" onclick={() => act(() => deleteBill(b.id)).then((ok) => ok && (deleting = null))}>{t('bills.delete_yes')}</button>
              <button class="cfp-btn quiet" type="button" onclick={() => (deleting = null)}>{t('accounts.cancel')}</button>
            </td>
          </tr>
        {:else}
          <tr>
            <td>{@render name(b)} <button class="cfp-btn quiet small hover" type="button" onclick={() => ([editing, deleting] = [fieldsOf(b), null])}>{t('accounts.edit')}</button></td>
            {@render rest(b)}
          </tr>
        {/if}
      {:else}
        <tr><td colspan="6" class="cfp-caption">{t('bills.empty')}</td></tr>
      {/each}
    </tbody>
  </table>
</section>

{#if bills.suggested.length}
  <section class="cfp-panel sheet">
    <header>
      <h2 class="cfp-heading">{t('bills.suggested')}</h2>
      {#if bills.suggested.length > 1}<button class="cfp-btn primary" type="button" onclick={addAll}>{t('bills.add_all')}</button>{/if}
    </header>
    <table class="cfp-sheet">
      {@render head()}
      <tbody>
        {#each bills.suggested as b (`${b.category_id} ${b.note}`)}
          <tr>
            <td>{@render name(b)} <button class="cfp-btn small" type="button" onclick={() => act(() => addBill(b))}>{t('bills.add')}</button></td>
            {@render rest(b)}
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
{/if}

<style>
  .sheet { overflow: hidden; }
  form { display: flex; flex-wrap: wrap; gap: var(--space-2); align-items: center; }
  .grow { flex: 1; min-width: 140px; }
  .amount { width: 110px; }
  .next { display: flex; align-items: center; gap: var(--space-2); }
  .date { width: 116px; }
  .add.open td { background: var(--paper); }
  .group { color: var(--ink-3); }
  .note { overflow-wrap: anywhere; }
  .nowrap { white-space: nowrap; }
  .small { height: 22px; font-size: 12px; margin-left: var(--space-2); }
  .hover { visibility: hidden; }
  tr:hover .hover, .hover:focus-visible { visibility: visible; }
</style>
