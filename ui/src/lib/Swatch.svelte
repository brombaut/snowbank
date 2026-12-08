<!-- An account's colour, beside its name. -->
<script lang="ts">
  import type { AccountColour } from '../api';
  let { colour }: { colour: AccountColour } = $props();
</script>

<i class="sw" style:background={`var(--account-${colour})`} aria-hidden="true"></i>

<style>
  .sw { display: inline-block; width: 10px; height: 10px; border-radius: var(--radius-1); margin-right: var(--space-2); vertical-align: 0; flex: none; }
</style>
