<script lang="ts">
  import type { Component } from 'svelte';
  import { data, run } from './data.svelte';
  import { formatWhen, t, type Key } from './i18n';
  import Logo from './lib/Logo.svelte';
  import NetWorth from './pages/NetWorth.svelte';
  import CashFlow from './pages/CashFlow.svelte';
  import CheckIn from './pages/CheckIn.svelte';
  import Accounts from './pages/Accounts.svelte';
  import Expenses from './pages/Expenses.svelte';
  import FirstRun from './pages/FirstRun.svelte';
  import Import from './pages/Import.svelte';
  import Investments from './pages/Investments.svelte';
  import Projection from './pages/Projection.svelte';
  import Room from './pages/Room.svelte';

  // Hash routes: #/, #/investments, #/projection, #/check-in, #/room, #/cash-flow, #/expenses, #/accounts, #/import.
  // Cash flow (to look at) and Expenses & pay (to enter) have views after a second slash: #/cash-flow/pay, #/expenses/bills
  const pages = [
    // By topic, a line before each group: what you have, what comes in and goes out, setup.
    { path: '', label: 'nav.net_worth', page: NetWorth },
    { path: 'investments', label: 'nav.investments', page: Investments },
    { path: 'projection', label: 'nav.projection', page: Projection },
    { path: 'room', label: 'nav.room', page: Room },
    { path: 'check-in', label: 'nav.check_in', page: CheckIn },
    { path: 'cash-flow', label: 'nav.cash_flow', page: CashFlow, group: true },
    { path: 'expenses', label: 'nav.expenses', page: Expenses },
    { path: 'accounts', label: 'nav.accounts', page: Accounts, group: true },
    { path: 'import', label: 'nav.import', page: Import },
  ] as { path: string; label: Key; page: Component<{ view: string }>; group?: boolean }[];

  let hash = $state(location.hash);
  const [path, view] = $derived(hash.replace(/^#\//, '').split('/'));
  const current = $derived(pages.find((p) => p.path === path) ?? pages[0]);

  /** First run: shown until the user leaves setup, decided on the first load. */
  let setup = $state<boolean | null>(null);
  run(async () => {}).then(() => (setup ??= data.nw?.accounts.length === 0));
</script>

<svelte:window onhashchange={() => (hash = location.hash)} />

{#snippet notes()}
  {#each data.status?.warnings ?? [] as w (w)}
    <div class="cfp-note caution" role="status">{w}</div>
  {/each}
  {#if data.error}
    <div class="cfp-note over" role="alert">{data.error}</div>
  {/if}
{/snippet}

{#if setup}
  <FirstRun {notes} done={() => (setup = false)} />
{:else if setup === false}
  <div class="cfp-app">
    <nav class="cfp-side">
      <div class="cfp-mark"><Logo /> Snowbank</div>
      {#each pages as p (p.path)}
        {#if p.group}<hr class="rule" />{/if}
        <a class="cfp-nav" class:on={p === current} href={`#/${p.path}`} aria-current={p === current ? 'page' : undefined}>
          {t(p.label)}
        </a>
      {/each}
      {#if data.status}
        <div class="foot">
          <p class="cfp-label">{t('side.data_folder')}</p>
          <p class="cfp-caption folder">{data.status.data_folder}</p>
          <p class="cfp-caption">
            {data.status.last_backup ? t('side.backed_up', { when: formatWhen(data.status.last_backup) }) : t('side.not_backed_up')}
          </p>
        </div>
      {/if}
    </nav>
    <main class="cfp-main">
      {@render notes()}
      {#if data.nw}
        <current.page view={view ?? ''} />
      {/if}
    </main>
  </div>
{:else if data.error}
  <main class="cfp-main">{@render notes()}</main>
{/if}

<style>
  .rule { border: 0; border-top: 1px solid rgb(255 255 255 / 0.16); margin: var(--space-3) var(--space-4); }
  .folder {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
</style>
