<script lang="ts">
  import type { Pool, Statement } from '../api';
  import { data } from '../data.svelte';
  import { formatAmount, formatDayMonth, formatHeadline, t } from '../i18n';
  import Amount from '../lib/Amount.svelte';
  import RoomForm from '../lib/RoomForm.svelte';
  import ContributionSheet from '../lib/ContributionSheet.svelte';

  const room = $derived(data.room!);
  const today = new Date();
  const year = today.getFullYear();
  /** The pool whose starting point is being entered. */
  let editing = $state<Pool | null>(null);
  let notice = $state('');

  const pools: { pool: Pool; title: string }[] = [
    { pool: 'tfsa', title: 'TFSA' },
    { pool: 'rrsp', title: 'RRSP' },
    { pool: 'fhsa', title: 'FHSA' },
  ];
  const statementOf = (p: Pool): Statement | null | undefined => room[p];
  /** The pools with a year-by-year list. */
  const history = $derived(pools.flatMap(({ pool, title }) => (room[pool] ? [{ pool, title, s: room[pool]! }] : [])));
  /** RRSP room added next year comes from this year's income, which may not be entered. */
  const unknownNew = (s: Statement) => s.pool === 'rrsp' && !s.next.find((l) => l.item === 'new_room')?.cents;
  const nameOf = (id: number) => data.nw?.accounts.find((l) => l.account.id === id)?.account.name ?? '';
  /** Last day of the first 60 days of a year, as an ISO date. */
  const sixtyDayEnd = (y: number) => new Date(Date.UTC(y, 0, 60)).toISOString().slice(0, 10);
  const pct = (s: Statement) => (s.room > 0 ? Math.min(100, Math.max(0, (s.contributions / s.room) * 100)) : 100);
  /** FHSA participation ends on 31 December of the 15th year after the first one opens, or the year you turn 71. */
  const fhsaEnd = (opened: number) => Math.min(opened + 15, data.profile?.birth_year ? data.profile.birth_year + 71 : Infinity);
  const unrecorded = (s: Statement) => s.start.unrecorded_contributions ?? 0;
  const done = (text: string) => ([editing, notice] = [null, text]);
</script>

{#snippet editor(pool: Pool)}
  {#if editing === pool}
    <div {@attach (el) => el.scrollIntoView({ behavior: 'smooth', block: 'nearest' })}>
      <h3 class="cfp-heading cfp-pad edit-head">{t(`room.edit_title.${pool}`)}</h3>
      <RoomForm {pool} {done} />
    </div>
  {/if}
{/snippet}

{#snippet minus(c: number)}<span class="cfp-num">{c ? '−' : ''}{formatAmount(c)}</span>{/snippet}

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('room.title', { year })}</h1>
  </div>
</header>

{#if notice}<div class="cfp-note" role="status">{notice}</div>{/if}

<div class="pools">
  {#each pools as { pool, title } (pool)}
    {@const s = statementOf(pool)}
    <section class="cfp-panel pool">
      <header>
        <h2 class="cfp-title">{title}</h2>
        {#if s}
          {#if s.state === 'over'}<span class="cfp-badge over">{t('room.over')}</span>
          {:else if s.state === 'cushion'}<span class="cfp-badge flag">{t('room.cushion')}</span>{/if}
        {/if}
      </header>

      {#if s}
        {@const next = s.next.find((l) => l.item === 'room_jan1' || l.item === 'room_next')}
        <div class="cfp-pad now">
          <span class="cfp-label">{t('room.available')}</span>
          <span class="cfp-num-xl" class:is-neg={s.available < 0}>{s.available < 0 ? `(${formatHeadline(s.available)})` : formatHeadline(s.available)}</span>
        </div>
        <table class="cfp-sheet statement">
          <tbody>
            <tr><td>{t('room.room_for', { year: s.year })}</td><td class="r"><Amount cents={s.room} /></td></tr>
            {#if pool === 'rrsp'}
              {#each s.by_account as a (a.account_id)}
                <tr>
                  <td>{nameOf(a.account_id)}{#if a.employer}<span class="cfp-caption"> · {t('room.employer_part', { amount: formatAmount(a.employer) })}</span>{/if}</td>
                  <td class="r">{@render minus(a.contributions)}</td>
                </tr>
              {/each}
              {#if unrecorded(s)}<tr><td>{t('room.unrecorded')}</td><td class="r">{@render minus(unrecorded(s))}</td></tr>{/if}
            {:else}
              <tr><td>{t('room.contributions')}</td><td class="r">{@render minus(s.contributions)}</td></tr>
            {/if}
            {#if pool === 'fhsa'}<tr><td>{t('room.lifetime_left')}</td><td class="r"><Amount cents={s.next.find((l) => l.item === 'lifetime_left')?.cents} /></td></tr>{/if}
            {#if next}<tr><td>{t('room.room_next', { year: next.year ?? year })}{#if unknownNew(s)}<span class="cfp-caption"> · {t('room.before_new', { year: s.year })}</span>{/if}</td><td class="r"><span class="cfp-num is-pencil">{formatAmount(next.cents)}</span></td></tr>{/if}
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
          {#if pool !== 'tfsa'}<p class="cfp-caption">
            {#if pool === 'rrsp'}{t('room.rrsp_note', { date: formatDayMonth(sixtyDayEnd(s.year + 1)) + ' ' + (s.year + 1), year: s.year })}
            {:else}{@const opened = data.profile?.first_fhsa_year ?? s.start.year}{t('room.fhsa_note', { year: opened, end: fhsaEnd(opened) })}{/if}
          </p>{/if}
          {#if editing !== pool}<button class="cfp-btn quiet update" type="button" onclick={() => (editing = pool)}>{t(`room.edit.${pool}`)}</button>{/if}
        </div>
        {@render editor(pool)}
      {:else}
        <div class="cfp-pad foot">
          <p class="cfp-caption">{t(pool === 'fhsa' ? 'room.not_set_up_fhsa' : 'room.not_set_up')}</p>
          {#if editing !== pool}<button class="cfp-btn" type="button" onclick={() => (editing = pool)}>{t('room.set_up')}</button>{/if}
        </div>
        {@render editor(pool)}
      {/if}
    </section>
  {/each}
</div>

<ContributionSheet />

{#if history.length}
  <section class="cfp-panel sheet">
    <header><h2 class="cfp-heading">{t('room.by_year')}</h2><span class="cfp-caption"><span class="is-pencil">{t('room.italic')}</span> {t('room.by_year_caption')}</span></header>
    <table class="cfp-sheet tight">
      <thead>
        <tr class="hdr">
          <th>{t('col.account')}</th><th>{t('room.form.year')}</th><th class="r">{t('room.row.carried')}</th><th class="r">{t('room.row.new')}</th><th class="r">{t('room.row.restored')}</th>
          <th class="r">{t('room.row.room')}</th><th class="r">{t('room.row.contributions')}</th><th class="r">{t('room.row.left')}</th><th class="r">{t('room.row.withdrawals')}</th>
        </tr>
      </thead>
      {#each history as { pool, title, s } (pool)}
        {@const next = s.next.find((l) => l.item === 'room_jan1' || l.item === 'room_next')}
        {@const item = (k: string) => s.next.find((l) => l.item === k)?.cents ?? 0}
        <tbody>
          {#each s.years as y, i (y.year)}
            {@const first = i === 0 || s.years[i - 1].year !== y.year - 1}
            <tr class:sel={y.year === s.year}>
              <td class="pool-name">{i === 0 ? title : ''}</td>
              <td class="cfp-num">{y.year}</td>
              <td class="r">{#if !(first && pool === 'rrsp')}<Amount cents={y.carried_in} />{/if}</td>
              <td class="r">{#if !(first && pool === 'rrsp')}<Amount cents={pool === 'fhsa' ? y.room - y.carried_in : y.limit.cents} />{/if}</td>
              <td class="r">{#if y.restored}<Amount cents={y.restored} />{/if}</td>
              <td class="r strong"><Amount cents={y.room} /></td>
              <td class="r">{#if y.contributions}<Amount cents={y.contributions} />{/if}</td>
              <td class="r strong"><Amount cents={y.left} /></td>
              <td class="r">{#if y.withdrawals}<Amount cents={y.withdrawals} />{/if}</td>
            </tr>
          {/each}
          {#if next}
            {@const carried = pool === 'fhsa' ? Math.min(Math.max(s.available, 0), next.cents) : s.available}
            <tr class="next">
              <td></td><td class="cfp-num is-pencil">{next.year}</td>
              <td class="r cfp-num is-pencil">{formatAmount(carried)}</td>
              <td class="r cfp-num is-pencil">{unknownNew(s) ? '—' : formatAmount(pool === 'tfsa' ? item('limit') : pool === 'rrsp' ? item('new_room') : next.cents - carried)}</td>
              <td class="r cfp-num is-pencil">{item('withdrawals_back') ? formatAmount(item('withdrawals_back')) : ''}</td>
              <td class="r cfp-num is-pencil strong">{formatAmount(next.cents)}</td><td></td><td></td><td></td>
            </tr>
          {/if}
        </tbody>
      {/each}
    </table>
  </section>
{/if}

<p class="cfp-caption">
  {#if room.tfsa?.next.find((l) => l.item === 'limit')?.projected}{t('room.limit_footnote', { year: (room.tfsa?.year ?? year) + 1 })}{/if}
  {t('room.limits_source', { source: room.limits_source })}
</p>

<style>
  .update { align-self: flex-start; }
  .edit-head { border-top: 1px solid var(--rule); padding-bottom: 0; }
  .pools { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--space-6); align-items: stretch; }
  .pool { overflow: hidden; display: flex; flex-direction: column; }
  .sheet { overflow: hidden; }
  .statement { background: transparent; border-top: 1px solid var(--rule); }
  .now { display: flex; flex-direction: column; gap: var(--space-1); }
  .tight td, .tight th { height: 30px; padding-top: var(--space-1); padding-bottom: var(--space-1); }
  .tight tbody + tbody tr:first-child td { border-top: 2px solid var(--ink); }
  .pool-name, .strong { font-weight: 600; }
  .tight .strong :global(.cfp-num) { font-weight: 600; }
  .next td { background: var(--pencil-tint); }
  .foot { display: flex; flex-direction: column; gap: 6px; margin-top: auto; border-top: 1px solid var(--rule); }
  .split { display: flex; justify-content: space-between; }
</style>
