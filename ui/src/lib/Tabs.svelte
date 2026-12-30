<!-- A page's views, as links under its title. The first is the page's own address. -->
<script lang="ts">
  let { page, tabs, on }: {
    /** The page's path, e.g. 'expenses'. */
    page: string;
    tabs: { path: string; name: string }[];
    on: string;
  } = $props();
</script>

<nav class="tabs">
  {#each tabs as x (x.path)}
    <a href={`#/${page}${x.path && `/${x.path}`}`} class:on={x.path === on} aria-current={x.path === on ? 'page' : undefined}>{x.name}</a>
  {/each}
</nav>

<style>
  .tabs { display: flex; gap: var(--space-6); border-bottom: 1px solid var(--rule); }
  a { padding: 0 0 var(--space-2); margin-bottom: -1px; border-bottom: 2px solid transparent; color: var(--ink-2); text-decoration: none; font-size: 15px; }
  a:hover { color: var(--ice); }
  a:focus-visible { outline: 2px solid var(--ice); outline-offset: 2px; }
  .on { color: var(--ink); border-color: var(--ice); font-weight: 600; }
</style>
