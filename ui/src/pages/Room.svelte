<script lang="ts">
  import type { Pool, Statement } from '../api';
  import { data } from '../data.svelte';
  import { formatAmount, formatDayMonth, t } from '../i18n';
  import Amount from '../lib/Amount.svelte';
  import RoomForm from '../lib/RoomForm.svelte';

  const room = $derived(data.room!);
  const today = new Date();
  const year = today.getFullYear();
  /** The pool whose starting point is being entered, or the picker for one. */
  let editing = $state<Pool | 'pick' | null>(null);
  let notice = $state('');

  const pools: { pool: Pool; title: string }[] = [
    { pool: 'tfsa', title: 'TFSA' },
    { pool: 'rrsp', title: 'RRSP' },
    { pool: 'fhsa', title: 'FHSA' },
  ];
  const statementOf = (p: Pool): Statement | null | undefined => room[p];
  const nameOf = (id: number) => data.nw?.accounts.find((l) => l.account.id === id)?.account.name ?? '';
  /** Last day of the first 60 days of a year, as an ISO date. */
  const sixtyDayEnd = (y: number) => new Date(Date.UTC(y, 0, 60)).toISOString().slice(0, 10);
  const confirmed = (s: Statement) => s.start.source !== 'manual';
  const pct = (s: Statement) => (s.room > 0 ? Math.min(100, Math.max(0, (s.contributions / s.room) * 100)) : 100);
  /** The next NOA (with next year's deduction limit) is due in the spring; flag it from December on. */
  const noaDue = (s: Statement) => today >= new Date(s.year, 11, 1);
  /** FHSA participation ends on 31 December of the 15th year after the first one opens, or the year you turn 71. */
  const fhsaEnd = (opened: number) => Math.min(opened + 15, data.profile?.birth_year ? data.profile.birth_year + 71 : Infinity);
  const unrecorded = (s: Statement) => s.start.unrecorded_contributions ?? 0;
  const done = (text: string) => ([editing, notice] = [null, text]);
</script>

{#snippet tick()}
  <svg class="cfp-tick" viewBox="0 0 12 12" aria-label={t('room.confirmed')}><path d="M2 6.5l2.5 2.5L10 3" /></svg>
{/snippet}

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('room.title', { year })}</h1>
  </div>
  <div class="head-actions">
    <button class="cfp-btn quiet" type="button" onclick={() => (editing = 'pick')}>{t('room.update')}</button>
    <button class="cfp-btn" type="button" onclick={() => (editing = 'rrsp')}>{t('room.confirm_noa')}</button>
  </div>
</header>

{#if notice}<div class="cfp-note" role="status">{notice}</div>{/if}

{#if editing}
  <section class="cfp-panel">
    <header>
      <h2 class="cfp-heading">{editing === 'pick' ? t('room.update') : t('room.update_pool', { pool: editing.toUpperCase() })}</h2>
      {#if editing === 'pick'}
        <span class="picker">
          {#each pools as { pool, title } (pool)}<button class="cfp-btn" type="button" onclick={() => (editing = pool)}>{title}</button>{/each}
        </span>
      {/if}
    </header>
    {#if editing !== 'pick'}
      {#key editing}<RoomForm pool={editing} {done} />{/key}
    {:else}
      <div class="cfp-pad"><button class="cfp-btn quiet" type="button" onclick={() => (editing = null)}>{t('room.form.cancel')}</button></div>
    {/if}
  </section>
{/if}

<div class="pools">
  {#each pools as { pool, title } (pool)}
    {@const s = statementOf(pool)}
    <section class="cfp-panel pool">
      <header>
        <h2 class="cfp-title">{title}</h2>
        {#if s}
          {#if s.state === 'over'}<span class="cfp-badge over">{t('room.over')}</span>
          {:else if s.state === 'cushion'}<span class="cfp-badge flag">{t('room.cushion')}</span>
          {:else if pool === 'rrsp' && noaDue(s)}<span class="cfp-badge flag">{t('room.noa_due')}</span>
          {:else if confirmed(s)}<span class="cfp-badge confirmed">{@render tick()} {t('room.confirmed')}</span>
          {:else}<span class="cfp-badge plain">{t('room.entered')}</span>{/if}
        {/if}
      </header>

      {#if s}
        {@const src = t(`room.source.${s.start.source}`)}
        <table class="cfp-sheet statement">
          <tbody>
            {#if pool === 'tfsa'}
              <tr>
                <td>{t('room.room_jan1', { year: s.year })}
                  <span class="cfp-caption">· {s.year === s.start.year ? src : t('room.from_start', { year: s.start.year })}</span></td>
                <td class="r"><span class="cfp-num" class:is-pencil={s.year !== s.start.year}>{formatAmount(s.room)}</span>
                  {#if s.year === s.start.year && confirmed(s)}{@render tick()}{/if}</td>
              </tr>
              <tr>
                <td>{s.by_account.length > 1 ? t('room.contributions_n', { n: s.by_account.length }) : t('room.contributions')}</td>
                <td class="r"><Amount cents={-s.contributions} /></td>
              </tr>
              {#if s.transfers_in_count}
                <tr><td>{t('room.transfers_in', { n: s.transfers_in_count })}</td><td class="r"><span class="cfp-num">0.00</span></td></tr>
              {/if}
            {:else if pool === 'rrsp'}
              <tr><td>{t('room.deduction_limit', { year: s.year })} <span class="cfp-caption">· {src} {s.year - 1}</span></td>
                <td class="r"><span class="cfp-num">{formatAmount(s.start.room)}</span> {#if confirmed(s)}{@render tick()}{/if}</td></tr>
              <tr><td>{t('room.unused')} <span class="cfp-caption">· {src} {s.year - 1}</span></td>
                <td class="r"><Amount cents={-(s.start.unused ?? 0)} /> {#if confirmed(s)}{@render tick()}{/if}</td></tr>
              <tr class="sub"><td>{t('room.room_for', { year: s.year })}</td><td class="r"><Amount cents={s.room} /></td></tr>
              {#each s.by_account as a (a.account_id)}
                <tr>
                  <td>{nameOf(a.account_id)}{#if a.employer}<span class="cfp-caption"> · {t('room.you_employer', { you: formatAmount(a.contributions - a.employer), employer: formatAmount(a.employer) })}</span>{/if}</td>
                  <td class="r"><Amount cents={-a.contributions} /></td>
                </tr>
              {/each}
              {#if unrecorded(s)}
                <tr><td>{t('room.unrecorded')}</td><td class="r"><Amount cents={-unrecorded(s)} /></td></tr>
              {/if}
            {:else}
              {#each s.lines as l (l.item)}
                <tr>
                  <td>{l.item === 'annual' ? t('room.annual', { year: s.year }) : l.item === 'carried' ? t('room.carried', { year: l.year ?? s.year - 1 }) : t('room.participation', { year: s.year })}</td>
                  <td class="r"><Amount cents={l.cents} /></td>
                </tr>
              {/each}
              {#if s.lines.length > 1}<tr class="sub"><td>{t('room.room_for', { year: s.year })}</td><td class="r"><Amount cents={s.room} /></td></tr>{/if}
              <tr><td>{t('room.row.contributions')} {s.year}</td><td class="r"><Amount cents={-s.contributions} /></td></tr>
            {/if}
            <tr class="total"><td>{t('room.available')}</td><td class="r"><Amount cents={s.available} /></td></tr>
            {#each s.next.filter((l) => l.item !== 'counts_until' && l.item !== 'room_next') as l (l.item)}
              {@const label = {
                withdrawals_back: t('room.withdrawals_back', { year: (l.year ?? year) - 1 }),
                limit: t('room.limit', { year: l.year ?? year }),
                room_jan1: t('room.room_jan1', { year: l.year ?? year }),
                allowance: t('room.allowance'),
                lifetime_used: t('room.lifetime_used'),
                lifetime_left: t('room.lifetime_left'),
              }[l.item] ?? l.item}
              <tr class:sub={l.item === 'room_jan1'}>
                <td>{label}{#if l.item === 'limit' && l.projected}<span class="cfp-caption"> · {t('room.estimate')}</span>{/if}</td>
                <td class="r">
                  {#if l.projected}<span class="cfp-num is-pencil" class:u={l.item === 'limit'}>{formatAmount(l.cents)}</span>
                  {:else}<Amount cents={l.cents} />{/if}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
        <div class="cfp-pad foot">
          <div class="cfp-meter"><b style:width="{pct(s)}%"></b></div>
          <div class="cfp-caption split">
            <span>
              {#if pool === 'fhsa'}{t('room.lifetime_used_short', { amount: formatAmount(s.next.find((l) => l.item === 'lifetime_used')?.cents ?? 0) })}
              {:else}{t('room.used', { amount: formatAmount(s.contributions) })}{#if pool === 'rrsp' && s.by_account.length > 1} · {t('room.n_accounts', { n: s.by_account.length })}{/if}{/if}
            </span>
            <span>{s.available >= 0 ? t('room.left', { amount: formatAmount(s.available) }) : t('room.over_by', { amount: formatAmount(s.available) })}</span>
          </div>
          <p class="cfp-caption">
            {#if pool === 'tfsa'}{t('room.tfsa_note')}
            {:else if pool === 'rrsp'}{t('room.rrsp_note', { date: formatDayMonth(sixtyDayEnd(s.year + 1)) + ' ' + (s.year + 1), year: s.year })}
            {:else}{@const opened = data.profile?.first_fhsa_year ?? s.start.year}{t('room.fhsa_note', { year: opened, end: fhsaEnd(opened) })}{/if}
          </p>
        </div>
      {:else}
        <div class="cfp-pad foot">
          <p class="cfp-caption">{t('room.not_set_up')}</p>
          <button class="cfp-btn" type="button" onclick={() => (editing = pool)}>{t('room.set_up')}</button>
        </div>
      {/if}
    </section>
  {/each}
</div>

{#if room.tfsa}
  {@const s = room.tfsa}
  {@const back = s.next.find((l) => l.item === 'withdrawals_back')}
  {@const limit = s.next.find((l) => l.item === 'limit')}
  <section class="cfp-panel sheet">
    <header><h2 class="cfp-heading">{t('room.by_year')}</h2><span class="cfp-caption"><span class="is-pencil">{t('room.italic')}</span> {t('room.by_year_caption')}</span></header>
    <table class="cfp-sheet">
      <thead>
        <tr class="hdr">
          <th class="label"></th>
          {#each s.years as y (y.year)}<th class="r">{y.year}</th>{/each}
          <th class="r proj-h">{t('room.projected_col', { year: s.year + 1 })}</th>
        </tr>
      </thead>
      <tbody>
        <tr><td>{t('room.row.carried')}</td>{#each s.years as y (y.year)}<td class="r"><Amount cents={y.carried_in} /></td>{/each}
          <td class="r proj"><span class="cfp-num is-pencil">{formatAmount(s.available)}</span></td></tr>
        <tr><td>{t('room.row.limit')}</td>{#each s.years as y (y.year)}<td class="r"><Amount cents={y.limit.cents} /></td>{/each}
          <td class="r proj"><span class="cfp-num is-pencil" class:u={limit?.projected}>{formatAmount(limit?.cents ?? 0)}{limit?.projected ? '*' : ''}</span></td></tr>
        <tr><td>{t('room.row.restored')}</td>{#each s.years as y (y.year)}<td class="r"><Amount cents={y.restored} /></td>{/each}
          <td class="r proj"><span class="cfp-num is-pencil">{formatAmount(back?.cents ?? 0)}</span></td></tr>
        <tr><td>{t('room.row.contributions')}</td>{#each s.years as y (y.year)}<td class="r"><Amount cents={-y.contributions} /></td>{/each}
          <td class="r proj"><span class="cfp-num dash">—</span></td></tr>
        <tr><td>{t('room.row.withdrawals')}</td>{#each s.years as y (y.year)}<td class="r"><Amount cents={y.withdrawals} /></td>{/each}
          <td class="r proj"><span class="cfp-num dash">—</span></td></tr>
        <tr class="total"><td>{t('room.row.left')}</td>{#each s.years as y (y.year)}<td class="r"><Amount cents={y.left} /></td>{/each}<td class="r proj"></td></tr>
      </tbody>
    </table>
  </section>
{/if}
<p class="cfp-caption">
  {#if room.tfsa?.next.find((l) => l.item === 'limit')?.projected}{t('room.limit_footnote', { year: (room.tfsa?.year ?? year) + 1 })}{/if}
  {t('room.limits_source', { source: room.limits_source })}
</p>

<style>
  .head-actions { display: flex; gap: var(--space-2); }
  .picker { display: flex; gap: var(--space-2); }
  .pools { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--space-6); align-items: stretch; }
  .pool { overflow: hidden; display: flex; flex-direction: column; }
  .sheet { overflow: hidden; }
  .statement { background: transparent; }
  .foot { display: flex; flex-direction: column; gap: 6px; margin-top: auto; border-top: 1px solid var(--rule); }
  .split { display: flex; justify-content: space-between; }
  .label { width: 30%; }
  .proj-h { background: var(--pencil-tint) !important; color: var(--pencil) !important; }
  .proj { background: var(--pencil-tint); }
  .dash { color: var(--ink-3); }
</style>
