<!-- A category in two menus: its group, then the category. Bills are a group
     of their own, first. Choosing a group with one category chooses that too. -->
<script lang="ts">
  import type { Bills, Category } from '../api';
  import { byGroup } from '../categories';
  import { t } from '../i18n';

  let { value, bills, billName, categories, label, disabled = false, pick }: {
    /** 'c12' for a category, 'b3' for a bill, '' for neither. */
    value: string;
    bills: Bills['bills'];
    billName: (id: number) => string;
    categories: Category[];
    /** What it is for, to tell one pair of menus from another. */
    label: string;
    disabled?: boolean;
    pick: (value: string) => void;
  } = $props();

  // No category group can have this name: groups aren't empty.
  const BILLS = ' ';
  const groups = $derived(byGroup(categories));
  const groupOf = (v: string) => (v.startsWith('b') ? BILLS : categories.find((c) => `c${c.id}` === v)?.group);
  /** Chosen, with no category yet. */
  let waiting = $state('');
  const group = $derived(groupOf(value) ?? waiting);
  const choices = $derived(
    group === BILLS
      ? bills.map((b) => ({ value: `b${b.id}`, name: billName(b.id) }))
      : (groups.find(([g]) => g === group)?.[1] ?? []).map((c) => ({ value: `c${c.id}`, name: c.name })),
  );

  function chooseGroup(g: string) {
    waiting = g;
    const only = g === BILLS ? bills.map((b) => `b${b.id}`) : (groups.find(([x]) => x === g)?.[1] ?? []).map((c) => `c${c.id}`);
    const next = only.length === 1 ? only[0] : '';
    if (next !== value) pick(next);
  }
</script>

<span class="pair">
  <select class="cfp-input" aria-label="{t('bank.group')}, {label}" {disabled} value={group} onchange={(e) => chooseGroup(e.currentTarget.value)}>
    <option value="">{t('bank.group')}</option>
    {#if bills.length}<option value={BILLS}>{t('bills.title')}</option>{/if}
    {#each groups as [g] (g)}<option value={g}>{g}</option>{/each}
  </select>
  <select class="cfp-input" aria-label="{t(group === BILLS ? 'bills.bill' : 'expenses.category')}, {label}" disabled={disabled || !group} {value} onchange={(e) => pick(e.currentTarget.value)}>
    <option value="">{t(group === BILLS ? 'bills.bill' : 'expenses.category')}</option>
    {#each choices as c (c.value)}<option value={c.value}>{c.name}</option>{/each}
  </select>
</span>

<style>
  .pair { display: flex; gap: var(--space-1); }
  select { width: 128px; }
</style>
