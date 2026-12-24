<!-- The options of a category select, by group. -->
<script lang="ts">
  import type { Category } from '../api';
  import { byGroup } from '../categories';

  let { categories }: { categories: Category[] } = $props();
</script>

{#each byGroup(categories) as [group, list] (group)}
  <optgroup label={group}>
    {#each list as c (c.id)}<option value={c.id}>{c.name}</option>{/each}
  </optgroup>
{/each}
