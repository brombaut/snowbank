<script lang="ts">
  import type { Snippet } from 'svelte';
  import { data, liability } from '../data.svelte';
  import { formatDate, t } from '../i18n';
  import Amount from '../lib/Amount.svelte';
  import NewAccountRows from '../lib/NewAccountRows.svelte';
  import { setDataFolder } from '../api';
  import { run } from '../data.svelte';
  import Logo from '../lib/Logo.svelte';

  let { notes, done }: { notes: Snippet; done: () => void } = $props();

  const checklist = $derived([
    { label: t('checklist.folder'), caption: '', done: true, href: '' },
    { label: t('checklist.account'), caption: '', done: !!data.nw?.accounts.length, href: '' },
    { label: t('checklist.profile'), caption: t('checklist.profile_caption'), done: !!data.profile?.birth_year, href: '#/accounts' },
    { label: t('checklist.room'), caption: t('checklist.room_caption'), done: !!(data.room?.tfsa || data.room?.rrsp || data.room?.fhsa), href: '#/room' },
    { label: t('checklist.loans'), caption: t('checklist.loans_caption'), done: data.loans.length > 0, href: '#/accounts' },
    { label: t('checklist.import'), caption: t('checklist.import_caption'), done: data.imports.some((i) => i.layout !== 'expenses'), href: '#/import' },
  ]);
  let changing = $state(false);
  let folder = $state('');
  let folderNote = $state('');
  function changeFolder(e: SubmitEvent) {
    e.preventDefault();
    run(async () => {
      const st = await setDataFolder(folder);
      folderNote = st.folder_choice_saved ? '' : t('first_run.folder_env');
      changing = false;
    });
  }

  function go(href: string) {
    done();
    location.hash = href;
  }

  const today = new Date().toLocaleDateString('en-CA');
  const nw = $derived(data.nw);
</script>

<div class="first">
  <main>
    <div class="cfp-mark"><Logo /> Snowbank</div>
    {@render notes()}
    <div>
      <p class="cfp-label">{t('first_run.label')}</p>
      <h1 class="cfp-display">{t('first_run.title')}</h1>
      <p class="intro">{t('first_run.intro')}</p>
    </div>

    {#if data.status}
      <section class="cfp-panel">
        <header>
          <h2 class="cfp-heading"><span class="cfp-num step">1</span>{t('first_run.folder')}</h2>
          <span class="cfp-badge confirmed">
            <svg class="cfp-tick" viewBox="0 0 12 12" aria-hidden="true"><path d="M2 6.5l2.5 2.5L10 3" /></svg>
            {t('first_run.chosen')}
          </span>
        </header>
        {#if changing}
          <form class="cfp-pad folder-row" onsubmit={changeFolder}>
            <input class="cfp-input folder grow" aria-label={t('first_run.folder')} placeholder="~/Documents/Snowbank" required bind:value={folder} />
            <button class="cfp-btn primary" type="submit">{t('first_run.use_folder')}</button>
            <button class="cfp-btn quiet" type="button" onclick={() => (changing = false)}>{t('accounts.cancel')}</button>
          </form>
        {:else}
          <div class="cfp-pad folder-row">
            <div class="cfp-input folder grow">{data.status.data_folder}</div>
            <button class="cfp-btn" type="button" onclick={() => ((folder = data.status!.data_folder), (changing = true))}>{t('first_run.change')}</button>
          </div>
        {/if}
        {#if folderNote}<p class="cfp-caption foldernote">{folderNote}</p>{/if}
        <dl class="cfp-meta foldernote"><div><dt>{t('first_run.backups')}</dt><dd>{data.status.backups_folder}</dd></div></dl>
      </section>
    {/if}

    <section class="cfp-panel sheet">
      <header>
        <h2 class="cfp-heading"><span class="cfp-num step">2</span>{t('first_run.accounts')}</h2>
        <span class="cfp-caption">{t('first_run.accounts_caption', { date: formatDate(today) })}</span>
      </header>
      <table class="cfp-sheet">
        <thead>
          <tr class="hdr">
            <th class="namecol">{t('accounts.name')}</th><th>{t('col.type')}</th><th class="r">{t('col.balance')}</th><th class="r">{t('col.your_share')}</th>
          </tr>
        </thead>
        <tbody>
          {#each nw?.accounts ?? [] as l (l.account.id)}
            <tr>
              <td>{l.account.name}</td>
              <td>{t(`kind.${l.account.kind}`)}</td>
              <td class="r"><Amount cents={l.balance ? (liability(l.account.kind) ? -l.balance.cents : l.balance.cents) : null} /></td>
              <td class="r cfp-num">{l.account.share_pct}%</td>
            </tr>
          {/each}
          <NewAccountRows date={today} />
        </tbody>
      </table>
    </section>

    <div class="finish">
      <p class="cfp-caption">{t('first_run.so_far')} <Amount cents={nw?.net_worth.cents ?? 0} /></p>
      <button class="cfp-btn primary" type="button" disabled={!nw?.accounts.length} onclick={done}>{t('first_run.done')}</button>
    </div>
  </main>
  <aside>
    <div>
      <p class="cfp-label">{t('checklist.label')}</p>
      <h2 class="cfp-title">{t('checklist.title')}</h2>
    </div>
    <ol>
      {#each checklist as item (item.label)}
        <li>
          {#if item.done}
            <svg class="cfp-tick mark" viewBox="0 0 12 12" aria-hidden="true"><path d="M2 6.5l2.5 2.5L10 3" /></svg>
            <p class="doneitem">{item.label}</p>
          {:else}
            <span class="box"></span>
            <div>
              {#if item.href && data.nw?.accounts.length}
                <button class="link cfp-heading" type="button" onclick={() => go(item.href)}>{item.label}</button>
              {:else}
                <p class="cfp-heading">{item.label}</p>
              {/if}
              <p class="cfp-caption">{item.caption}</p>
            </div>
          {/if}
        </li>
      {/each}
    </ol>
    <p class="cfp-caption foot">{t('checklist.foot')}</p>
  </aside>
</div>

<style>
  .first {
    min-height: 100%;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 380px;
  }
  aside {
    background: var(--band);
    border-left: 1px solid var(--rule);
    padding: 48px 32px;
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    border-top: 1px solid var(--rule-strong);
  }
  li {
    display: grid;
    grid-template-columns: 20px 1fr;
    gap: var(--space-3);
    padding: var(--space-3) 0;
    border-bottom: 1px solid var(--rule);
  }
  .mark {
    margin-top: 4px;
  }
  .box {
    width: 12px;
    height: 12px;
    border: 1px solid var(--ink-3);
    margin-top: 4px;
  }
  .doneitem {
    color: var(--ink-3);
  }
  .link {
    background: none;
    border: 0;
    padding: 0;
    color: var(--ice);
    cursor: pointer;
    text-align: left;
  }
  .foot {
    margin-top: auto;
  }
  main {
    padding: 48px 56px;
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    max-width: 880px;
  }
  .cfp-mark {
    padding: 0;
  }
  .intro {
    color: var(--ink-2);
    max-width: 560px;
    margin-top: var(--space-2);
  }
  .step {
    color: var(--ink-3);
    margin-right: var(--space-2);
  }
  .folder-row {
    display: flex;
    gap: var(--space-3);
    align-items: center;
  }
  .grow {
    flex: 1;
  }
  .namecol {
    width: 38%;
  }
  .folder {
    display: flex;
    align-items: center;
    font-family: var(--font-mono);
    background: var(--paper);
  }
  .foldernote {
    padding: 0 var(--space-4) var(--space-4);
  }
  .sheet {
    overflow: hidden;
  }
  .finish {
    display: flex;
    justify-content: space-between;
    align-items: center;
    border-top: 1px solid var(--rule-strong);
    padding-top: var(--space-4);
  }
</style>
