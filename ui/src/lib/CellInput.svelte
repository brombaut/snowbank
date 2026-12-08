<!-- An amount typed straight into a sheet cell. Shows the formatted figure
     (thousands separators; liabilities in red parentheses) until focused. -->
<script lang="ts">
  import { formatAmount } from '../i18n';
  import { parseCents } from '../money';

  let {
    value = $bindable(),
    label,
    liability = false,
    placeholder = '',
    col,
    row,
  }: { value: string; label: string; liability?: boolean; placeholder?: string; col: string; row: number } = $props();

  let focused = $state(false);
  const cents = $derived(value.trim() ? parseCents(value) : null);
  const shown = $derived(
    focused || cents === null ? value : liability ? `(${formatAmount(cents)})` : (cents < 0 ? '-' : '') + formatAmount(cents),
  );

  /** Enter moves to the same column in the next row, as in a spreadsheet. */
  function keydown(e: KeyboardEvent) {
    if (e.key !== 'Enter') return;
    e.preventDefault();
    const next = document.querySelector<HTMLInputElement>(`input[data-col="${col}"][data-row="${row + 1}"]`);
    next?.focus();
    next?.select();
  }
</script>

<input
  class="cell"
  class:neg={liability && !focused && cents !== null}
  class:bad={value.trim() !== '' && cents === null}
  aria-label={label}
  inputmode="decimal"
  {placeholder}
  data-col={col}
  data-row={row}
  value={shown}
  oninput={(e) => (value = e.currentTarget.value)}
  onfocus={(e) => {
    // Swap to the raw figure and select it in one step, so typing replaces it.
    focused = true;
    e.currentTarget.value = value;
    e.currentTarget.select();
  }}
  onblur={() => (focused = false)}
  onkeydown={keydown}
/>

<style>
  .cell {
    width: 100%;
    height: 34px;
    border: 0;
    background: transparent;
    text-align: right;
    font: 13px var(--font-mono);
    font-variant-numeric: tabular-nums;
    color: var(--ink);
    padding: 0;
    outline: none;
  }
  .cell::placeholder {
    color: var(--ink-3);
    opacity: 1;
  }
  .neg {
    color: var(--debit);
  }
  .bad {
    color: var(--debit);
    text-decoration: underline wavy;
  }
</style>
