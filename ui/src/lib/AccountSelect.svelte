<!-- A dropdown of accounts, each with its colour beside its name. Built by hand
     because a native option shows only text in some browsers. Focus stays on
     the button; the arrow keys, Home, End and typing a name move in the list. -->
<script lang="ts" generics="T extends string | number | null">
  import type { AccountColour } from '../api';
  import Swatch from './Swatch.svelte';

  let { value = $bindable(), options, label, cell = false, disabled = false, onchange }: {
    value: T;
    /** Choices that aren't accounts have no colour. */
    options: { value: T; label: string; colour?: AccountColour }[];
    label: string;
    /** Drawn as a sheet cell instead of a form field. */
    cell?: boolean;
    disabled?: boolean;
    onchange?: () => void;
  } = $props();

  const id = $props.id();
  let button: HTMLButtonElement;
  let menu: HTMLElement;
  let open = $state(false);
  let active = $state(0);
  const selected = $derived(options.find((o) => o.value === value));

  // Place the list under the button, or above it when there is more room there.
  function place(e: ToggleEvent) {
    if (e.newState !== 'open') return;
    active = Math.max(0, options.findIndex((o) => o.value === value));
    const r = button.getBoundingClientRect();
    const below = innerHeight - r.bottom;
    const up = below < 240 && r.top > below;
    menu.style.left = `${r.left}px`;
    menu.style.minWidth = `${r.width}px`;
    menu.style.top = up ? 'auto' : `${r.bottom + 2}px`;
    menu.style.bottom = up ? `${innerHeight - r.top + 2}px` : 'auto';
    menu.style.maxHeight = `${Math.min(360, (up ? r.top : below) - 8)}px`;
  }

  function toggled(e: ToggleEvent) {
    open = e.newState === 'open';
    if (!open) return;
    button.focus(); // Safari doesn't focus a clicked button.
    show(active);
  }

  function show(i: number) {
    active = i;
    menu.children[i]?.scrollIntoView({ block: 'nearest' });
  }

  function pick(i: number) {
    menu.hidePopover();
    if (!options[i] || options[i].value === value) return;
    value = options[i].value;
    onchange?.();
  }

  let typed = '';
  let typedAt = 0;
  function find(key: string) {
    typed = (Date.now() - typedAt > 700 ? '' : typed) + key.toLowerCase();
    typedAt = Date.now();
    const i = options.findIndex((o) => o.label.toLowerCase().startsWith(typed));
    if (i >= 0) show(i);
  }

  function keydown(e: KeyboardEvent) {
    if (e.ctrlKey || e.metaKey) return;
    const last = options.length - 1;
    if (e.key === 'Tab') {
      if (open) pick(active);
      return;
    }
    const typing = e.key.length === 1 && (e.key !== ' ' || (open && typed !== '' && Date.now() - typedAt <= 700));
    if (!typing && !['Enter', ' ', 'ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key)) return;
    e.preventDefault();
    if (!open) {
      menu.showPopover();
      if (typing) find(e.key);
    } else if (typing) find(e.key);
    else if (e.key === 'Enter' || e.key === ' ') pick(active);
    else show(e.key === 'Home' ? 0 : e.key === 'End' ? last : e.key === 'ArrowDown' ? Math.min(last, active + 1) : Math.max(0, active - 1));
  }
</script>

<svelte:window onscroll={() => open && menu.hidePopover()} onresize={() => open && menu.hidePopover()} />

<button class={cell ? 'as-cell' : 'cfp-input'} type="button" role="combobox" bind:this={button} popovertarget="{id}-list" {disabled}
  aria-label={label} aria-haspopup="listbox" aria-expanded={open} aria-controls="{id}-list" aria-activedescendant={open ? `${id}-${active}` : undefined}
  onkeydown={keydown} onkeyup={(e) => e.key === ' ' && e.preventDefault()}>
  <span class="value">{#if selected?.colour}<Swatch colour={selected.colour} />{/if}<span class="text">{selected?.label ?? ''}</span></span>
  <svg viewBox="0 0 10 6" width="10" height="6" aria-hidden="true"><path d="M1 1l4 4 4-4" /></svg>
</button>
<!-- svelte-ignore a11y_click_events_have_key_events (the button takes the keys) -->
<div class="menu" id="{id}-list" popover bind:this={menu} role="listbox" aria-label={label} onbeforetoggle={place} ontoggle={toggled}>
  {#each options as o, i (o.value)}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus -->
    <div class="option" class:active={i === active} id="{id}-{i}" role="option" aria-selected={o.value === value}
      onpointermove={() => (active = i)} onmousedown={(e) => e.preventDefault()} onclick={() => pick(i)}>
      {#if o.colour}<Swatch colour={o.colour} />{:else}<i class="none"></i>{/if}{o.label}
    </div>
  {/each}
</div>

<style>
  button { display: inline-flex; align-items: center; justify-content: space-between; gap: var(--space-2); text-align: left; cursor: pointer; }
  .cfp-input { width: 190px; }
  .as-cell { width: 100%; height: 34px; border: 0; background: transparent; font: 14px var(--font-sans); color: var(--ink); padding: 0; outline: none; }
  .as-cell:disabled { color: var(--ink-3); cursor: default; }
  .value { display: flex; align-items: center; min-width: 0; }
  .text { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  svg { flex: none; }
  path { fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .menu { position: fixed; inset: auto; margin: 0; padding: var(--space-1) 0; overflow-y: auto; border: 1px solid var(--rule-strong); border-radius: var(--radius-1); background: var(--sheet); color: var(--ink); box-shadow: var(--shadow-sheet); font: 14px/20px var(--font-sans); }
  .option { display: flex; align-items: center; padding: var(--space-1) var(--space-3); white-space: nowrap; cursor: pointer; }
  .option.active { background: var(--ice-tint); }
  .option[aria-selected='true'] { font-weight: 600; }
  .none { width: 10px; margin-right: var(--space-2); flex: none; }
</style>
