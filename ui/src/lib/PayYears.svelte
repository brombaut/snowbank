<!-- Pay totals by calendar year. -->
<script lang="ts">
  import type { YearPay } from '../api';
  import { t } from '../i18n';
  import Amount from './Amount.svelte';

  let { years }: { years: YearPay[] } = $props();
  const cols = ['gross', 'taxable_benefits', 'pre_tax', 'taxes', 'post_tax', 'take_home'] as const;
  const other = $derived(years.some((y) => y.other !== 0));
</script>

<table class="cfp-sheet">
  <thead>
    <tr class="hdr">
      <th>{t('pay.year')}</th><th class="r">{t('pay.count')}</th>
      {#each cols as c (c)}<th class="r">{t(`pay.${c}`)}</th>{/each}
      {#if other}<th class="r">{t('pay.type.other')}</th>{/if}
    </tr>
  </thead>
  <tbody>
    {#each years as y (y.year)}
      <tr>
        <td>{y.year}</td>
        <td class="r cfp-num">{y.count}</td>
        {#each cols as c (c)}<td class="r"><Amount cents={y[c]} /></td>{/each}
        {#if other}<td class="r"><Amount cents={y.other} /></td>{/if}
      </tr>
    {/each}
  </tbody>
</table>
