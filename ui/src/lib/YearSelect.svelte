<!-- Chooses a year with pay, or all of them. -->
<script lang="ts">
  import type { YearPay } from '../api';
  import { t } from '../i18n';

  let { years, year = $bindable() }: {
    years: YearPay[];
    /** '' for all, or '2026'. */
    year: string;
  } = $props();
</script>

{#if years.length}
  <select class="cfp-input" aria-label={t('pay.year')} bind:value={year}>
    <option value="">{t('pay.all_years')}</option>
    {#each years as y (y.year)}<option value={String(y.year)}>{y.year}</option>{/each}
  </select>
{/if}
