<script lang="ts">
  import { putProfile } from '../api';
  import { data, run } from '../data.svelte';
  import { t } from '../i18n';

  const provinces = ['AB', 'BC', 'MB', 'NB', 'NL', 'NS', 'NT', 'NU', 'ON', 'PE', 'QC', 'SK', 'YT'];
  let birthYear = $state(data.profile?.birth_year ? String(data.profile.birth_year) : '');
  let province = $state(data.profile?.province ?? 'QC');
  let saved = $state(false);

  function save(e: SubmitEvent) {
    e.preventDefault();
    saved = false;
    run(() => putProfile({ ...data.profile!, birth_year: birthYear.trim() ? Number(birthYear) : null, province })).then(() => (saved = !data.error));
  }
</script>

<section class="cfp-panel">
  <header><h2 class="cfp-heading">{t('profile.title')}</h2></header>
  <form class="cfp-pad row" onsubmit={save}>
    <label class="cfp-field"><span class="cfp-label">{t('profile.birth_year')}</span>
      <input class="cfp-input num year" inputmode="numeric" bind:value={birthYear} /></label>
    <label class="cfp-field"><span class="cfp-label">{t('profile.province')}</span>
      <select class="cfp-input" bind:value={province}>{#each provinces as p (p)}<option value={p}>{p}</option>{/each}</select></label>
    <button class="cfp-btn" type="submit">{t('profile.save')}</button>
    {#if saved}<span class="cfp-caption">{t('profile.saved')}</span>{/if}
  </form>
</section>

<style>
  .row { display: flex; gap: var(--space-3); align-items: flex-end; }
  .year { width: 96px; }
</style>
