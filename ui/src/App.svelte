<script lang="ts">
  import { addAccount, addCheckIn, getNetWorth, getStatus, kinds, type AccountKind, type NetWorth } from './api';
  import { formatCents, formatDate, t } from './i18n';

  const today = new Date().toLocaleDateString('en-CA'); // YYYY-MM-DD in local time

  let nw = $state<NetWorth | null>(null);
  let error = $state('');

  let newName = $state('');
  let newKind = $state<AccountKind>('tfsa');

  let checkInDate = $state(today);
  let entries = $state<Record<number, string>>({});

  const liability = (k: AccountKind) => k === 'credit_card' || k === 'loan';

  async function run(action: () => Promise<unknown>) {
    error = '';
    try {
      await action();
      nw = await getNetWorth();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }

  let warnings = $state<string[]>([]);
  run(async () => {
    warnings = (await getStatus()).warnings;
  });

  function submitAccount(e: SubmitEvent) {
    e.preventDefault();
    run(async () => {
      await addAccount({ name: newName, kind: newKind });
      newName = '';
    });
  }

  /** "1,234.5" -> 123450. Integer maths only; null if not an amount. */
  function parseCents(input: string): number | null {
    const s = input.replace(/[\s,$]/g, '');
    const m = /^(-?)(\d+)(?:\.(\d{1,2}))?$/.exec(s);
    if (!m) return null;
    const cents = Number(m[2]) * 100 + Number((m[3] ?? '').padEnd(2, '0'));
    return m[1] ? -cents : cents;
  }

  function submitCheckIn(e: SubmitEvent) {
    e.preventDefault();
    const balances: { account_id: number; cents: number }[] = [];
    for (const [id, value] of Object.entries(entries)) {
      if (!value.trim()) continue;
      const cents = parseCents(value);
      if (cents === null) {
        error = t('check_in.bad_amount', { value });
        return;
      }
      balances.push({ account_id: Number(id), cents });
    }
    if (!balances.length) {
      error = t('check_in.nothing');
      return;
    }
    run(async () => {
      await addCheckIn({ date: checkInDate, balances });
      entries = {};
    });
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
            <h2 class="cfp-heading">{t('accounts.title')}</h2>
            <span class="cfp-caption">{t('check_in.help')}</span>
          </header>
          <table class="cfp-sheet">
            <thead>
              <tr class="hdr">
                <th>{t('accounts.col.account')}</th>
                <th>{t('accounts.col.type')}</th>
                <th class="r">{t('accounts.col.balance')}</th>
                <th>{t('accounts.col.as_of')}</th>
                <th class="r">{t('check_in.title')}</th>
              </tr>
            </thead>
            <tbody>
              {#each nw.accounts as line (line.account.id)}
                <tr>
                  <td>{line.account.name}</td>
                  <td class="cfp-caption">{t(`kind.${line.account.kind}`)}</td>
                  <td class="r">
                    {#if line.balance}
                      <span class="cfp-num" class:is-neg={liability(line.account.kind)}>
                        {formatCents(liability(line.account.kind) ? -line.balance.cents : line.balance.cents)}
                      </span>
                    {:else}
                      <span class="cfp-caption">{t('accounts.none')}</span>
                    {/if}
                  </td>
                  <td class="cfp-caption">{line.balance ? formatDate(line.balance.as_of) : ''}</td>
                  <td class="r">
                    <label class="cfp-affix">
                      <span>$</span>
                      <input
                        inputmode="decimal"
                        aria-label={`${t('check_in.title')}: ${line.account.name}`}
                        bind:value={entries[line.account.id]}
                      />
                    </label>
                  </td>
                </tr>
              {/each}
              <tr class="total">
                <td colspan="2">{t('net_worth.total')}</td>
                <td class="r"><span class="cfp-num">{formatCents(nw.net_worth.cents)}</span></td>
                <td colspan="2"></td>
              </tr>
            </tbody>
          </table>
          <div class="cfp-pad actions">
            <label class="cfp-field">
              <span class="cfp-label">{t('check_in.date')}</span>
              <input class="cfp-input" type="date" required bind:value={checkInDate} />
            </label>
            <button class="cfp-btn primary" type="submit">{t('check_in.submit')}</button>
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
    width: 160px;
    margin-left: auto;
  }
</style>
