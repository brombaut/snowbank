<!-- Enter or update a pool's starting point from CRA. Saving a new one is
     also how room is confirmed against a new NOA. -->
<script lang="ts">
  import { untrack } from 'svelte';
  import { addRoomStart, putProfile, type Pool } from '../api';
  import { data, run } from '../data.svelte';
  import { formatAmount, t } from '../i18n';
  import { parseCents } from '../money';

  let { pool, done }: { pool: Pool; done: (message: string) => void } = $props();

  const thisYear = new Date().getFullYear();
  let year = $state(String(thisYear));
  // The form is created per pool, so the initial pool is the one that matters.
  let source = $state<'my_account' | 'noa' | 'manual'>(untrack(() => pool) === 'rrsp' ? 'noa' : 'my_account');
  let room = $state('');
  let unused = $state('');
  let lifetime = $state('');
  let extraC = $state('');
  let extraW = $state('');
  let firstFhsa = $state(String(data.profile?.first_fhsa_year ?? thisYear));

  const cents = (v: string) => (v.trim() ? parseCents(v) : 0);
  const signed = (c: number) => `${c < 0 ? '-' : c > 0 ? '+' : ''}${formatAmount(c)}`;

  function save(e: SubmitEvent) {
    e.preventDefault();
    const values = [room, unused, lifetime, extraC, extraW].map(cents);
    const bad = [room, unused, lifetime, extraC, extraW][values.indexOf(null)];
    if (values.includes(null)) {
      data.error = t('check_in.bad_amount', { value: bad ?? '' });
      return;
    }
    const [r, u, l, c, w] = values as number[];
    run(async () => {
      if (pool === 'fhsa') {
        await putProfile({ ...data.profile!, first_fhsa_year: Number(firstFhsa) });
        if (!room.trim()) return done('');
      }
      const res = await addRoomStart({
        pool, year: Number(year), room: r, unused: u, lifetime_before: l,
        unrecorded_contributions: c, unrecorded_withdrawals: w, source,
      });
      const entered = formatAmount(res.start.room);
      done(res.difference == null ? '' : res.difference === 0
        ? t('room.difference_none', { entered })
        : t('room.difference', { entered, projected: formatAmount(res.projected!), difference: signed(res.difference) }));
    });
  }
</script>

<form class="cfp-pad form" onsubmit={save}>
  {#if pool === 'fhsa'}
    <label class="cfp-field">
      <span class="cfp-label">{t('room.form.fhsa_first')}</span>
      <input class="cfp-input num" inputmode="numeric" required bind:value={firstFhsa} />
    </label>
  {/if}
  <div class="row">
    <label class="cfp-field">
      <span class="cfp-label">{t('room.form.year')}</span>
      <input class="cfp-input num year" inputmode="numeric" required bind:value={year} />
    </label>
    <label class="cfp-field">
      <span class="cfp-label">{t('room.form.source')}</span>
      <select class="cfp-input" bind:value={source}>
        <option value="my_account">{t('room.source.my_account')}</option>
        <option value="noa">{t('room.source.noa')}</option>
        <option value="manual">{t('room.source.manual')}</option>
      </select>
    </label>
  </div>
  {#if pool === 'tfsa'}
    <label class="cfp-field"><span class="cfp-label">{t('room.form.tfsa_room')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" required bind:value={room} /></span></label>
    <label class="cfp-field"><span class="cfp-label">{t('room.form.unrecorded_c')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" bind:value={extraC} /></span></label>
    <label class="cfp-field"><span class="cfp-label">{t('room.form.unrecorded_w')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" bind:value={extraW} /></span></label>
  {:else if pool === 'rrsp'}
    <p class="cfp-caption">{t('room.form.rrsp_help', { year })}</p>
    <label class="cfp-field"><span class="cfp-label">{t('room.form.rrsp_limit')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" required bind:value={room} /></span></label>
    <label class="cfp-field"><span class="cfp-label">{t('room.form.rrsp_unused')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" bind:value={unused} /></span></label>
    <label class="cfp-field"><span class="cfp-label">{t('room.form.unrecorded_c')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" bind:value={extraC} /></span></label>
  {:else}
    <label class="cfp-field"><span class="cfp-label">{t('room.form.fhsa_room')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" bind:value={room} /></span></label>
    <label class="cfp-field"><span class="cfp-label">{t('room.form.fhsa_lifetime')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" bind:value={lifetime} /></span></label>
  {/if}
  <div class="row end">
    <button class="cfp-btn quiet" type="button" onclick={() => done('')}>{t('room.form.cancel')}</button>
    <button class="cfp-btn primary" type="submit">{t('room.form.save')}</button>
  </div>
</form>

<style>
  .form { display: flex; flex-direction: column; gap: var(--space-3); border-top: 1px solid var(--rule); }
  .row { display: flex; gap: var(--space-3); align-items: flex-end; }
  .end { justify-content: flex-end; }
  .year { width: 80px; }
</style>
