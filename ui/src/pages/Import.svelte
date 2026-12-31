<script lang="ts">
  import { deleteImport, importHistory, type ImportBatch, type ImportResult, type Layout } from '../api';
  import { data, run } from '../data.svelte';
  import { formatAmount, formatDate, formatWhen, t } from '../i18n';
  import Amount from '../lib/Amount.svelte';
  import PayYears from '../lib/PayYears.svelte';
  import Tri from '../lib/Tri.svelte';

  let layout = $state<Layout>('wide');
  let file = $state<{ name: string; text: string } | null>(null);
  let preview = $state<ImportResult | null>(null);
  let done = $state('');
  let confirmUndo = $state<number | null>(null);

  const examples = {
    wide: 'date,TFSA,TFSA [in],TFSA [out],Chequing,Visa',
    long: 'date,account,record,amount,counterpart',
    expenses: 'date,amount,group,category,note,type,account',
    pay: 'date,source,gross,taxable_benefits,pre_tax,taxes,post_tax,take_home,type',
    room: 'account,year,total room,contributions,unused room',
  };

  async function choose(e: Event) {
    const f = (e.currentTarget as HTMLInputElement).files?.[0];
    [preview, done] = [null, ''];
    file = f ? { name: f.name, text: await f.text() } : null;
  }

  function check() {
    if (!file) return;
    const { name, text } = file;
    preview = null;
    run(async () => {
      preview = await importHistory(layout, name, text, true);
      return false;
    });
  }

  function save() {
    const { name, text } = file!;
    run(async () => {
      const r = await importHistory(layout, name, text, false);
      done = r.expenses
        ? t('import.done_expenses', { name, count: r.expenses.count })
        : r.pay
          ? t('import.done_pay', { name, count: r.pay.count })
          : r.room
            ? t('import.done_room', { name, count: r.room.years.length })
          : t('import.done', { name, check_ins: r.check_ins });
      [file, preview] = [null, null];
    });
  }

  const records = (i: ImportBatch) =>
    i.layout === 'expenses' || i.layout === 'bank'
      ? t('import.expense_count', { count: i.expenses })
      : i.layout === 'pay'
        ? t('import.pay_count', { count: i.pay })
        : i.layout === 'room'
          ? t('import.room_count', { count: i.room_years })
          : t('import.check_ins', { count: i.check_ins });
</script>

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('import.title')}</h1>
  </div>
</header>

<section class="cfp-panel">
  <div class="cfp-pad form">
    <fieldset class="cfp-field">
      <legend class="cfp-label">{t('import.layout')}</legend>
      {#each ['wide', 'long', 'expenses', 'pay', 'room'] as const as l (l)}
        <label class="choice">
          <input type="radio" name="layout" value={l} bind:group={layout} onchange={() => (preview = null)} />
          <span>{t(`import.${l}`)}</span>
        </label>
      {/each}
      <p class="cfp-caption">{t('import.example')}: <code>{examples[layout]}</code> · {t('import.docs')}</p>
    </fieldset>
    <label class="cfp-field">
      <span class="cfp-label">{t('import.file')}</span>
      <input type="file" accept=".csv,text/csv" onchange={choose} />
    </label>
    <div class="actions">
      <button class="cfp-btn" type="button" disabled={!file} onclick={check}>{t('import.preview')}</button>
      <button class="cfp-btn primary" type="button" disabled={!preview} onclick={save}>{t('import.save')}</button>
    </div>
  </div>
  {#if preview?.expenses}
    {@const e = preview.expenses}
    <div class="cfp-pad notes">
      <p>
        {t('import.result_expenses', {
          count: e.count,
          from: formatDate(preview.from!),
          to: formatDate(preview.to!),
          total: `${e.total < 0 ? '-' : ''}$${formatAmount(e.total)}`,
        })}
      </p>
    </div>
    {#if e.rows.length}
      <div class="part">
        <h2 class="cfp-heading cfp-pad">{t('import.rows')}</h2>
        <div class="scroll">
          <table class="cfp-sheet">
            <thead>
              <tr class="hdr">
                <th class="r">{t('import.col.row')}</th><th>{t('import.col.date')}</th><th>{t('import.col.category')}</th>
                <th>{t('import.col.note')}</th><th class="r">{t('import.col.amount')}</th><th>{t('import.col.reason')}</th>
              </tr>
            </thead>
            <tbody>
              {#each e.rows as r (r.row)}
                <tr>
                  <td class="r cfp-num">{r.row}</td>
                  <td>{formatDate(r.date)}</td>
                  <td>{r.group} → {r.category}</td>
                  <td>{r.note ?? ''}</td>
                  <td class="r"><Amount cents={r.cents} /></td>
                  <td>{r.reasons.map((x) => t(`import.reason.${x}`)).join(', ')}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </div>
    {/if}
    {#if e.new_categories.length}
      <div class="part">
        <h2 class="cfp-heading cfp-pad">{t('import.new_categories')}</h2>
        <div class="scroll">
          <table class="cfp-sheet">
            <thead>
              <tr class="hdr">
                <th>{t('import.col.group')}</th><th>{t('import.col.category')}</th><th>{t('import.col.type')}</th>
                <th class="r">{t('import.col.expenses')}</th><th class="r">{t('import.col.total')}</th>
              </tr>
            </thead>
            <tbody>
              {#each e.new_categories as c (`${c.group}\n${c.name}`)}
                <tr>
                  <td>{c.group}</td>
                  <td>{c.name}</td>
                  <td>{t(c.fixed ? 'import.fixed' : 'import.variable')}</td>
                  <td class="r cfp-num">{c.count}</td>
                  <td class="r"><Amount cents={c.total} /></td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </div>
    {/if}
  {:else if preview?.pay}
    {@const p = preview.pay}
    <div class="cfp-pad notes">
      <p>{t('import.result_pay', { count: p.count, from: formatDate(preview.from!), to: formatDate(preview.to!) })}</p>
    </div>
    <div class="part"><PayYears years={p.years} /></div>
    {#if p.rows.length}
      <div class="part">
        <h2 class="cfp-heading cfp-pad">{t('import.rows')}</h2>
        <div class="scroll">
          <table class="cfp-sheet">
            <thead>
              <tr class="hdr">
                <th class="r">{t('import.col.row')}</th><th>{t('pay.date')}</th><th>{t('pay.source')}</th>
                <th class="r">{t('pay.gross')}</th><th class="r">{t('pay.take_home')}</th><th>{t('import.col.reason')}</th>
              </tr>
            </thead>
            <tbody>
              {#each p.rows as r (r.row)}
                <tr>
                  <td class="r cfp-num">{r.row}</td>
                  <td>{formatDate(r.date)}</td>
                  <td>{r.source}</td>
                  <td class="r"><Amount cents={r.gross} /></td>
                  <td class="r"><Amount cents={r.take_home} /></td>
                  <td>{r.reasons.map((x) => t(`import.reason.${x}`)).join(', ')}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </div>
    {/if}
  {:else if preview?.room}
    {#if preview.room.notes.length}
      <div class="cfp-pad notes">
        {#each preview.room.notes as n (n)}<div class="cfp-note caution" role="status"><Tri /><p>{n}</p></div>{/each}
      </div>
    {/if}
    <div class="part scroll">
      <table class="cfp-sheet">
        <thead><tr class="hdr"><th>{t('col.account')}</th><th>{t('room.form.year')}</th><th class="r">{t('room.row.room')}</th><th class="r">{t('room.row.contributions')}</th><th class="r">{t('room.row.left')}</th></tr></thead>
        <tbody>
          {#each preview.room.years as y (`${y.pool} ${y.year}`)}
            <tr><td>{y.pool.toUpperCase()}</td><td class="cfp-num">{y.year}</td><td class="r"><Amount cents={y.room} /></td><td class="r"><Amount cents={y.contributions} /></td><td class="r"><Amount cents={y.room - y.contributions} /></td></tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else if preview}
    <div class="cfp-pad notes">
      <p>
        {t('import.result', {
          check_ins: preview.check_ins,
          from: formatDate(preview.from!),
          to: formatDate(preview.to!),
          balances: preview.balances,
          movements: preview.movements,
        })}
      </p>
      {#each preview.flags as f (f.message)}
        <div class="cfp-note caution" role="status"><Tri /><p>{f.message}</p></div>
      {/each}
    </div>
  {/if}
  {#if done}<div class="cfp-pad"><p>{done}</p></div>{/if}
</section>

<section class="cfp-panel">
  <header><h2 class="cfp-heading">{t('export.title')}</h2></header>
  <div class="cfp-pad export">
    <a class="cfp-btn" href="/api/export/records.csv" download>{t('export.csv')}</a>
    <span class="cfp-caption">{t('export.csv_caption')}</span>
  </div>
  <div class="cfp-pad export">
    <a class="cfp-btn" href="/api/export/expenses.csv" download>{t('export.expenses')}</a>
    <span class="cfp-caption">{t('export.expenses_caption')}</span>
  </div>
  <div class="cfp-pad export">
    <a class="cfp-btn" href="/api/export/pay.csv" download>{t('export.pay')}</a>
    <span class="cfp-caption">{t('export.pay_caption')}</span>
  </div>
  <div class="cfp-pad export">
    <a class="cfp-btn" href="/api/export" download>{t('export.json')}</a>
    <span class="cfp-caption">{t('export.json_caption')}</span>
  </div>
</section>

{#if data.imports.length}
  <section class="cfp-panel sheet">
    <header><h2 class="cfp-heading">{t('import.past')}</h2></header>
    <table class="cfp-sheet">
      <thead>
        <tr class="hdr">
          <th>{t('import.col.name')}</th><th>{t('import.col.when')}</th><th class="r">{t('import.col.records')}</th><th></th>
        </tr>
      </thead>
      <tbody>
        {#each data.imports as i (i.id)}
          <tr class:err={confirmUndo === i.id}>
            {#if confirmUndo === i.id}
              <td colspan="3">{t('import.undo_confirm', { name: i.name, records: records(i) })}</td>
              <td class="r">
                <button class="cfp-btn" type="button" onclick={() => run(() => deleteImport(i.id)).then(() => (confirmUndo = null))}>
                  {t('import.undo_yes')}
                </button>
                <button class="cfp-btn quiet" type="button" onclick={() => (confirmUndo = null)}>{t('check_in.cancel')}</button>
              </td>
            {:else}
              <td class="mono">{i.name}</td>
              <td class="cfp-caption">{formatWhen(i.imported_at)}</td>
              <td class="r cfp-num">{records(i)}</td>
              <td class="r"><button class="cfp-btn quiet" type="button" onclick={() => (confirmUndo = i.id)}>{t('import.undo')}</button></td>
            {/if}
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
{/if}

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
  }
  .choice {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }
  code,
  .mono {
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .actions {
    display: flex;
    gap: var(--space-2);
  }
  .notes {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    border-top: 1px solid var(--rule);
  }
  .part {
    border-top: 1px solid var(--rule);
  }
  .scroll {
    max-height: 420px;
    overflow: auto;
  }
  .sheet {
    overflow: hidden;
  }
  .export + .export {
    padding-top: 0;
  }
  .export {
    display: flex;
    gap: var(--space-4);
    align-items: center;
  }
</style>
