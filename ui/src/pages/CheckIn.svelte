<script lang="ts">
  import { addCheckIn, deleteCheckIn, previewCheckIn, type AccountKind, type CheckInResult, type NewCheckIn } from '../api';
  import { data, liability, run, tracksMovements } from '../data.svelte';
  import { daysBetween, formatAmount, formatDate, formatDayMonth, formatDayMonthLong, t } from '../i18n';
  import { centsToInput, parseCents } from '../money';
  import Amount from '../lib/Amount.svelte';
  import Swatch from '../lib/Swatch.svelte';
  import CellInput from '../lib/CellInput.svelte';
  import DateInput from '../lib/DateInput.svelte';
  import Tri from '../lib/Tri.svelte';

  const today = new Date().toLocaleDateString('en-CA'); // YYYY-MM-DD, local time
  const registered: AccountKind[] = ['tfsa', 'rrsp', 'fhsa'];

  /** What the user typed in a row. `other`: money moved directly from or to another institution. */
  interface Row { balance: string; moneyIn: string; moneyOut: string; employer: string; other: boolean }
  /** A direct transfer inferred between two accounts of the same kind. */
  interface Pair { key: string; from: number; to: number; amount: number }
  type Amounts = { balance: number; moneyIn: number; moneyOut: number; employer: number };

  let date = $state(today);
  let rows = $state<Record<number, Row>>({});
  let rejected = $state<string[]>([]); // pairs the user said were a withdrawal and a contribution
  let confirmed = $state<string[]>([]); // pairs whose note the user has dismissed
  let step = $state<1 | 2>(1);
  let showAll = $state(false);
  let preview = $state<CheckInResult | null>(null);
  let problem = $state('');
  let confirmDelete = $state<number | null>(null);

  const nw = $derived(data.nw!);
  const lastDate = $derived(data.checkIns.at(-1)?.date ?? null);
  const nameOf = (id: number | null | undefined) => nw.accounts.find((l) => l.account.id === id)?.account.name ?? '';

  // Fill in last values whenever the data reloads (after a save or delete).
  $effect.pre(() => {
    rows = Object.fromEntries(
      data.nw!.accounts.map((l) => [
        l.account.id,
        { balance: l.balance ? centsToInput(l.balance.cents) : '', moneyIn: '', moneyOut: '', employer: '', other: false },
      ]),
    );
    [rejected, confirmed, step] = [[], [], 1];
  });

  /** A row's amounts in cents (liabilities as the amount owed), or the text that isn't an amount. */
  function amounts(id: number, kind: AccountKind): Amounts | string {
    const r = rows[id];
    const out: number[] = [];
    for (const v of [r.balance, r.moneyIn, r.moneyOut, r.employer]) {
      const c = v.trim() ? parseCents(v) : 0;
      if (c === null) return v;
      out.push(c);
    }
    const [balance, moneyIn, moneyOut, employer] = out;
    return { balance: liability(kind) ? Math.abs(balance) : balance, moneyIn: Math.abs(moneyIn), moneyOut: Math.abs(moneyOut), employer: Math.abs(employer) };
  }

  // Money out of one registered account and into another of the same kind is
  // taken as a direct transfer, unless the user says otherwise.
  const pairs = $derived.by(() => {
    const found: Pair[] = [];
    for (const kind of registered) {
      const accounts = nw.accounts.filter((l) => l.account.kind === kind && rows[l.account.id]);
      const used = new Set<number>();
      for (const out of accounts) {
        const a = amounts(out.account.id, kind);
        if (typeof a === 'string' || !a.moneyOut) continue;
        for (const into of accounts) {
          const b = amounts(into.account.id, kind);
          const key = `${out.account.id}-${into.account.id}`;
          if (into.account.id === out.account.id || used.has(into.account.id) || typeof b === 'string' || !b.moneyIn || rejected.includes(key)) continue;
          used.add(into.account.id);
          found.push({ key, from: out.account.id, to: into.account.id, amount: Math.min(a.moneyOut, b.moneyIn) });
          break;
        }
      }
    }
    return found;
  });

  /** The check-in from rows that changed, or a message saying why there isn't one. */
  function build(): NewCheckIn | string {
    const body: NewCheckIn = { date, balances: [], movements: [] };
    for (const line of nw.accounts) {
      const { id, kind } = line.account;
      if (!rows[id]) continue;
      const a = amounts(id, kind);
      if (typeof a === 'string') return t('check_in.bad_amount', { value: a });
      const changed = !line.balance || a.balance !== line.balance.cents;
      if (!rows[id].balance.trim() || (!changed && !a.moneyIn && !a.moneyOut)) continue;
      body.balances.push({ account_id: id, cents: a.balance });
      const other = rows[id].other;
      let restOut = a.moneyOut;
      let restIn = a.moneyIn;
      for (const p of pairs) {
        if (p.from === id) {
          body.movements!.push({ account_id: id, kind: 'transfer_out', cents: p.amount, counterpart_account_id: p.to });
          restOut -= p.amount;
        }
        if (p.to === id) {
          body.movements!.push({ account_id: id, kind: 'transfer_in', cents: p.amount, counterpart_account_id: p.from });
          restIn -= p.amount;
        }
      }
      if (restOut > 0) body.movements!.push({ account_id: id, kind: other ? 'transfer_out' : 'withdrawal', cents: restOut });
      const employer = Math.min(a.employer, restIn);
      if (employer > 0) body.movements!.push({ account_id: id, kind: 'contribution', cents: employer, employer: true });
      if (restIn - employer > 0) body.movements!.push({ account_id: id, kind: other ? 'transfer_in' : 'contribution', cents: restIn - employer });
    }
    return body.balances.length ? body : t('check_in.nothing');
  }

  const current = $derived(build());
  const inCheckIn = (id: number) => typeof current !== 'string' && current.balances.some((b) => b.account_id === id);
  const newBalance = (id: number) => (typeof current === 'string' ? null : (current.balances.find((b) => b.account_id === id)?.cents ?? null));

  // Preview as the user types: changes, flags and room come from the engine.
  let seq = 0;
  $effect(() => {
    const body = current;
    const mine = ++seq;
    if (typeof body === 'string') {
      [preview, problem] = [null, body];
      return;
    }
    const timer = setTimeout(async () => {
      try {
        const result = await previewCheckIn(body);
        if (mine === seq) [preview, problem] = [result, ''];
      } catch (e) {
        if (mine === seq) [preview, problem] = [null, e instanceof Error ? e.message : String(e)];
      }
    }, 250);
    return () => clearTimeout(timer);
  });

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

  function save() {
    const body = build();
    if (typeof body === 'string') return;
    run(async () => {
      await addCheckIn(body);
      location.hash = '#/';
    });
  }
</script>

{#snippet kindCell(id: number, kind: AccountKind)}
  {@const asTo = pairs.find((p) => p.to === id)}
  {@const asFrom = pairs.find((p) => p.from === id)}
  {@const a = amounts(id, kind)}
  {#if asTo}
    <span class="cfp-badge plain">← {nameOf(asTo.from)}</span>
    <span class="cfp-caption">{t('check_in.transfer_amount', { amount: formatAmount(asTo.amount) })}</span>
  {:else if asFrom}
    <span class="cfp-badge plain">→ {nameOf(asFrom.to)}</span>
    <span class="cfp-caption">{t('check_in.transfer')}</span>
  {:else if typeof a !== 'string' && (a.moneyIn || a.moneyOut)}
    {#if rows[id].other}
      <button class="cfp-badge plain link" type="button" title={t('check_in.undo_other')} disabled={step === 2} onclick={() => (rows[id].other = false)}>
        {t('check_in.transfer_other')}
      </button>
    {:else if step === 1}
      <button class="cfp-btn quiet small" type="button" onclick={() => (rows[id].other = true)}>{t('check_in.mark_transfer')}</button>
    {/if}
  {/if}
  {#if kind === 'rrsp' && typeof a !== 'string' && a.moneyIn > 0}
    {#if step === 1}
      <label class="employer cfp-caption">{t('check_in.incl_employer')}
        <input class="mini" inputmode="decimal" placeholder="0.00" aria-label={`${nameOf(id)}: ${t('check_in.incl_employer')}`} bind:value={rows[id].employer} />
      </label>
    {:else if a.employer}
      <span class="cfp-caption">{t('check_in.incl_employer')} {formatAmount(a.employer)}</span>
    {/if}
  {/if}
{/snippet}

<header class="cfp-pagehead">
  <div>
    <p class="cfp-label">{t('check_in.label')} · {t('check_in.step', { n: step })}</p>
    <h1 class="cfp-display">{t(step === 1 ? 'check_in.title' : 'check_in.review_title', { date: formatDayMonthLong(date || today) })}</h1>
    {#if step === 1 && lastDate}
      <dl class="cfp-meta"><div><dt>{t('check_in.filled_from')}</dt><dd>{formatDate(lastDate)}</dd></div></dl>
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
        <th class="kindcol">{t('col.kind')}</th>
        <th class="r">{t('col.change')}</th>
      </tr>
    </thead>
    <tbody>
      {#each nw.accounts.filter((l) => step === 1 || inCheckIn(l.account.id)) as line, i (line.account.id)}
        {@const a = line.account}
        {@const c = changeFor(a.id)}
        {@const v = amounts(a.id, a.kind)}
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
                {@const b = newBalance(a.id)}
                <Amount cents={b == null ? null : liability(a.kind) ? -b : b} />
              {/if}
            </td>
            {#if tracksMovements(a.kind)}
              <td class="r cell-edit">
                {#if step === 1}<CellInput bind:value={rows[a.id].moneyIn} placeholder="0.00" col="in" row={i} label={`${a.name}: ${t('col.money_in')}`} />
                {:else}<Amount cents={typeof v === 'string' || !v.moneyIn ? null : v.moneyIn} />{/if}
              </td>
              <td class="r cell-edit">
                {#if step === 1}<CellInput bind:value={rows[a.id].moneyOut} placeholder="0.00" col="out" row={i} label={`${a.name}: ${t('col.money_out')}`} />
                {:else}<Amount cents={typeof v === 'string' || !v.moneyOut ? null : v.moneyOut} />{/if}
              </td>
              <td class="kind">{@render kindCell(a.id, a.kind)}</td>
            {:else}
              <td></td><td></td><td></td>
            {/if}
            <td class="r"><Amount cents={inCheckIn(a.id) && c?.start != null ? c.change : null} change /></td>
          </tr>
        {/if}
      {/each}
    </tbody>
  </table>
</section>

<div class="below">
  <div class="notes">
    {#each pairs.filter((p) => !confirmed.includes(p.key)) as p (p.key)}
      {@const from = nw.accounts.find((l) => l.account.id === p.from)!}
      <div class="cfp-note caution" role="status">
        <Tri />
        <div>
          <p class="cfp-heading caution-text">{t('check_in.flag_heading', { account: from.account.name })}</p>
          <p>
            {t('check_in.pair_note', {
              from: from.account.name,
              before: formatAmount(from.balance?.cents ?? 0),
              after: formatAmount(newBalance(p.from) ?? from.balance?.cents ?? 0),
              to: nameOf(p.to),
            })}{#if from.account.kind === 'tfsa'}{t('check_in.pair_note_tfsa')}{/if}{t('check_in.pair_note_end')}
          </p>
          <p class="actions-row">
            <button class="cfp-btn" type="button" onclick={() => (confirmed = [...confirmed, p.key])}>{t('check_in.keep_transfer')}</button>
            <button class="cfp-btn quiet" type="button" onclick={() => (rejected = [...rejected, p.key])}>{t('check_in.was_withdrawal')}</button>
          </p>
        </div>
      </div>
    {/each}
    {#each preview?.flags ?? [] as f (f.message)}
      {@const involved = rejected.filter((k) => k.split('-').map(Number).includes(f.account_id ?? -1))}
      <div class="cfp-note caution" role="status">
        <Tri />
        <div>
          <p class="cfp-heading caution-text">
            {f.account_id ? t('check_in.flag_heading', { account: nameOf(f.account_id) }) : t('check_in.flag_heading_general')}
          </p>
          <p>{f.message}</p>
          {#if f.code === 'withdraw_redeposit' && involved.length}
            <p class="actions-row">
              <button class="cfp-btn" type="button" onclick={() => (rejected = rejected.filter((k) => !involved.includes(k)))}>{t('check_in.mark_both')}</button>
            </p>
          {/if}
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
        {#if preview?.change.added}
          <tr><td>{t('check_in.added')}</td><td class="r"><Amount cents={preview.change.added} /></td></tr>
        {/if}
        <tr class="total">
          <td>{t('check_in.new_nw')}</td>
          <td class="r"><Amount cents={(preview?.after ?? nw).net_worth.cents} /></td>
        </tr>
      </tbody>
    </table>
    <div class="cfp-pad actions">
      {#if step === 1}
        <button class="cfp-btn" type="button" onclick={() => history.back()}>{t('check_in.back')}</button>
        <button class="cfp-btn primary" type="button" disabled={!preview} onclick={() => (step = 2)}>{t('check_in.review')}</button>
      {:else}
        <button class="cfp-btn" type="button" onclick={() => (step = 1)}>{t('check_in.back')}</button>
        <button class="cfp-btn primary" type="button" disabled={!preview} onclick={save}>{t('check_in.save')}</button>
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
  .kindcol { width: 22%; }
  .pastdate { width: 160px; }
  .cfp-sheet thead tr.hdr th.new { background: var(--ice-tint); color: var(--ice); }
  .quiet { color: var(--ink-3); }
  .last :global(.cfp-num:not(.is-neg)) { color: var(--ink-3); }
  /* Typing on the sheet: the active cell gets the ice outline, its row the tint. */
  .checkin tbody tr:focus-within td { background: var(--ice-tint); }
  .checkin td.cell-edit:focus-within { outline: 2px solid var(--ice); outline-offset: -2px; background: var(--sheet); }
  .checkin td.cell-edit { padding-top: 0; padding-bottom: 0; }
  .kind { font-size: 12px; }
  .kind .cfp-caption { margin-left: var(--space-1); }
  .small { height: 22px; font-size: 12px; padding: 0 var(--space-1); visibility: hidden; }
  tr:hover .small, tr:focus-within .small { visibility: visible; }
  .link { cursor: pointer; }
  .employer { display: flex; align-items: center; gap: var(--space-1); margin-top: 2px; }
  .mini { width: 80px; height: 22px; border: 1px solid var(--rule); background: var(--sheet); text-align: right; font: 12px var(--font-mono); padding: 0 var(--space-1); }
  .below { display: grid; grid-template-columns: minmax(0, 1fr) 360px; gap: var(--space-6); align-items: start; }
  .notes { display: flex; flex-direction: column; gap: var(--space-3); }
  .caution-text { color: var(--caution); }
  .actions-row { margin-top: var(--space-2); display: flex; gap: var(--space-2); }
  .summary { background: transparent; }
  .actions { display: flex; justify-content: flex-end; gap: var(--space-2); }
  .more { border-top: 1px solid var(--rule); padding-top: var(--space-2); padding-bottom: var(--space-2); }
</style>
