<!-- Enter or update a pool's starting point. -->
<script lang="ts">
  import { addRoomStart, putProfile, type Pool } from '../api';
  import { data, run } from '../data.svelte';
  import { formatAmount, t } from '../i18n';
  import { parseCents } from '../money';

  let { pool, done }: { pool: Pool; done: (message: string) => void } = $props();

  const thisYear = new Date().getFullYear();
  let year = $state(String(thisYear));
  let room = $state('');
  let lifetime = $state('');
  let extraC = $state('');
  let extraW = $state('');
  let firstFhsa = $state(String(data.profile?.first_fhsa_year ?? thisYear));
  const incomeOf = (y: number) => data.profile?.earned_income?.find((e) => e.year === y)?.cents;
  let income = $state<Record<number, string>>({});
  // Earned income for each year from the starting year to this one.
  const incomeYears = $derived.by(() => {
    const from = Number(year) || thisYear;
    return Array.from({ length: Math.max(0, thisYear - from + 1) }, (_, i) => from + i);
  });
  const incomeText = (y: number) => income[y] ?? (incomeOf(y) != null ? formatAmount(incomeOf(y)!) : '');

  const cents = (v: string) => (v.trim() ? parseCents(v) : 0);
  const signed = (c: number) => `${c < 0 ? '-' : c > 0 ? '+' : ''}${formatAmount(c)}`;

  function save(e: SubmitEvent) {
    e.preventDefault();
    const values = [room, '', lifetime, extraC, extraW].map(cents);
    const bad = [room, '', lifetime, extraC, extraW][values.indexOf(null)];
    if (values.includes(null)) {
      data.error = t('check_in.bad_amount', { value: bad ?? '' });
      return;
    }
    const [r, u, l, c, w] = values as number[];
    const earned = incomeYears.map((y) => ({ year: y, text: incomeText(y) })).filter((e) => e.text.trim());
    const badIncome = earned.find((e) => parseCents(e.text) == null);
    if (badIncome) {
      data.error = t('check_in.bad_amount', { value: badIncome.text });
      return;
    }
    run(async () => {
      if (pool === 'fhsa') await putProfile({ ...data.profile!, first_fhsa_year: Number(firstFhsa) });
      if (pool === 'rrsp') {
        const kept = (data.profile!.earned_income ?? []).filter((e) => !incomeYears.includes(e.year));
        await putProfile({ ...data.profile!, earned_income: [...kept, ...earned.map((e) => ({ year: e.year, cents: parseCents(e.text)! }))] });
      }
      if (pool !== 'tfsa' && !room.trim()) return done('');
      const res = await addRoomStart({
        pool, year: Number(year), room: r, unused: u, lifetime_before: l,
        unrecorded_contributions: c, unrecorded_withdrawals: w,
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
  <label class="cfp-field">
    <span class="cfp-label">{t('room.form.year')}</span>
    <input class="cfp-input num year" inputmode="numeric" required bind:value={year} />
  </label>
  {#if pool === 'tfsa'}
    <label class="cfp-field"><span class="cfp-label">{t('room.form.room_jan1')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" required bind:value={room} /></span></label>
    <label class="cfp-field"><span class="cfp-label">{t('room.form.unrecorded_c')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" bind:value={extraC} /></span></label>
    <label class="cfp-field"><span class="cfp-label">{t('room.form.unrecorded_w')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" bind:value={extraW} /></span></label>
  {:else if pool === 'rrsp'}
    <label class="cfp-field"><span class="cfp-label">{t('room.form.room_for')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" bind:value={room} /></span></label>
    <label class="cfp-field"><span class="cfp-label">{t('room.form.unrecorded_c')}</span>
      <span class="cfp-affix"><span>$</span><input inputmode="decimal" bind:value={extraC} /></span></label>
    {#each incomeYears as y (y)}
      <label class="cfp-field"><span class="cfp-label">{t('room.form.earned_income', { year: y })}</span>
        <span class="cfp-affix"><span>$</span><input inputmode="decimal" value={incomeText(y)} oninput={(e) => (income[y] = e.currentTarget.value)} /></span></label>
    {/each}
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
  .form { display: flex; flex-direction: column; gap: var(--space-3); }
  .row { display: flex; gap: var(--space-3); align-items: flex-end; }
  .end { justify-content: flex-end; }
  .year { width: 80px; }
</style>
