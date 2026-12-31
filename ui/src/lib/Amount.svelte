<!-- An amount per docs/design "Numbers": negatives in parentheses and red,
     changes with a leading + in ice, nothing recorded as an em dash.
     size: table (default), lg (summary strip). whole: no cents.
     plain: a negative that is nothing to worry about, so not red. -->
<script lang="ts">
  import { formatAmount, formatWhole } from '../i18n';

  let {
    cents,
    change = false,
    size = 'table',
    whole = false,
    plain = false,
  }: { cents: number | null | undefined; change?: boolean; size?: 'table' | 'lg'; whole?: boolean; plain?: boolean } = $props();

  const cls = $derived(size === 'lg' ? 'cfp-num-lg' : 'cfp-num');
  const text = (c: number) => (whole ? formatWhole(c) : formatAmount(c));
</script>

{#if cents == null || (change && cents === 0)}
  <span class="{cls} dash">—</span>
{:else if cents < 0}
  <span class={cls} class:is-neg={!plain}>({text(cents)})</span>
{:else}
  <span class={cls} class:is-pos={change}>{change ? '+' : ''}{text(cents)}</span>
{/if}

<style>
  .dash {
    color: var(--ink-3);
  }
</style>
