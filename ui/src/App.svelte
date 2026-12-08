<script lang="ts">
  import {
    addAccount, addCheckIn, getNetWorth, getStatus, kinds, previewCheckIn,
    type AccountKind, type Flag, type NetWorth, type NewCheckIn,
  } from './api';
  import { formatCents, formatDate, t } from './i18n';

  const today = new Date().toLocaleDateString('en-CA'); // YYYY-MM-DD in local time

  let nw = $state<NetWorth | null>(null);
  let warnings = $state<string[]>([]);
  let error = $state('');

  let newName = $state('');
  let newKind = $state<AccountKind>('tfsa');
  let newShare = $state(100);
  let newBalance = $state('');

  interface Row { balance: string; moneyIn: string; moneyOut: string; transfer: boolean }
  let checkInDate = $state(today);
  let rows = $state<Record<number, Row>>({});
  /** A previewed check-in with flags, waiting for "Save anyway". */
  let pending = $state<{ body: NewCheckIn; flags: Flag[] } | null>(null);

  const liability = (k: AccountKind) => k === 'credit_card' || k === 'loan';
  // Matches AccountKind::tracks_movements in crates/engine.
  const tracksMovements = (k: AccountKind) => ['tfsa', 'rrsp', 'fhsa', 'non_registered'].includes(k);

  /** 123450 -> "1234.50", for pre-filling inputs. */
  function centsToInput(cents: number): string {
    const abs = Math.abs(cents);
    return `${cents < 0 ? '-' : ''}${Math.trunc(abs / 100)}.${String(abs % 100).padStart(2, '0')}`;
  }

  /** "1,234.5" -> 123450. Integer maths only; null if not an amount. */
  function parseCents(input: string): number | null {
    const s = input.replace(/[\s,$]/g, '');
    const m = /^(-?)(\d+)(?:\.(\d{1,2}))?$/.exec(s);
    if (!m) return null;
    const cents = Number(m[2]) * 100 + Number((m[3] ?? '').padEnd(2, '0'));
    return m[1] ? -cents : cents;
  }

  async function load() {
    nw = await getNetWorth();
    rows = Object.fromEntries(
      nw.accounts.map((l) => [
        l.account.id,
        { balance: l.balance ? centsToInput(l.balance.cents) : '', moneyIn: '', moneyOut: '', transfer: false },
      ]),
    );
  }

  /** Runs an API action, then reloads unless the action returns false. */
  async function run(action: () => Promise<unknown>) {
    error = '';
    try {
      if ((await action()) !== false) await load();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }

  run(async () => {
    warnings = (await getStatus()).warnings;
  });

  function submitAccount(e: SubmitEvent) {
    e.preventDefault();
    const cents = newBalance.trim() ? parseCents(newBalance) : null;
    if (newBalance.trim() && cents === null) {
      error = t('check_in.bad_amount', { value: newBalance });
      return;
    }
    run(async () => {
      const account = await addAccount({ name: newName, kind: newKind, share_pct: newShare });
      if (cents !== null) {
        await addCheckIn({ date: today, balances: [{ account_id: account.id, cents }] });
      }
      newName = '';
      newShare = 100;
      newBalance = '';
    });
  }

  /** Builds the check-in from rows that changed; an error message if an amount is bad. */
  function buildCheckIn(): NewCheckIn | string {
    const body: NewCheckIn = { date: checkInDate, balances: [], movements: [] };
    for (const line of nw?.accounts ?? []) {
      const id = line.account.id;
      const row = rows[id];
      const amounts: number[] = [];
      for (const value of [row.balance, row.moneyIn, row.moneyOut]) {
        const cents = value.trim() ? parseCents(value) : 0;
        if (cents === null) return t('check_in.bad_amount', { value });
        amounts.push(cents);
      }
      const [balance, moneyIn, moneyOut] = amounts;
      const changed = !line.balance || balance !== line.balance.cents;
      if (!row.balance.trim() || (!changed && !moneyIn && !moneyOut)) continue;
      body.balances.push({ account_id: id, cents: balance });
      if (moneyIn) body.movements!.push({ account_id: id, kind: row.transfer ? 'transfer_in' : 'contribution', cents: moneyIn });
      if (moneyOut) body.movements!.push({ account_id: id, kind: row.transfer ? 'transfer_out' : 'withdrawal', cents: moneyOut });
    }
    return body.balances.length ? body : t('check_in.nothing');
  }

  function submitCheckIn(e: SubmitEvent) {
    e.preventDefault();
    const body = buildCheckIn();
    if (typeof body === 'string') {
      error = body;
      return;
    }
    run(async () => {
      const { flags } = await previewCheckIn(body);
      if (flags.length) {
        pending = { body, flags }; // keep the entries on screen
        return false;
      }
      await addCheckIn(body);
    });
  }

  function saveAnyway() {
    const body = pending!.body;
    pending = null;
    run(() => addCheckIn(body));
  }
</script>

{#snippet logo()}
  <svg class="cfp-logo" viewBox="0 0 64 64" aria-hidden="true">
    <path class="l1" d="M2 26.0 C14 17.6, 24 23.2, 36 16.2 S54 7.8, 62 3.6 L62 56 L2 56 Z" />
    <path class="l2" d="M2 35.0 C14 26.6, 24 32.2, 36 25.2 S54 16.8, 62 12.6 L62 56 L2 56 Z" />
    <path class="l3" d="M2 44.0 C14 35.6, 24 41.2, 36 34.2 S54 25.8, 62 21.6 L62 56 L2 56 Z" />
    <line x1="1" x2="63" y1="58" y2="58" />
  </svg>
{/snippet}

<div class="cfp-app">
  <nav class="cfp-side">
    <div class="cfp-mark">{@render logo()} Snowbank</div>
    <a class="cfp-nav on" href="/" aria-current="page">{t('nav.net_worth')}</a>
  </nav>

  <main class="cfp-main">
    <header class="cfp-pagehead">
      <div>
        <h1 class="cfp-display">{t('net_worth.title')}</h1>
        {#if nw}<p class="cfp-caption">{t('net_worth.as_of', { date: formatDate(nw.as_of) })}</p>{/if}
      </div>
    </header>

    {#each warnings as w (w)}
      <div class="cfp-note caution" role="status">{w}</div>
    {/each}

    {#if error}
      <div class="cfp-note over" role="alert">{error}</div>
    {/if}

    {#if nw}
      <div class="cfp-strip">
        <div>
          <span class="cfp-label">{t('net_worth.assets')}</span>
          <span class="cfp-num-lg">{formatCents(nw.assets.cents)}</span>
        </div>
        <div>
          <span class="cfp-label">{t('net_worth.liabilities')}</span>
          <span class="cfp-num-lg">{formatCents(nw.liabilities.cents)}</span>
        </div>
        <div>
          <span class="cfp-label">{t('net_worth.total')}</span>
          <span class="cfp-num-xl" class:is-neg={nw.net_worth.cents < 0}>{formatCents(nw.net_worth.cents)}</span>
        </div>
      </div>

      {#if nw.accounts.length}
        <form class="cfp-panel" onsubmit={submitCheckIn}>
          <header>
            <h2 class="cfp-heading">{t('check_in.title')}</h2>
            <span class="cfp-caption">{t('check_in.help')}</span>
          </header>
          <table class="cfp-sheet">
            <thead>
              <tr class="hdr">
                <th>{t('accounts.col.account')}</th>
                <th>{t('accounts.col.as_of')}</th>
                <th class="r">{t('accounts.col.balance')}</th>
                <th class="r">{t('check_in.money_in')}</th>
                <th class="r">{t('check_in.money_out')}</th>
                <th>{t('check_in.transfer')}</th>
              </tr>
            </thead>
            <tbody>
              {#each nw.accounts as line (line.account.id)}
                {@const a = line.account}
                {#if rows[a.id]}
                  <tr class:flag={pending?.flags.some((f) => f.account_id === a.id)}>
                    <td>
                      {a.name}
                      <div class="cfp-caption">
                        {t(`kind.${a.kind}`)}{#if a.share_pct < 100}{' · '}{t('accounts.share', { pct: String(a.share_pct) })}
                          {#if line.counted}{` (${formatCents(line.counted.cents)})`}{/if}{/if}
                      </div>
                    </td>
                    <td class="cfp-caption">{line.balance ? formatDate(line.balance.as_of) : t('accounts.none')}</td>
                    <td class="r">
                      <label class="cfp-affix" class:debt={liability(a.kind)}>
                        <span>$</span>
                        <input inputmode="decimal" aria-label={`${t('accounts.col.balance')}: ${a.name}`} bind:value={rows[a.id].balance} />
                      </label>
                    </td>
                    {#if tracksMovements(a.kind)}
                      <td class="r">
                        <label class="cfp-affix"><span>$</span>
                          <input inputmode="decimal" aria-label={`${t('check_in.money_in')}: ${a.name}`} bind:value={rows[a.id].moneyIn} />
                        </label>
                      </td>
                      <td class="r">
                        <label class="cfp-affix"><span>$</span>
                          <input inputmode="decimal" aria-label={`${t('check_in.money_out')}: ${a.name}`} bind:value={rows[a.id].moneyOut} />
                        </label>
                      </td>
                      <td>
                        <input type="checkbox" aria-label={`${t('check_in.transfer')}: ${a.name}`} bind:checked={rows[a.id].transfer} />
                      </td>
                    {:else}
                      <td colspan="3"></td>
                    {/if}
                  </tr>
                {/if}
              {/each}
              <tr class="total">
                <td colspan="2">{t('net_worth.total')}</td>
                <td class="r"><span class="cfp-num">{formatCents(nw.net_worth.cents)}</span></td>
                <td colspan="3"></td>
              </tr>
            </tbody>
          </table>
          {#if pending}
            <div class="cfp-pad notes">
              {#each pending.flags as f (f.message)}
                <div class="cfp-note caution" role="status">{f.message}</div>
              {/each}
            </div>
          {/if}
          <div class="cfp-pad actions">
            <label class="cfp-field">
              <span class="cfp-label">{t('check_in.date')}</span>
              <input class="cfp-input" type="date" required bind:value={checkInDate} />
            </label>
            {#if pending}
              <button class="cfp-btn primary" type="button" onclick={saveAnyway}>{t('check_in.save_anyway')}</button>
              <button class="cfp-btn" type="button" onclick={() => (pending = null)}>{t('check_in.keep_editing')}</button>
            {:else}
              <button class="cfp-btn primary" type="submit">{t('check_in.submit')}</button>
            {/if}
          </div>
        </form>
      {:else}
        <div class="cfp-note">{t('accounts.empty')}</div>
      {/if}

      <form class="cfp-panel" onsubmit={submitAccount}>
        <header><h2 class="cfp-heading">{t('add_account.title')}</h2></header>
        <div class="cfp-pad actions">
          <label class="cfp-field grow">
            <span class="cfp-label">{t('add_account.name')}</span>
            <input class="cfp-input" required bind:value={newName} />
          </label>
          <label class="cfp-field">
            <span class="cfp-label">{t('add_account.kind')}</span>
            <select class="cfp-input" bind:value={newKind}>
              {#each kinds as k (k)}<option value={k}>{t(`kind.${k}`)}</option>{/each}
            </select>
          </label>
          <label class="cfp-field">
            <span class="cfp-label">{t('add_account.balance')}</span>
            <span class="cfp-affix"><span>$</span><input inputmode="decimal" bind:value={newBalance} /></span>
          </label>
          <label class="cfp-field">
            <span class="cfp-label">{t('add_account.share')}</span>
            <input class="cfp-input num share" type="number" min="1" max="100" required bind:value={newShare} />
          </label>
          <button class="cfp-btn" type="submit">{t('add_account.submit')}</button>
        </div>
      </form>
    {/if}
  </main>
</div>

<style>
  .actions {
    display: flex;
    align-items: flex-end;
    gap: var(--space-4);
  }
  .grow {
    flex: 1;
    max-width: 320px;
  }
  .cfp-affix {
    width: 140px;
    margin-left: auto;
  }
  .cfp-affix.debt input {
    color: var(--debit);
  }
  .notes {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding-bottom: 0;
  }
  .share {
    width: 80px;
  }
</style>
