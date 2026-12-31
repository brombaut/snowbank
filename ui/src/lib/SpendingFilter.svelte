<!-- The menus that choose which expenses to show: a category or group, and a period. -->
<script lang="ts">
  import type { Category, Expense } from '../api';
  import { byGroup } from '../categories';
  import { formatMonthYear, t } from '../i18n';

  let { expenses, categories, period = $bindable(), filter = $bindable(), disabled = false }: {
    /** Newest first. */
    expenses: Expense[];
    categories: Category[];
    /** What the dates start with: '' for all, '2026' or '2026-11'. */
    period: string;
    /** 'all', 'g:Food' for a group, or a category id. */
    filter: string;
    disabled?: boolean;
  } = $props();

  /** Year -> its months with expenses, newest first. */
  const months = $derived.by(() => {
    const m = new Map<string, Set<string>>();
    for (const { date } of expenses) m.set(date.slice(0, 4), (m.get(date.slice(0, 4)) ?? new Set()).add(date.slice(0, 7)));
    return [...m];
  });
</script>

<select class="cfp-input" aria-label={t('expenses.category')} {disabled} bind:value={filter}>
  <option value="all">{t('expenses.all_categories')}</option>
  {#each byGroup(categories) as [group, list] (group)}
    <optgroup label={group}>
      <option value="g:{group}">{t('expenses.all_of', { name: group })}</option>
      {#each list as c (c.id)}<option value={String(c.id)}>{c.name}</option>{/each}
    </optgroup>
  {/each}
</select>
<select class="cfp-input" aria-label={t('expenses.period')} {disabled} bind:value={period}>
  <option value="">{t('expenses.all_dates')}</option>
  {#each months as [year, list] (year)}
    <optgroup label={year}>
      <option value={year}>{t('expenses.all_of', { name: year })}</option>
      {#each [...list] as m (m)}<option value={m}>{formatMonthYear(`${m}-01`)}</option>{/each}
    </optgroup>
  {/each}
</select>

<style>
  select { max-width: 140px; }
</style>
