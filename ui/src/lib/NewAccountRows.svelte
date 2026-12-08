<!-- First run: accounts typed straight into the sheet (Name, Type, Balance,
     Your share). Enter adds the account. -->
<script lang="ts">
  import { addAccount, kinds, nextColour, type AccountColour, type AccountKind } from '../api';
  import ColourPicker from './ColourPicker.svelte';
  import { data, liability, run } from '../data.svelte';
  import { t } from '../i18n';
  import { parseCents } from '../money';

  let { date }: { date: string } = $props();

  let open = $state(true);
  let name = $state('');
  let kind = $state<AccountKind>('cash');
  // The next unused colour until the user picks one.
  let picked = $state<AccountColour | null>(null);
  const suggested = $derived(nextColour(data.nw?.accounts.map((l) => l.account.colour) ?? []));
  let colour = {
    get value() { return picked ?? suggested; },
    set value(c: AccountColour) { picked = c; },
  };
  let balance = $state('');
  let share = $state('100');
  let nameInput = $state<HTMLInputElement | null>(null);

  function add() {
    if (!name.trim()) return;
    const cents = balance.trim() ? parseCents(balance) : null;
    if (balance.trim() && cents === null) {
      data.error = t('check_in.bad_amount', { value: balance });
      return;
    }
    run(async () => {
      await addAccount({ name, kind, colour: colour.value, share_pct: Number(share) || 100, balance: cents == null ? null : liability(kind) ? Math.abs(cents) : cents, as_of: date });
      [name, balance, share] = ['', '', '100'];
      picked = null;
      requestAnimationFrame(() => nameInput?.focus());
    });
  }

  // Enter adds the account, as it would submit a form.
  function keydown(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      e.preventDefault();
      add();
    }
  }
</script>

{#if open}
  <tr class="new">
    <td class="cell-edit"><span class="name"><ColourPicker bind:value={colour.value} /><input class="cell" bind:this={nameInput} placeholder={t('accounts.name')} aria-label={t('accounts.name')} bind:value={name} onkeydown={keydown} /></span></td>
    <td class="cell-edit">
      <select class="cell" aria-label={t('col.type')} bind:value={kind} onkeydown={keydown}>
        {#each kinds as k (k)}<option value={k}>{t(`kind.${k}`)}</option>{/each}
      </select>
    </td>
    <td class="cell-edit r"><input class="cell num" class:neg={liability(kind)} inputmode="decimal" placeholder="0.00" aria-label={t('accounts.balance_today')} bind:value={balance} onkeydown={keydown} /></td>
    <td class="cell-edit r"><input class="cell num" inputmode="numeric" aria-label={t('col.your_share')} bind:value={share} onkeydown={keydown} /><span class="pct">%</span></td>
  </tr>
{/if}
<tr class="more">
  <td colspan="4">
    <button class="add" type="button" onclick={() => (name.trim() ? add() : ((open = true), requestAnimationFrame(() => nameInput?.focus())))}>
      + {t('accounts.add')}
    </button>
  </td>
</tr>

<style>
  .cell { width: 100%; height: 34px; border: 0; background: transparent; font: 14px var(--font-sans); color: var(--ink); padding: 0; outline: none; }
  .cell::placeholder { color: var(--ink-3); opacity: 1; }
  .num { font: 13px var(--font-mono); text-align: right; width: calc(100% - 14px); }
  .neg { color: var(--debit); }
  .pct { font: 13px var(--font-mono); color: var(--ink-3); }
  .name { display: flex; align-items: center; gap: var(--space-2); }
  td.cell-edit { padding-top: 0; padding-bottom: 0; }
  td.cell-edit:focus-within { outline: 2px solid var(--ice); outline-offset: -2px; }
  tr.new:focus-within td { background: var(--ice-tint); }
  tr.new:focus-within td.cell-edit:focus-within { background: var(--sheet); }
  .add { border: 0; background: none; color: var(--ink-3); font: 14px var(--font-sans); cursor: pointer; padding: 0; }
  .add:hover { color: var(--ink); }
</style>
