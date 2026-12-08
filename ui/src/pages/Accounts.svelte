<script lang="ts">
  import { setLoan, updateAccount, type AccountColour, type LoanDetails } from '../api';
  import { data, groups, liability, run } from '../data.svelte';
  import { formatAmount, formatDate, t } from '../i18n';
  import { centsToInput, parseCents } from '../money';
  import Amount from '../lib/Amount.svelte';
  import AddAccountRow from '../lib/AddAccountRow.svelte';
  import ColourPicker from '../lib/ColourPicker.svelte';
  import Swatch from '../lib/Swatch.svelte';
  import ProfilePanel from '../lib/ProfilePanel.svelte';

  const today = new Date().toLocaleDateString('en-CA');
  const nw = $derived(data.nw!);

  let editing = $state<{ id: number; name: string; share: number; colour: AccountColour } | null>(null);

  let loanEdit = $state<{ id: number; rate: string; payment: string; frequency: LoanDetails['frequency']; compounding: LoanDetails['compounding'] } | null>(null);
  const loanOf = (id: number) => data.loans.find((l) => l.account_id === id)?.details;

  function editLoan(id: number) {
    const d = loanOf(id);
    loanEdit = { id, rate: d?.rate_pct ?? '', payment: d ? centsToInput(d.payment) : '', frequency: d?.frequency ?? 'monthly', compounding: d?.compounding ?? 'semi_annual' };
  }

  function saveLoan(e: SubmitEvent) {
    e.preventDefault();
    const { id, rate, payment, frequency, compounding } = loanEdit!;
    const cents = parseCents(payment);
    if (cents === null) {
      data.error = t('check_in.bad_amount', { value: payment });
      return;
    }
    run(() => setLoan(id, { rate_pct: rate.trim(), payment: cents, frequency, compounding })).then(() => (loanEdit = data.error ? loanEdit : null));
  }

  function save(e: SubmitEvent) {
    e.preventDefault();
    const { id, name, share, colour } = editing!;
    run(() => updateAccount(id, { name, share_pct: share, colour })).then(() => (editing = data.error ? editing : null));
  }
</script>

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('accounts.title')}</h1>
  </div>
</header>

<section class="cfp-panel sheet">
  <table class="cfp-sheet">
    <thead>
      <tr class="hdr">
        <th>{t('col.account')}</th>
        <th>{t('col.type')}</th>
        <th class="r">{t('col.share')}</th>
        <th class="r">{t('col.balance')}</th>
        <th>{t('col.as_of')}</th>
      </tr>
    </thead>
    <tbody>
      {#each groups as g (g.label)}
        {@const lines = nw.accounts.filter((l) => g.kinds.includes(l.account.kind))}
        {#if lines.length}
          <tr class="grp"><td colspan="5">{t(g.label)}</td></tr>
          {#each lines as l (l.account.id)}
            {@const a = l.account}
            {#if editing?.id === a.id}
              <tr class="sel">
                <td colspan="5">
                  <form class="edit" onsubmit={save}>
                    <ColourPicker bind:value={editing.colour} />
                    <input class="cfp-input grow" aria-label={t('accounts.name')} required bind:value={editing.name} />
                    <input class="cfp-input num share" type="number" min="1" max="100" aria-label={t('col.share')} required bind:value={editing.share} />
                    <span class="cfp-caption">%</span>
                    <button class="cfp-btn primary" type="submit">{t('accounts.save')}</button>
                    <button class="cfp-btn quiet" type="button" onclick={() => (editing = null)}>{t('accounts.cancel')}</button>
                  </form>
                </td>
              </tr>
            {:else}
              <tr>
                <td>
                  <Swatch colour={a.colour} />{a.name}
                  <button class="cfp-btn quiet small" type="button" onclick={() => (editing = { id: a.id, name: a.name, share: a.share_pct, colour: a.colour })}>
                    {t('accounts.edit')}
                  </button>
                </td>
                <td class="cfp-caption">
                  {t(`kind.${a.kind}`)}
                  {#if a.kind === 'loan'}
                    {@const d = loanOf(a.id)}
                    {#if d}· {t('loan.summary', { rate: d.rate_pct, payment: formatAmount(d.payment), frequency: t(`loan.frequency.${d.frequency}`).toLowerCase() })}{/if}
                    <button class="cfp-btn quiet small" type="button" onclick={() => editLoan(a.id)}>{t('loan.details')}</button>
                  {/if}
                </td>
                <td class="r cfp-num">{a.share_pct}%</td>
                <td class="r"><Amount cents={l.balance ? (liability(a.kind) ? -l.balance.cents : l.balance.cents) : null} /></td>
                <td class="cfp-caption">{l.balance ? formatDate(l.balance.as_of) : '—'}</td>
              </tr>
            {/if}
            {#if loanEdit?.id === a.id}
              <tr class="sel">
                <td colspan="5">
                  <form class="edit" onsubmit={saveLoan}>
                    <label class="cfp-field"><span class="cfp-label">{t('loan.rate')}</span>
                      <span class="cfp-affix rate"><input inputmode="decimal" required bind:value={loanEdit.rate} /><span class="unit">%</span></span></label>
                    <label class="cfp-field"><span class="cfp-label">{t('loan.payment')}</span>
                      <span class="cfp-affix"><span>$</span><input inputmode="decimal" required bind:value={loanEdit.payment} /></span></label>
                    <label class="cfp-field"><span class="cfp-label">{t('loan.frequency')}</span>
                      <select class="cfp-input" bind:value={loanEdit.frequency}>
                        {#each ['monthly', 'semi_monthly', 'biweekly', 'weekly'] as const as f (f)}<option value={f}>{t(`loan.frequency.${f}`)}</option>{/each}
                      </select></label>
                    <label class="cfp-field"><span class="cfp-label">{t('loan.compounding')}</span>
                      <select class="cfp-input" bind:value={loanEdit.compounding}>
                        {#each ['semi_annual', 'monthly'] as const as c (c)}<option value={c}>{t(`loan.compounding.${c}`)}</option>{/each}
                      </select></label>
                    <button class="cfp-btn primary" type="submit">{t('accounts.save')}</button>
                    <button class="cfp-btn quiet" type="button" onclick={() => (loanEdit = null)}>{t('accounts.cancel')}</button>
                  </form>
                </td>
              </tr>
            {/if}
          {/each}
        {/if}
      {/each}
      <AddAccountRow date={today} />
    </tbody>
  </table>
</section>

<ProfilePanel />

<style>
  .sheet {
    overflow: hidden;
  }
  .edit {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }
  .grow {
    flex: 1;
    max-width: 360px;
  }
  .share {
    width: 64px;
  }
  .rate {
    width: 100px;
  }
  .unit {
    border-right: 0 !important;
    border-left: 1px solid var(--rule);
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
