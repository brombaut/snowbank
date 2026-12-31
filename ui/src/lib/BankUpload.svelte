<!-- Adds a bank's CSV file: which column holds what, with its rows as they
     will be read. The columns start from the last file with this header. -->
<script lang="ts">
  import { addBankFile, type BankColumns, type BankFileResult } from '../api';
  import { accountOptions, data } from '../data.svelte';
  import { formatDate, t } from '../i18n';
  import AccountSelect from './AccountSelect.svelte';
  import Amount from './Amount.svelte';

  let { added }: {
    /** Called once the file's rows are there to sort. */
    added: () => Promise<void>;
  } = $props();

  let file = $state<{ name: string; text: string } | null>(null);
  let read = $state<BankFileResult | null>(null);
  let columns = $state<BankColumns | null>(null);
  let account = $state<number | null>(null);
  let saving = $state(false);
  let input: HTMLInputElement;

  async function choose() {
    const f = input.files?.[0];
    [file, read, columns] = [null, null, null];
    if (!f) return;
    const bytes = await f.arrayBuffer();
    let text: string;
    // Some banks still write accents the old Windows way.
    try { text = new TextDecoder('utf-8', { fatal: true }).decode(bytes); } catch { text = new TextDecoder('windows-1252').decode(bytes); }
    file = { name: f.name, text };
    await check();
  }

  async function check() {
    data.error = '';
    try {
      read = await addBankFile({ ...file!, columns }, true);
      columns = read.columns;
    } catch (e) {
      data.error = e instanceof Error ? e.message : String(e);
    }
  }

  async function save() {
    data.error = '';
    saving = true;
    try {
      await addBankFile({ ...file!, columns, account_id: account }, false);
      [file, read, columns, input.value] = [null, null, null, ''];
      await added();
    } catch (e) {
      data.error = e instanceof Error ? e.message : String(e);
    }
    saving = false;
  }

  /** Sets, adds or, with '', removes one of the label's columns. */
  function setLabel(i: number, value: string) {
    columns!.labels.splice(i, 1, ...(value === '' ? [] : [Number(value)]));
    check();
  }

  const name = (c: { name?: string | null; sample: string }, i: number) => `${c.name ?? t('bank.column', { n: i + 1 })}${c.sample ? t('bank.example', { value: c.sample.length > 24 ? `${c.sample.slice(0, 24)}…` : c.sample }) : ''}`;
</script>

{#snippet column(key: 'date' | 'amount' | 'money_in', label: string)}
  <label class="cfp-field">
    <span class="cfp-label">{label}</span>
    <select class="cfp-input" bind:value={columns![key]} onchange={check}>
      {#if key === 'money_in'}<option value={null}>{t('bank.same_column')}</option>{/if}
      {#each read!.file_columns as c, i (i)}<option value={i}>{name(c, i)}</option>{/each}
    </select>
  </label>
{/snippet}

<section class="cfp-panel sheet">
  <header><h2 class="cfp-heading">{t('bank.add')}</h2></header>
  <div class="cfp-pad fields">
    <label class="cfp-field">
      <span class="cfp-label">{t('bank.file')}</span>
      <input type="file" accept=".csv,.txt,text/csv" bind:this={input} onchange={choose} />
    </label>
    {#if read && columns}
      <div class="cfp-field"><span class="cfp-label">{t('bank.from_account')}</span>
        <AccountSelect label={t('bank.from_account')} bind:value={account} options={[{ value: null, label: t('expenses.no_account') }, ...accountOptions()]} />
      </div>
    {/if}
  </div>
  {#if read && columns}
    <p class="cfp-pad step"><b>{t('bank.columns')}</b></p>
    <div class="cfp-pad fields">
      {@render column('date', t('expenses.date'))}
      {#if read.date_formats.length > 1}
        <label class="cfp-field">
          <span class="cfp-label">{t('bank.date_order')}</span>
          <select class="cfp-input" bind:value={columns.date_format} onchange={check}>
            {#each read.date_formats as f (f)}<option value={f}>{t(f.indexOf('%m') < f.indexOf('%d') ? 'bank.month_first' : 'bank.day_first')}</option>{/each}
          </select>
        </label>
      {/if}
      <!-- The label can join several columns; the last menu adds one. -->
      <div class="cfp-field">
        <span class="cfp-label">{t('bank.label')}</span>
        <div class="labels">
          {#each [...columns.labels, null] as chosen, i (i)}
            <select class="cfp-input" aria-label="{t('bank.label')} {i + 1}" value={chosen} onchange={(e) => setLabel(i, e.currentTarget.value)}>
              {#if chosen === null}<option value={null}>{t('bank.add_column')}</option>{:else if columns.labels.length > 1}<option value="">{t('bank.remove_column')}</option>{/if}
              {#each read.file_columns as c, n (n)}{#if n === chosen || !columns.labels.includes(n)}<option value={n}>{name(c, n)}</option>{/if}{/each}
            </select>
          {/each}
        </div>
      </div>
      {@render column('amount', t(columns.money_in == null ? 'expenses.amount' : 'bank.money_out'))}
      {@render column('money_in', t('bank.money_in'))}
      {#if columns.money_in == null}
        <label class="check"><input type="checkbox" bind:checked={columns.spent_negative} onchange={check} />{t('bank.spent_negative')}</label>
      {/if}
    </div>
    {#if read.problem}
      <div class="cfp-pad"><div class="cfp-note caution" role="status">{read.problem}</div></div>
    {:else}
      <p class="cfp-pad step"><b>{t('bank.check', { n: read.count })}</b> <span class="cfp-caption">{t('bank.found', { from: formatDate(read.from!), to: formatDate(read.to!) })}</span></p>
      <div class="scroll"><table class="cfp-sheet">
        <thead><tr class="hdr"><th>{t('expenses.date')}</th><th>{t('bank.label')}</th><th class="r">{t('bank.money_out')}</th><th class="r">{t('bank.money_in')}</th></tr></thead>
        <tbody>
          {#each read.rows as r, i (i)}
            <tr>
              <td class="nowrap">{formatDate(r.date)}</td><td>{r.label}</td>
              <td class="r">{#if r.cents >= 0}<Amount cents={r.cents} />{/if}</td><td class="r">{#if r.cents < 0}<Amount cents={-r.cents} />{/if}</td>
            </tr>
          {/each}
        </tbody>
      </table></div>
      <div class="cfp-pad fields last">
        <button class="cfp-btn primary" type="button" disabled={saving} onclick={save}>{t('bank.add_rows', { n: read.count })}</button>
        <span class="cfp-caption end">{t('bank.next')}</span>
      </div>
    {/if}
  {/if}
</section>

<style>
  .sheet { overflow: hidden; }
  .fields { display: flex; flex-wrap: wrap; gap: var(--space-4); align-items: flex-end; }
  .fields:not(:first-of-type, .last) { padding-top: 0; }
  .step { margin: 0; border-top: 1px solid var(--rule); }
  .scroll { max-height: 420px; overflow: auto; border-top: 1px solid var(--rule); border-bottom: 1px solid var(--rule); }
  .fields select { width: 230px; }
  .labels { display: flex; flex-wrap: wrap; gap: var(--space-2); }
  .check { display: flex; align-items: center; gap: var(--space-2); height: 32px; }
  .end { align-self: center; }
  .nowrap { white-space: nowrap; }
</style>
