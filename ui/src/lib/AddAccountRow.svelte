<!-- The last row of an accounts sheet: an Add account button that opens a
     row to type a new account straight in; it closes once added or cancelled. -->
<script lang="ts">
  import { addAccount, kinds, nextColour, type AccountColour, type AccountKind } from '../api';
  import ColourPicker from './ColourPicker.svelte';
  import { data, run } from '../data.svelte';
  import { t } from '../i18n';
  import { parseCents } from '../money';

  let { date }: { date: string } = $props();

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
  let share = $state(100);
  let open = $state(false);
  const focus = (el: HTMLInputElement) => el.focus();

  function close() {
    [name, balance, share] = ['', '', 100];
    picked = null;
    open = false;
  }

  function add(e: SubmitEvent) {
    e.preventDefault();
    const cents = balance.trim() ? parseCents(balance) : null;
    if (balance.trim() && cents === null) {
      data.error = t('check_in.bad_amount', { value: balance });
      return;
    }
    run(async () => {
      await addAccount({ name, kind, colour: colour.value, share_pct: share, balance: cents, as_of: date });
      close();
    });
  }
</script>

<tr class="add" class:open>
  <td colspan="5">
    {#if !open}
      <button class="cfp-btn quiet" type="button" onclick={() => (open = true)}>+ {t('accounts.add')}</button>
    {:else}
    <form onsubmit={add}>
      <ColourPicker bind:value={colour.value} />
      <input class="cfp-input grow" use:focus placeholder={t('accounts.name')} aria-label={t('accounts.name')} required bind:value={name} />
      <select class="cfp-input" aria-label={t('col.type')} bind:value={kind}>
        {#each kinds as k (k)}<option value={k}>{t(`kind.${k}`)}</option>{/each}
      </select>
      <input class="cfp-input num" placeholder={t('accounts.balance_today')} aria-label={t('accounts.balance_today')} inputmode="decimal" bind:value={balance} />
      <input class="cfp-input num share" type="number" min="1" max="100" aria-label={t('col.share')} required bind:value={share} />
      <span class="cfp-caption">%</span>
      <button class="cfp-btn" type="submit">{t('accounts.add')}</button>
      <button class="cfp-btn quiet" type="button" onclick={close}>{t('accounts.cancel')}</button>
    </form>
    {/if}
  </td>
</tr>

<style>
  form {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }
  .grow {
    flex: 1;
  }
  .num {
    width: 140px;
  }
  .share {
    width: 64px;
  }
  .add.open td {
    background: var(--paper);
  }
</style>
