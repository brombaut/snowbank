<script lang="ts">
  import { tick } from 'svelte';
  import { deleteCheckIn, deleteDraft, finishDraft, getDraft, putDraft, type AccountKind, type CheckInResult, type Draft, type DraftMove } from '../api';
  import { data, liability, run, tracksMovements } from '../data.svelte';
  import { daysBetween, formatAmount, formatDate, formatDayMonth, formatDayMonthLong, t } from '../i18n';
  import { centsToInput, parseCents } from '../money';
  import AccountSelect from '../lib/AccountSelect.svelte';
  import Amount from '../lib/Amount.svelte';
  import Swatch from '../lib/Swatch.svelte';
  import CellInput from '../lib/CellInput.svelte';
  import DateInput from '../lib/DateInput.svelte';
  import Tri from '../lib/Tri.svelte';

  const today = new Date().toLocaleDateString('en-CA'); // YYYY-MM-DD, local time
  const registered: AccountKind[] = ['tfsa', 'rrsp', 'fhsa'];
  const isDate = (v: string) => /^\d{4}-\d{2}-\d{2}$/.test(v) && !Number.isNaN(Date.parse(`${v}T00:00:00Z`));

  /** A money moved entry as typed. other: '' (outside Snowbank), 'inst' (direct transfer, another institution) or an account id. */
  interface MoveRow { date: string; account: number; kind: 'contribution' | 'withdrawal' | 'employer'; other: string; amount: string }

  let loaded = $state(false);
  let hasDraft = $state(false);
  let savedAt = $state<Date | null>(null);
  let date = $state(today);
  let rows = $state<Record<number, { balance: string }>>({});
  let moves = $state<MoveRow[]>([]);
  let step = $state<1 | 2>(1);
  let showAll = $state(false);
  let preview = $state<CheckInResult | null>(null);
  let problem = $state('');
  let confirmDelete = $state<number | null>(null);
  let confirmDiscard = $state(false);
  let lastSaved = ''; // the draft as last saved, as JSON

  const nw = $derived(data.nw!);
  const lastDate = $derived(data.checkIns.at(-1)?.date ?? null);
  const tracked = $derived(nw.accounts.filter((l) => tracksMovements(l.account.kind)).map((l) => l.account));
  const accountOf = (id: number | string) => nw.accounts.find((l) => String(l.account.id) === String(id))?.account;
  const nameOf = (id: number | null | undefined) => (id == null ? '' : (accountOf(id)?.name ?? ''));

  /** Fills the sheet from the open check-in, or from the last balances when there is none. */
  async function load() {
    const d = await getDraft();
    const typed = new Map((d?.balances ?? []).map((b) => [b.account_id, b.cents]));
    hasDraft = d !== null;
    date = d?.date ?? today;
    rows = Object.fromEntries(
      nw.accounts.map((l) => {
        const cents = typed.get(l.account.id) ?? l.balance?.cents;
        return [l.account.id, { balance: cents == null ? '' : centsToInput(cents) }];
      }),
    );
    moves = (d?.moves ?? []).map((m) => ({
      date: m.date,
      account: m.account_id,
      kind: m.employer ? 'employer' : m.kind,
      other: m.other_institution ? 'inst' : m.other_account_id == null ? '' : String(m.other_account_id),
      amount: centsToInput(m.cents),
    }));
    const body = build();
    lastSaved = JSON.stringify(body);
    [step, preview, problem] = [1, null, ''];
    if (hasDraft) await refreshPreview(++seq);
    loaded = true;
  }
  load();

  /** The draft as typed, or the text that isn't an amount or a date. */
  function build(): Draft | string {
    const balances: Draft['balances'] = [];
    for (const { account: a } of nw.accounts) {
      const v = rows[a.id]?.balance.trim();
      if (!v) continue;
      const cents = parseCents(v);
      if (cents === null) return t('check_in.bad_amount', { value: v });
      balances.push({ account_id: a.id, cents: liability(a.kind) ? Math.abs(cents) : cents });
    }
    const out: DraftMove[] = [];
    for (const m of moves) {
      if (!m.amount.trim()) continue;
      const cents = parseCents(m.amount);
      if (cents === null || cents <= 0) return t('check_in.bad_amount', { value: m.amount });
      if (!isDate(m.date)) return t('check_in.bad_date', { value: m.date });
      out.push({
        date: m.date,
        account_id: m.account,
        kind: m.kind === 'employer' ? 'contribution' : m.kind,
        cents,
        other_account_id: m.other && m.other !== 'inst' ? Number(m.other) : null,
        other_institution: m.other === 'inst',
        employer: m.kind === 'employer',
      });
    }
    if (!isDate(date)) return t('check_in.bad_date', { value: date });
    return { date, balances, moves: out };
  }

  async function refreshPreview(mine: number) {
    try {
      const r = await finishDraft(true);
      if (mine === seq) [preview, problem] = [r, ''];
    } catch (e) {
      if (mine === seq) [preview, problem] = [null, e instanceof Error ? e.message : String(e)];
    }
  }

  // Saves the draft as the user types, then previews it: changes, flags and
  // room come from the engine.
  let seq = 0;
  $effect(() => {
    const body = build();
    if (!loaded) return;
    const mine = ++seq;
    if (typeof body === 'string') {
      [preview, problem] = [null, body];
      return;
    }
    const json = JSON.stringify(body);
    if (json === lastSaved) return;
    const timer = setTimeout(async () => {
      try {
        await putDraft(body);
        [lastSaved, hasDraft, savedAt] = [json, true, new Date()];
      } catch (e) {
        if (mine === seq) [preview, problem] = [null, e instanceof Error ? e.message : String(e)];
        return;
      }
      await refreshPreview(mine);
    }, 400);
    return () => clearTimeout(timer);
  });

  /** Money in and out of each account from the entries, both ends of a move between tracked accounts. */
  const moved = $derived.by(() => {
    const total: Record<number, { in: number; out: number }> = {};
    const add = (id: number, dir: 'in' | 'out', c: number) => {
      total[id] ??= { in: 0, out: 0 };
      total[id][dir] += c;
    };
    for (const m of moves) {
      const c = parseCents(m.amount);
      if (!c || c < 0) continue;
      const inward = m.kind !== 'withdrawal';
      add(m.account, inward ? 'in' : 'out', c);
      const o = m.other && m.other !== 'inst' ? accountOf(m.other) : undefined;
      if (o && tracksMovements(o.kind)) add(o.id, inward ? 'out' : 'in', c);
    }
    return total;
  });

  const typedCents = (id: number) => {
    const v = rows[id]?.balance.trim();
    const c = v ? parseCents(v) : null;
    const a = accountOf(id);
    return c === null || !a ? null : liability(a.kind) ? Math.abs(c) : c;
  };
  /** Recorded when finished: a changed balance, or money moved. */
  const inCheckIn = (id: number) => {
    const line = nw.accounts.find((l) => l.account.id === id);
    const c = typedCents(id);
    return (c !== null && c !== line?.balance?.cents) || id in moved;
  };

  const changeFor = (id: number) => preview?.change.accounts.find((c) => c.account_id === id);
  const roomLine = $derived(
    (preview?.room ?? []).map((r) =>
      t(r.available_after < 0 ? 'check_in.room_over' : 'check_in.room_line', {
        pool: r.pool.toUpperCase(),
        amount: formatAmount(r.contributions),
        available: formatAmount(r.available_before),
        over: formatAmount(r.available_after),
        year: r.year,
      }),
    ),
  );

  /** Adds a money moved entry and goes to its amount. */
  async function addMove(account: number, kind: MoveRow['kind']) {
    const row = moves.push({ date: today < date ? today : date, account, kind, other: '', amount: '' }) - 1;
    await tick();
    document.querySelector<HTMLInputElement>(`input[data-col="move"][data-row="${row}"]`)?.focus();
  }

  /** Drops a kind or other end that the entry's new account can't have. */
  function accountChanged(m: MoveRow) {
    const kind = accountOf(m.account)!.kind;
    if (m.kind === 'employer' && kind !== 'rrsp') m.kind = 'contribution';
    if (String(m.account) === m.other || (m.other === 'inst' && !registered.includes(kind))) m.other = '';
  }

  /** Where money in or out of an account can come from or go to. */
  const othersFor = (id: number) => [
    { value: '', label: t('move.outside') },
    ...(registered.includes(accountOf(id)!.kind) ? [{ value: 'inst', label: t('move.institution') }] : []),
    ...nw.accounts.filter((l) => l.account.id !== id).map(({ account: o }) => ({ value: String(o.id), label: o.name, colour: o.colour })),
  ];

  function finish() {
    run(async () => {
      await finishDraft(false);
      location.hash = '#/';
    });
  }

  function discard() {
    run(async () => {
      await deleteDraft();
      confirmDiscard = false;
      savedAt = null;
      await load();
      return false;
    });
  }
</script>

{#snippet quickAdd(id: number, name: string, kind: MoveRow['kind'])}
  <button class="cfp-btn quiet quick" type="button" aria-label={`${name}: ${t('check_in.add_move')} ${t(`move.${kind}`)}`} onclick={() => addMove(id, kind)}>+ {t(`check_in.quick_${kind}`)}</button>
{/snippet}

<header class="cfp-pagehead">
  <div>
    <p class="cfp-label">{t('check_in.label')} · {t('check_in.step', { n: step })}</p>
    <h1 class="cfp-display">{t(step === 1 ? 'check_in.title' : 'check_in.review_title', { date: formatDayMonthLong(date || today) })}</h1>
    {#if step === 1 && (lastDate || hasDraft)}
      <dl class="cfp-meta">
        {#if lastDate}<div><dt>{t('check_in.filled_from')}</dt><dd>{formatDate(lastDate)}</dd></div>{/if}
        {#if hasDraft}
          <div><dt>{t('check_in.draft')}</dt><dd>{savedAt ? t('check_in.saved_at', { time: savedAt.toLocaleTimeString('en-CA', { hour: '2-digit', minute: '2-digit', hour12: false }) }) : t('check_in.open')}</dd></div>
        {/if}
      </dl>
    {/if}
  </div>
  {#if step === 1}
    <label class="cfp-field date">
      <span class="cfp-label">{t('check_in.date')}</span>
      <DateInput bind:value={date} label={t('check_in.date')} />
    </label>
  {/if}
</header>

<section class="cfp-panel sheet">
  <table class="cfp-sheet checkin">
    <thead>
      <tr class="hdr">
        <th class="name">{t('col.account')}</th>
        <th class="r">{lastDate ? formatDayMonth(lastDate) : '—'}</th>
        <th class="r new">{formatDayMonth(date || today)}</th>
        <th class="r num">{t('col.money_in')}</th>
        <th class="r num">{t('col.money_out')}</th>
        <th class="r">{t('col.change')}</th>
      </tr>
    </thead>
    <tbody>
      {#each nw.accounts.filter((l) => step === 1 || inCheckIn(l.account.id)) as line, i (line.account.id)}
        {@const a = line.account}
        {@const c = changeFor(a.id)}
        {@const mv = moved[a.id]}
        {@const quick = step === 1 && tracksMovements(a.kind) && inCheckIn(a.id)}
        {#if rows[a.id]}
          <tr class:flag={preview?.flags.some((f) => f.account_id === a.id)}>
            <td class:quiet={!inCheckIn(a.id)}><Swatch colour={a.colour} />{a.name}</td>
            <td class="r last">
              {#if line.balance}
                <Amount cents={liability(a.kind) ? -line.balance.cents : line.balance.cents} />
                {#if line.balance.as_of !== lastDate}<div class="cfp-caption">{formatDayMonth(line.balance.as_of)}</div>{/if}
              {:else}<span class="cfp-num">—</span>{/if}
            </td>
            <td class="r cell-edit">
              {#if step === 1}
                <CellInput bind:value={rows[a.id].balance} liability={liability(a.kind)} col="balance" row={i} label={`${a.name}: ${formatDayMonth(date || today)}`} />
              {:else}
                {@const b = typedCents(a.id)}
                <Amount cents={b == null ? null : liability(a.kind) ? -b : b} />
              {/if}
            </td>
            {#if tracksMovements(a.kind)}
              <td class="r">
                {#if mv?.in || !quick}<Amount cents={mv?.in || null} />{/if}
                {#if quick}
                  {@render quickAdd(a.id, a.name, 'contribution')}
                  {#if a.kind === 'rrsp'}{@render quickAdd(a.id, a.name, 'employer')}{/if}
                {/if}
              </td>
              <td class="r">
                {#if mv?.out || !quick}<Amount cents={mv?.out || null} />{/if}
                {#if quick}{@render quickAdd(a.id, a.name, 'withdrawal')}{/if}
              </td>
            {:else}
              <td class="na"><span class="sr">{t('check_in.not_applicable')}</span></td>
              <td class="na"><span class="sr">{t('check_in.not_applicable')}</span></td>
            {/if}
            <td class="r"><Amount cents={inCheckIn(a.id) && c?.start != null ? c.change : null} change /></td>
          </tr>
        {/if}
      {/each}
    </tbody>
  </table>
</section>

{#if tracked.length}
  <section class="cfp-panel sheet">
    <header>
      <h2 class="cfp-heading">{t('check_in.moves')}</h2>
      {#if step === 1}<button class="cfp-btn quiet" type="button" onclick={() => addMove(tracked[0].id, 'contribution')}>{t('check_in.add_move')}</button>{/if}
    </header>
    {#if moves.length}
      <table class="cfp-sheet moves">
        <thead>
          <tr class="hdr">
            <th class="mdate">{t('col.date')}</th>
            <th>{t('col.account')}</th>
            <th>{t('col.kind')}</th>
            <th>{t('col.from')} / {t('col.to')}</th>
            <th class="r num">{t('col.amount')}</th>
            {#if step === 1}<th class="rm"></th>{/if}
          </tr>
        </thead>
        <tbody>
          {#each moves as m, i (i)}
            {@const a = accountOf(m.account)}
            {#if step === 1}
              <tr>
                <td class="cell-edit"><input class="cell mono" aria-label={t('col.date')} inputmode="numeric" placeholder="YYYY-MM-DD" maxlength="10" class:bad={!isDate(m.date)} bind:value={m.date} /></td>
                <td class="cell-edit">
                  <AccountSelect cell label={t('col.account')} bind:value={m.account} options={tracked.map((o) => ({ value: o.id, label: o.name, colour: o.colour }))} onchange={() => accountChanged(m)} />
                </td>
                <td class="cell-edit">
                  <select class="cell" aria-label={t('col.kind')} bind:value={m.kind} onchange={() => { if (m.kind === 'employer') m.other = ''; }}>
                    <option value="contribution">{t('move.contribution')}</option>
                    <option value="withdrawal">{t('move.withdrawal')}</option>
                    {#if a?.kind === 'rrsp'}<option value="employer">{t('move.employer')}</option>{/if}
                  </select>
                </td>
                <td class="cell-edit">
                  <AccountSelect cell label={t(m.kind === 'withdrawal' ? 'col.to' : 'col.from')} bind:value={m.other} options={othersFor(m.account)} disabled={m.kind === 'employer'} />
                </td>
                <td class="r cell-edit"><CellInput bind:value={m.amount} placeholder="0.00" col="move" row={i} label={`${a?.name ?? ''}: ${t('col.amount')}`} /></td>
                <td class="r rm"><button class="cfp-btn quiet small-x" type="button" title={t('check_in.remove_move')} aria-label={t('check_in.remove_move')} onclick={() => moves.splice(i, 1)}>×</button></td>
              </tr>
            {:else if m.amount.trim()}
              <tr>
                <td class="cfp-num">{formatDate(m.date)}</td>
                <td><Swatch colour={a?.colour ?? 'blue-3'} />{a?.name}</td>
                <td>{t(`move.${m.kind}`)}</td>
                <td>{m.other === 'inst' ? t('move.institution') : m.other ? nameOf(Number(m.other)) : '—'}</td>
                <td class="r"><Amount cents={parseCents(m.amount)} /></td>
              </tr>
            {/if}
          {/each}
        </tbody>
      </table>
    {/if}
  </section>
{/if}

<div class="below">
  <div class="notes">
    {#each preview?.flags ?? [] as f (f.message)}
      <div class="cfp-note caution" role="status">
        <Tri />
        <div>
          <p class="cfp-heading caution-text">
            {f.account_id ? t('check_in.flag_heading', { account: nameOf(f.account_id) }) : t('check_in.flag_heading_general')}
          </p>
          <p>{f.message}</p>
        </div>
      </div>
    {/each}
    {#if roomLine.length}<p class="cfp-caption">{t('check_in.room_intro')} {roomLine.join(' ')}</p>{/if}
    {#if problem && step === 1}<p class="cfp-caption">{problem}</p>{/if}
  </div>

  <div class="cfp-panel">
    <header>
      <h2 class="cfp-heading">{t('check_in.summary')}</h2>
      {#if preview && preview.change.from !== preview.change.to}
        <span class="cfp-caption">{t('net_worth.days', { n: daysBetween(preview.change.from, preview.change.to) })}</span>
      {/if}
    </header>
    <table class="cfp-sheet summary">
      <tbody>
        <tr><td>{t('check_in.nw_change')}</td><td class="r"><Amount cents={preview?.change.change ?? null} change /></td></tr>
        <tr><td>{t('net_worth.put_in')}</td><td class="r"><Amount cents={preview?.change.put_in ?? null} /></td></tr>
        <tr><td>{t('net_worth.growth')}</td><td class="r"><Amount cents={preview?.change.growth ?? null} /></td></tr>
        <tr class="total">
          <td>{t('check_in.new_nw')}</td>
          <td class="r"><Amount cents={(preview?.after ?? nw).net_worth.cents} /></td>
        </tr>
      </tbody>
    </table>
    <div class="cfp-pad actions">
      {#if step === 1}
        {#if confirmDiscard}
          <span class="cfp-caption confirm">{t('check_in.discard_confirm')}</span>
          <button class="cfp-btn" type="button" onclick={discard}>{t('check_in.discard_yes')}</button>
          <button class="cfp-btn quiet" type="button" onclick={() => (confirmDiscard = false)}>{t('check_in.cancel')}</button>
        {:else}
          {#if hasDraft}<button class="cfp-btn quiet" type="button" onclick={() => (confirmDiscard = true)}>{t('check_in.discard')}</button>{/if}
          <button class="cfp-btn primary" type="button" disabled={!preview} onclick={() => (step = 2)}>{t('check_in.review')}</button>
        {/if}
      {:else}
        <button class="cfp-btn" type="button" onclick={() => (step = 1)}>{t('check_in.back')}</button>
        <button class="cfp-btn primary" type="button" disabled={!preview} onclick={finish}>{t('check_in.finish')}</button>
      {/if}
    </div>
  </div>
</div>

{#if step === 1 && data.checkIns.length}
  {@const past = data.checkIns.toReversed()}
  <section class="cfp-panel sheet">
    <header><h2 class="cfp-heading">{t('check_in.past')}</h2></header>
    <table class="cfp-sheet">
      <thead>
        <tr class="hdr"><th class="pastdate">{t('col.date')}</th><th>{t('col.accounts_updated')}</th><th></th></tr>
      </thead>
      <tbody>
        {#each showAll ? past : past.slice(0, 5) as c (c.id)}
          <tr class:err={confirmDelete === c.id}>
            <td class="cfp-num">{formatDate(c.date)}</td>
            <td>
              {#if confirmDelete === c.id}
                {t('check_in.delete_confirm', { date: formatDate(c.date) })}
              {:else}
                <span class="cfp-caption">{c.balances.map((b) => nameOf(b.account_id)).join(' · ')}</span>
              {/if}
            </td>
            <td class="r">
              {#if confirmDelete === c.id}
                <button class="cfp-btn" type="button" onclick={() => run(() => deleteCheckIn(c.id)).then(() => (confirmDelete = null))}>
                  {t('check_in.delete_yes')}
                </button>
                <button class="cfp-btn quiet" type="button" onclick={() => (confirmDelete = null)}>{t('check_in.cancel')}</button>
              {:else}
                <button class="cfp-btn quiet" type="button" onclick={() => (confirmDelete = c.id)}>{t('check_in.delete')}</button>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if past.length > 5}
      <div class="cfp-pad more">
        <button class="cfp-btn quiet" type="button" onclick={() => (showAll = !showAll)}>
          {showAll ? t('check_in.show_fewer') : t('check_in.show_all', { n: past.length })}
        </button>
      </div>
    {/if}
  </section>
{/if}

<style>
  .date { width: 180px; }
  .sheet { overflow: hidden; }
  .name { width: 20%; }
  .num { width: 11%; }
  .mdate { width: 130px; }
  .rm { width: 40px; }
  .moves .cell { width: 100%; height: 34px; border: 0; background: transparent; font: 14px var(--font-sans); color: var(--ink); padding: 0; outline: none; }
  .moves .cell:disabled { color: var(--ink-3); }
  .moves .mono { font: 13px var(--font-mono); }
  .moves .bad { color: var(--debit); }
  .small-x { height: 22px; padding: 0 var(--space-1); }
  .quick.quiet { height: 22px; padding: 0; color: var(--ice); font-size: 12px; white-space: nowrap; }
  .confirm { align-self: center; }
  .pastdate { width: 160px; }
  .cfp-sheet thead tr.hdr th.new { background: var(--ice-tint); color: var(--ice); }
  .quiet { color: var(--ink-3); }
  .last :global(.cfp-num:not(.is-neg)) { color: var(--ink-3); }
  /* Typing on the sheet: the active cell gets the ice outline, its row the tint. */
  .checkin tbody tr:focus-within td, .moves tbody tr:focus-within td { background: var(--ice-tint); }
  /* Money in and out of an account that doesn't track them. */
  .checkin tbody tr td.na { background: var(--band); }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  .checkin td.cell-edit:focus-within, .moves td.cell-edit:focus-within { outline: 2px solid var(--ice); outline-offset: -2px; background: var(--sheet); }
  .checkin td.cell-edit, .moves td.cell-edit { padding-top: 0; padding-bottom: 0; }
  .below { display: grid; grid-template-columns: minmax(0, 1fr) 360px; gap: var(--space-6); align-items: start; }
  .notes { display: flex; flex-direction: column; gap: var(--space-3); }
  .caution-text { color: var(--caution); }
  .summary { background: transparent; }
  .actions { display: flex; justify-content: flex-end; gap: var(--space-2); }
  .more { border-top: 1px solid var(--rule); padding-top: var(--space-2); padding-bottom: var(--space-2); }
</style>
