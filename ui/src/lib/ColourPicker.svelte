<!-- The account's swatch as a button; it opens the account colours as a
     grid: one row per colour family, shaded light to dark across. -->
<script lang="ts">
  import { colourFamilies, colourRows, type AccountColour } from '../api';
  import { t } from '../i18n';

  let { value = $bindable() }: { value: AccountColour } = $props();
  const id = `colours-${Math.random().toString(36).slice(2)}`;
  let menu = $state<HTMLElement | null>(null);
  let button = $state<HTMLButtonElement | null>(null);

  // Place the menu under the button (popovers sit in the top layer).
  function place(e: Event) {
    if ((e as ToggleEvent).newState !== 'open' || !button || !menu) return;
    const r = button.getBoundingClientRect();
    menu.style.left = `${r.left}px`;
    menu.style.top = `${r.bottom + 4}px`;
    menu.querySelector<HTMLButtonElement>('[aria-pressed=true]')?.focus();
  }

  function pick(c: AccountColour) {
    value = c;
    menu?.hidePopover();
    button?.focus();
  }
</script>

<button class="sw" type="button" bind:this={button} popovertarget={id} style:background={`var(--account-${value})`} aria-label={t('accounts.colour')} title={t('accounts.colour_tip')}></button>
<div class="menu" {id} popover bind:this={menu} ontoggle={place} role="group" aria-label={t('accounts.colour')}>
  {#each colourRows as row, r (r)}
    {#each row as c, i (c)}
      <button class="sw" type="button" style:background={`var(--account-${c})`} aria-pressed={c === value} aria-label={`${t(`colour.${colourFamilies[r]}`)} ${i + 1}`} onclick={() => pick(c)}></button>
    {/each}
  {/each}
</div>

<style>
  .sw { width: 16px; height: 16px; padding: 0; border: 0; border-radius: var(--radius-1); cursor: pointer; flex: none; vertical-align: middle; }
  .sw:focus-visible { outline: 2px solid var(--ice); outline-offset: 2px; }
  .menu { position: fixed; inset: auto; margin: 0; padding: var(--space-2); border: 1px solid var(--rule-strong); border-radius: var(--radius-1); background: var(--sheet); box-shadow: var(--shadow-sheet); }
  .menu:popover-open { display: grid; grid-template-columns: repeat(4, 20px); gap: 6px; }
  .menu .sw { width: 20px; height: 20px; }
  .menu [aria-pressed='true'] { outline: 2px solid var(--ink); outline-offset: 2px; }
</style>
