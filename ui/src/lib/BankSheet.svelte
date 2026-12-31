<!-- A bank file's rows, to sort: a category or a bill for each, or left out.
     Every choice is saved as it is made; the sorted rows become expenses with
     Save. Rows stay in view while they are being sorted, whatever is shown. -->
<script module lang="ts">
  /** What a save did: expenses saved, rows still to sort, and the saved ones' dates. */
  export type BankSaved = { name: string; saved: number; left: number; dates: string[] };
</script>

<script lang="ts">
  import { deleteImport, saveBankFile, sortBankRows, type BankFile, type BankRow, type Bills, type Category } from '../api';
  import { accountOptions, data, reload } from '../data.svelte';
  import { formatDate, t } from '../i18n';
  import AccountSelect from './AccountSelect.svelte';
  import Amount from './Amount.svelte';
  import CategoryPick from './CategoryPick.svelte';

  let { file, bills, categories, byId, changed, saved }: {
    file: BankFile;
    bills: Bills['bills'];
    categories: Category[];
    byId: Map<number, Category>;
    /** Loads the files and expenses again. */
    changed: () => Promise<void>;
    /** Told what a save did, to say so; null once something else is started. The sheet is remade after a save. */
    saved: (result: BankSaved | null) => void;
  } = $props();

  // The rows start from the file and are the user's from then on; a reload makes a new sheet.
  // svelte-ignore state_referenced_locally
  let rows = $state(file.rows);

  const sorted = (r: BankRow) => !r.skipped && (r.category_id != null || r.bill_id != null);
  const open = (r: BankRow) => !r.skipped && !sorted(r);
  const views = {
    all: () => true,
    open,
    sorted,
    skipped: (r: BankRow) => r.skipped,
    repeats: (r: BankRow) => !!r.repeats,
    money_in: (r: BankRow) => r.cents < 0,
  } as const;
  type View = keyof typeof views;
  const count = $derived(Object.fromEntries(Object.entries(views).map(([k, f]) => [k, rows.filter(f).length])) as Record<View, number>);

  const already = $derived(rows.filter((r) => r.skipped && r.repeats?.kind === 'file').length);

  let view = $state<View>('all');
  // Fixed when a view is chosen, so that a row doesn't vanish once it is sorted.
  // svelte-ignore state_referenced_locally
  let listed = $state.raw(new Set(file.rows.map((r) => r.id)));
  const FIRST = 200;
  let every = $state(false);
  const list = $derived(rows.filter((r) => listed.has(r.id)));
  const shown = $derived(every ? list : list.slice(0, FIRST));
  let selected = $state<number[]>([]);
  function show() {
    listed = new Set(rows.filter(views[view]).map((r) => r.id));
    selected = [];
    every = false;
  }

  /** Saves in the order the choices were made. */
  let queue: Promise<unknown> = Promise.resolve();
  function put(changedRows: BankRow[]) {
    data.error = '';
    const body = changedRows.map(({ id, category_id, bill_id, note, account_id, one_off, skipped }) => ({ id, category_id, bill_id, note, account_id, one_off, skipped }));
    queue = queue.then(() => sortBankRows(body)).catch(failed);
  }
  async function failed(e: unknown) {
    await changed();
    data.error = e instanceof Error ? e.message : String(e);
  }

  // 'c12' for a category, 'b3' for a bill.
  const chosen = (r: BankRow) => (r.bill_id != null ? `b${r.bill_id}` : r.category_id != null ? `c${r.category_id}` : '');
  function assign(list: BankRow[], value: string) {
    const id = Number(value.slice(1));
    for (const r of list) {
      [r.category_id, r.bill_id] = value.startsWith('b') ? [null, id] : [value ? id : null, null];
      r.skipped = false;
    }
    put(list);
  }
  function skip(list: BankRow[], on: boolean) {
    for (const r of list) r.skipped = on;
    put(list);
  }

  const picked = $derived(rows.filter((r) => selected.includes(r.id)));
  /** Applies to the selected rows, then clears the selection. */
  function bulk(action: (list: BankRow[]) => void) {
    action(picked);
    show();
  }

  let busy = $state(false);
  let discarding = $state(false);
  async function act(action: () => Promise<unknown>) {
    data.error = '';
    saved(null);
    busy = true;
    await queue;
    try {
      if (!data.error) {
        await action();
        await changed();
        await reload();
      }
    } catch (e) {
      data.error = e instanceof Error ? e.message : String(e);
    }
    busy = false;
  }

  const save = () => act(async () => {
    const dates = rows.filter(sorted).map((r) => r.date);
    saved({ name: file.name, dates, ...(await saveBankFile(file.id)) });
  });

  const billName = (id: number) => {
    const b = bills.find((x) => x.id === id);
    return b ? `${byId.get(b.category_id)?.name}${b.note ? `, ${b.note}` : ''}` : '';
  };
  function repeats(r: BankRow) {
    const x = r.repeats!;
    if (x.kind === 'file') return t('bank.repeats_file');
    if (x.kind === 'bill') return t('bank.repeats_bill', { name: billName(x.bill_id) });
    return t('bank.repeats_expense', { name: `${byId.get(x.category_id)?.name}${x.note ? `, ${x.note}` : ''}`, date: formatDate(x.date) });
  }
</script>

<section class="cfp-panel sheet">
  <header>
    <h2 class="cfp-heading name">{file.name}</h2>
    <span class="cfp-meta tools">
      <select class="cfp-input" aria-label={t('bank.show')} bind:value={view} onchange={show}>
        {#each Object.keys(views) as View[] as v (v)}<option value={v}>{t(`bank.view.${v}`)} ({count[v]})</option>{/each}
      </select>
      {#if count.open || count.sorted}
        <button class="cfp-btn primary" type="button" disabled={busy || !count.sorted} onclick={save}>{t(count.sorted === 1 ? 'bank.save_one' : 'bank.save', { n: count.sorted })}</button>
      {:else}
        <button class="cfp-btn primary" type="button" disabled={busy} onclick={save}>{t('bank.finish')}</button>
      {/if}
      <button class="cfp-btn quiet" type="button" onclick={() => (discarding = true)}>{t('bank.discard')}</button>
    </span>
  </header>
  <p class="cfp-pad cfp-caption hint">{t('bank.instructions')}{#if already}{' '}{t(already === 1 ? 'bank.already_one' : 'bank.already', { n: already })}{/if}</p>
  {#if discarding}
    <div class="bar err">
      <span>{t(file.saved ? 'bank.discard_saved' : 'bank.discard_confirm', { name: file.name, n: file.saved })}</span>
      <button class="cfp-btn" type="button" disabled={busy} onclick={() => act(() => deleteImport(file.id))}>{t('bank.discard_yes')}</button>
      <button class="cfp-btn quiet" type="button" onclick={() => (discarding = false)}>{t('accounts.cancel')}</button>
    </div>
  {/if}
  {#if picked.length}
    <div class="bar picked">
      <b>{t('bank.selected', { n: picked.length })}</b>
      <CategoryPick value="" {bills} {billName} {categories} label={t('bank.sort_selected')} pick={(v) => v && bulk((l) => assign(l, v))} />
      <button class="cfp-btn" type="button" onclick={() => bulk((l) => skip(l, true))}>{t('bank.skip')}</button>
      <button class="cfp-btn" type="button" onclick={() => bulk((l) => skip(l, false))}>{t('bank.unskip')}</button>
      <button class="cfp-btn quiet" type="button" onclick={() => (selected = [])}>{t('bank.clear')}</button>
    </div>
  {/if}
  <div class="scroll">
    <table class="cfp-sheet">
      <thead>
        <tr class="hdr">
          <th><input type="checkbox" aria-label={t('bank.select_all')} checked={shown.length > 0 && shown.every((r) => selected.includes(r.id))}
            onchange={(e) => (selected = e.currentTarget.checked ? shown.map((r) => r.id) : [])} /></th>
          <th>{t('expenses.date')}</th><th>{t('bank.label')}</th><th class="r">{t('expenses.amount')}</th><th>{t('bank.category')}</th>
          <th>{t('expenses.note')}</th><th>{t('expenses.account')}</th><th>{t('expenses.one_off')}</th><th></th>
        </tr>
      </thead>
      <tbody>
        {#each shown as r (r.id)}
          <tr class:flag={r.repeats && open(r)} class:skipped={r.skipped}>
            <td><input type="checkbox" aria-label="{t('bank.select')}, {r.label}" value={r.id} bind:group={selected} /></td>
            <td class="nowrap">{formatDate(r.date)}</td>
            <td class="label">{r.label}{#if r.repeats && (!r.skipped || r.repeats.kind === 'file')}<span class="cfp-caption">{repeats(r)}</span>{/if}</td>
            <td class="r"><Amount cents={r.cents} /></td>
            <td>
              <CategoryPick value={chosen(r)} {bills} {billName} {categories} label={r.label} disabled={r.skipped} pick={(v) => assign([r], v)} />
            </td>
            <td>
              {#if r.bill_id != null}{bills.find((b) => b.id === r.bill_id)?.note ?? ''}
              {:else}<input class="cfp-input note" aria-label="{t('expenses.note')}, {r.label}" disabled={r.skipped} value={r.note ?? ''}
                onchange={(e) => { r.note = e.currentTarget.value.trim() || null; put([r]); }} />{/if}
            </td>
            <td class="account"><AccountSelect cell label="{t('expenses.account')}, {r.label}" disabled={r.skipped} bind:value={() => r.account_id ?? null, (v) => (r.account_id = v)} onchange={() => put([r])}
              options={[{ value: null, label: t('expenses.no_account') }, ...accountOptions()]} /></td>
            <td><input type="checkbox" aria-label="{t('expenses.one_off')}, {r.label}" disabled={r.skipped} bind:checked={r.one_off} onchange={() => put([r])} /></td>
            <td class="r"><button class="cfp-btn quiet" type="button" onclick={() => skip([r], !r.skipped)}>{t(r.skipped ? 'bank.unskip' : 'bank.skip')}</button></td>
          </tr>
        {:else}
          <tr><td colspan="9" class="cfp-caption">{t('bank.none')}</td></tr>
        {/each}
        {#if shown.length < list.length}
          <tr><td colspan="9"><button class="cfp-btn quiet" type="button" onclick={() => (every = true)}>{t('expenses.show_all', { n: list.length })}</button></td></tr>
        {/if}
      </tbody>
    </table>
  </div>
</section>

<style>
  .sheet { overflow: hidden; }
  .scroll { overflow-x: auto; }
  .hint { margin: 0; }
  .name { overflow-wrap: anywhere; }
  .tools { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--space-2); }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2); padding: var(--space-2) var(--space-4); border-top: 1px solid var(--rule); }
  .bar.err { background: var(--debit-tint); }
  .bar.picked { position: sticky; top: 0; z-index: 1; background: var(--ice-tint); }
  td, th { padding: var(--space-1) var(--space-2); }
  .label { min-width: 130px; overflow-wrap: anywhere; }
  .label span { display: block; }
  .note { width: 104px; }
  .account { min-width: 116px; }
  .nowrap { white-space: nowrap; }
  .skipped td { color: var(--ink-3); background: var(--paper); }
</style>
