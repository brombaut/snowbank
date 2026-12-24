<!-- One pay's fields in a sheet row, to add one or edit one. A new one starts
     with the last pay's figures, as most pays repeat. Take-home is worked out
     from the other figures unless one is typed in. -->
<script lang="ts">
  import type { Pay, PayEntry } from '../api';
  import { data } from '../data.svelte';
  import { t } from '../i18n';
  import { centsToInput, parseCents } from '../money';
  import DateInput from './DateInput.svelte';

  let { pay, last, save, close, remove }: {
    pay?: Pay;
    /** The latest pay, to start a new one from. */
    last?: Pay;
    /** Resolves to whether it was saved. */
    save: (p: PayEntry) => Promise<boolean>;
    close: () => void;
    remove?: () => void;
  } = $props();

  const deductions = ['taxable_benefits', 'pre_tax', 'taxes', 'post_tax'] as const;
  type Field = 'gross' | (typeof deductions)[number] | 'take_home';
  const worked = (p: Pay) => p.gross - p.pre_tax - p.taxes - p.post_tax;

  // The fields start from the pay and are the user's from then on.
  // svelte-ignore state_referenced_locally
  const start = pay ?? last;
  // svelte-ignore state_referenced_locally
  const editing = !!pay;
  const input = (cents: number | undefined) => (cents ? centsToInput(cents) : '');
  let date = $state((editing && start?.date) || new Date().toLocaleDateString('en-CA'));
  let kind = $state<Pay['kind']>(start?.kind ?? 'pay');
  let source = $state(start?.source ?? '');
  let fields = $state<Record<Field, string>>({
    gross: start ? centsToInput(start.gross) : '',
    taxable_benefits: input(start?.taxable_benefits),
    pre_tax: input(start?.pre_tax),
    taxes: input(start?.taxes),
    post_tax: input(start?.post_tax),
    take_home: start && start.take_home !== worked(start) ? centsToInput(start.take_home) : '',
  });

  const cents = (f: Field) => (fields[f].trim() ? parseCents(fields[f]) : 0);
  const takeHome = $derived.by(() => {
    const [gross, ...less] = [cents('gross'), cents('pre_tax'), cents('taxes'), cents('post_tax')];
    return gross === null || less.includes(null) ? '' : centsToInput(less.reduce<number>((a, b) => a - b!, gross));
  });
  const shown = $derived<Field[]>(
    kind === 'pay' || deductions.some((d) => fields[d]) || fields.take_home ? ['gross', ...deductions, 'take_home'] : ['gross'],
  );

  /** Other income doesn't start from the last pay's figures. */
  function changeKind() {
    if (!editing && kind === 'other') {
      source = '';
      for (const f of Object.keys(fields) as Field[]) fields[f] = '';
    }
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    const bad = shown.find((f) => cents(f) === null);
    if (bad) {
      data.error = t('check_in.bad_amount', { value: fields[bad] });
      return;
    }
    const saved = await save({
      date, kind, source,
      gross: cents('gross')!,
      taxable_benefits: cents('taxable_benefits')!,
      pre_tax: cents('pre_tax')!,
      taxes: cents('taxes')!,
      post_tax: cents('post_tax')!,
      take_home: fields.take_home.trim() ? cents('take_home') : null,
    });
    if (saved) close();
  }
</script>

<form onsubmit={submit}>
  <div class="cfp-field date"><span class="cfp-label">{t('pay.date')}</span><DateInput bind:value={date} label={t('pay.date')} /></div>
  <label class="cfp-field">
    <span class="cfp-label">{t('pay.type')}</span>
    <select class="cfp-input" bind:value={kind} onchange={changeKind}>
      {#each ['pay', 'other'] as const as k (k)}<option value={k}>{t(`pay.type.${k}`)}</option>{/each}
    </select>
  </label>
  <label class="cfp-field source">
    <span class="cfp-label">{t('pay.source')}</span>
    <input class="cfp-input" required bind:value={source} />
  </label>
  <span class="break"></span>
  {#each shown as f (f)}
    <label class="cfp-field amount">
      <span class="cfp-label">{t(f === 'gross' && kind === 'other' ? 'pay.amount' : `pay.${f}`)}</span>
      <input class="cfp-input num" inputmode="decimal" required={f === 'gross'} placeholder={f === 'take_home' ? takeHome : ''} bind:value={fields[f]} />
    </label>
  {/each}
  <div class="actions">
    <button class="cfp-btn primary" type="submit">{t(editing ? 'accounts.save' : 'pay.add')}</button>
    {#if remove}<button class="cfp-btn quiet" type="button" onclick={remove}>{t('check_in.delete')}</button>{/if}
    <button class="cfp-btn quiet" type="button" onclick={close}>{t('accounts.cancel')}</button>
  </div>
</form>

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    align-items: flex-end;
    padding: var(--space-2) 0;
  }
  .date {
    width: 116px;
  }
  .source {
    flex: 1;
    min-width: 160px;
  }
  .break {
    flex-basis: 100%;
  }
  .amount {
    width: 164px;
  }
  .actions {
    display: flex;
    gap: var(--space-2);
    flex-basis: 100%;
  }
</style>
