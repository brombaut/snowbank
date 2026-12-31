<!-- A view of Cash flow: a year's pay and where it went. -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import { getPayReport, getPayYears, type PayReport, type YearPay } from '../api';
  import { data, run } from '../data.svelte';
  import { t } from '../i18n';
  import PaySummary from '../lib/PaySummary.svelte';
  import YearSelect from '../lib/YearSelect.svelte';

  let { tabs }: { tabs: Snippet } = $props();

  let years = $state.raw<YearPay[]>([]);
  let loaded = $state(false);
  /** '' for all, or '2026'. */
  let year = $state('');
  let report = $state.raw<PayReport | null>(null);

  // Opens on the latest year with pay.
  run(async () => {
    years = await getPayYears();
    year = String(years[0]?.year ?? '');
    loaded = true;
    return false;
  });

  $effect(() => {
    if (!loaded || !years.length) return;
    let current = true;
    getPayReport(year).then(
      (r) => current && (report = r),
      (e) => current && (data.error = String(e.message ?? e)),
    );
    return () => (current = false);
  });
</script>

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('flow.title')}</h1>
  </div>
  <YearSelect {years} bind:year />
</header>
{@render tabs()}

{#if report}
  <PaySummary {report} years={!year} />
{:else if loaded && !years.length}
  <p class="cfp-caption">{t('pay.empty')}</p>
{/if}
