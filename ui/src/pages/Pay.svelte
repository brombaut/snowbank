<script lang="ts">
  import { addPay, deletePay, getPay, getPayReport, getPayYears, updatePay, type Pay, type PayEntry, type PayReport, type YearPay } from '../api';
  import { data, run } from '../data.svelte';
  import { formatAmount, formatDate, t } from '../i18n';
  import Amount from '../lib/Amount.svelte';
  import PayForm from '../lib/PayForm.svelte';
  import PaySummary from '../lib/PaySummary.svelte';
  import PayYears from '../lib/PayYears.svelte';

  let pay = $state.raw<Pay[]>([]);
  let years = $state.raw<YearPay[]>([]);
  let loaded = $state(false);
  /** '' for all, or '2026'. */
  let year = $state('');
  let adding = $state(false);
  let editing = $state<number | null>(null);
  let deleting = $state<number | null>(null);

  const cols = ['gross', 'taxable_benefits', 'pre_tax', 'taxes', 'post_tax', 'take_home'] as const;

  async function load() {
    [pay, years] = await Promise.all([getPay(), getPayYears()]);
    if (year && !years.some((y) => String(y.year) === year)) year = '';
  }

  // Opens on the latest year with pay.
  run(async () => {
    await load();
    year = String(years[0]?.year ?? '');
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

  let report = $state.raw<PayReport | null>(null);
  // The figures for the year shown, again whenever a record changes.
  $effect(() => {
    if (!loaded || !pay.length) {
      report = null;
      return;
    }
    let current = true;
    getPayReport(year).then(
      (r) => current && (report = r),
      (e) => current && (data.error = String(e.message ?? e)),
    );
    return () => (current = false);
  });

  const shown = $derived(pay.filter((p) => p.date.startsWith(year)));

  /** Saves, then shows the pay if the year shown would leave it out. */
  async function save(p: PayEntry, action: () => Promise<unknown>) {
    const ok = await act(action);
    if (ok && !p.date.startsWith(year)) year = p.date.slice(0, 4);
    return ok;
  }
</script>

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('pay.title')}</h1>
  </div>
  {#if years.length}
    <select class="cfp-input" aria-label={t('pay.year')} bind:value={year}>
      <option value="">{t('pay.all_years')}</option>
      {#each years as y (y.year)}<option value={String(y.year)}>{y.year}</option>{/each}
    </select>
  {/if}
</header>

{#if loaded}
  {#if report}<PaySummary {report} years={!year} />{/if}
  {#if years.length}
    <section class="cfp-panel sheet">
      <header><h2 class="cfp-heading">{t('pay.by_year')}</h2></header>
      <div class="scroll"><PayYears {years} /></div>
    </section>
  {/if}
  <section class="cfp-panel sheet">
    <header><h2 class="cfp-heading">{t('pay.title')}</h2><span class="cfp-num">{shown.length}</span></header>
    <div class="scroll">
      <table class="cfp-sheet">
        <thead>
          <tr class="hdr">
            <th>{t('pay.date')}</th><th>{t('pay.source')}</th>
            {#each cols as c (c)}<th class="r">{t(`pay.${c}`)}</th>{/each}
          </tr>
        </thead>
        <tbody>
          <tr class="add" class:open={adding}>
            <td colspan="8">
              {#if adding}
                <PayForm last={pay.find((p) => p.kind === 'pay')} save={(p) => save(p, () => addPay(p))} close={() => (adding = false)} />
              {:else}
                <button class="cfp-btn quiet" type="button" onclick={() => ([adding, editing, deleting] = [true, null, null])}>+ {t('pay.add')}</button>
              {/if}
            </td>
          </tr>
          {#each shown as p (p.id)}
            {#if editing === p.id}
              <tr class="sel">
                <td colspan="8">
                  <PayForm pay={p} save={(x) => save(x, () => updatePay(p.id, x))} close={() => (editing = null)}
                    remove={() => ([editing, deleting] = [null, p.id])} />
                </td>
              </tr>
            {:else if deleting === p.id}
              <tr class="err">
                <td colspan="6">{t('pay.delete_confirm', { source: p.source, amount: formatAmount(p.take_home), date: formatDate(p.date) })}</td>
                <td class="r nowrap" colspan="2">
                  <button class="cfp-btn" type="button" onclick={() => act(() => deletePay(p.id)).then((ok) => ok && (deleting = null))}>{t('pay.delete_yes')}</button>
                  <button class="cfp-btn quiet" type="button" onclick={() => (deleting = null)}>{t('accounts.cancel')}</button>
                </td>
              </tr>
            {:else}
              <tr>
                <td class="nowrap">{formatDate(p.date)}</td>
                <td class="source">
                  {p.source}
                  {#if p.kind === 'other'}<span class="kind">{t('pay.type.other')}</span>{/if}
                  <button class="cfp-btn quiet small" type="button" onclick={() => ([adding, editing, deleting] = [false, p.id, null])}>{t('accounts.edit')}</button>
                </td>
                {#each cols as c (c)}<td class="r"><Amount cents={p[c]} /></td>{/each}
              </tr>
            {/if}
          {:else}
            <tr><td colspan="8" class="cfp-caption">{t('pay.empty')}</td></tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>
{/if}

<style>
  .sheet {
    overflow: hidden;
  }
  .scroll {
    overflow-x: auto;
  }
  .add.open td {
    background: var(--paper);
  }
  .kind {
    color: var(--ink-3);
    margin-left: var(--space-2);
  }
  .source {
    position: relative;
    min-width: 120px;
  }
  .nowrap {
    white-space: nowrap;
  }
  .small {
    height: 22px;
    font-size: 12px;
    position: absolute;
    right: var(--space-2);
    top: 50%;
    transform: translateY(-50%);
    background: var(--sheet);
    visibility: hidden;
  }
  tr:hover .small,
  .small:focus-visible {
    visibility: visible;
  }
</style>
