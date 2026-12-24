<!-- The expense categories by group: add, rename, move, change type, delete.
     Deleting one that has expenses asks where they go. -->
<script lang="ts">
  import { addCategory, deleteCategory, renameGroup, updateCategory, type Category } from '../api';
  import { byGroup } from '../categories';
  import { t } from '../i18n';
  import CategoryOptions from './CategoryOptions.svelte';

  let { categories, counts, act }: {
    categories: Category[];
    /** Number of expenses by category id. */
    counts: Map<number, number>;
    /** Runs an API action and reloads; resolves to whether it worked. */
    act: (action: () => Promise<unknown>) => Promise<boolean>;
  } = $props();

  type Fields = { id: number | null; group: string; name: string; fixed: boolean };
  let editing = $state<Fields | null>(null);
  let group = $state<{ from: string; to: string } | null>(null);
  let deleting = $state<{ id: number; to: number | '' } | null>(null);
  const focus = (el: HTMLInputElement) => el.focus();

  function open(what: { editing?: Fields; group?: typeof group; deleting?: typeof deleting }) {
    editing = what.editing ?? null;
    group = what.group ?? null;
    deleting = what.deleting ?? null;
  }

  async function save(e: SubmitEvent) {
    e.preventDefault();
    const { id, ...body } = editing!;
    if (await act(() => (id === null ? addCategory(body) : updateCategory(id, body)))) editing = null;
  }

  async function saveGroup(e: SubmitEvent) {
    e.preventDefault();
    if (await act(() => renameGroup(group!.from, group!.to))) group = null;
  }

  async function remove(e: SubmitEvent) {
    e.preventDefault();
    const { id, to } = deleting!;
    if (await act(() => deleteCategory(id, to === '' ? null : to))) deleting = null;
  }
</script>

{#snippet fields(f: Fields)}
  <form onsubmit={save}>
    <input class="cfp-input" list="groups" use:focus placeholder={t('category.group')} aria-label={t('category.group')} required bind:value={f.group} />
    <input class="cfp-input grow" placeholder={t('category.name')} aria-label={t('category.name')} required bind:value={f.name} />
    <select class="cfp-input" aria-label={t('col.type')} bind:value={f.fixed}>
      <option value={false}>{t('import.variable')}</option>
      <option value={true}>{t('import.fixed')}</option>
    </select>
    <button class="cfp-btn primary" type="submit">{t(f.id === null ? 'category.add' : 'accounts.save')}</button>
    {#if f.id !== null}
      <button class="cfp-btn quiet" type="button" onclick={() => open({ deleting: { id: f.id!, to: '' } })}>{t('check_in.delete')}</button>
    {/if}
    <button class="cfp-btn quiet" type="button" onclick={() => open({})}>{t('accounts.cancel')}</button>
  </form>
{/snippet}

<datalist id="groups">
  {#each byGroup(categories) as [g] (g)}<option value={g}></option>{/each}
</datalist>

<section class="cfp-panel sheet">
  <table class="cfp-sheet">
    <thead>
      <tr class="hdr"><th>{t('expenses.category')}</th><th>{t('col.type')}</th><th class="r">{t('expenses.title')}</th></tr>
    </thead>
    <tbody>
      <tr class="add" class:open={editing?.id === null}>
        <td colspan="3">
          {#if editing?.id === null}
            {@render fields(editing)}
          {:else}
            <button class="cfp-btn quiet" type="button" onclick={() => open({ editing: { id: null, group: '', name: '', fixed: false } })}>+ {t('category.add')}</button>
          {/if}
        </td>
      </tr>
      {#each byGroup(categories) as [g, list] (g)}
        {#if group?.from === g}
          <tr class="sel">
            <td colspan="3">
              <form onsubmit={saveGroup}>
                <input class="cfp-input grow" use:focus aria-label={t('category.group')} required bind:value={group.to} />
                <button class="cfp-btn primary" type="submit">{t('accounts.save')}</button>
                <button class="cfp-btn quiet" type="button" onclick={() => open({})}>{t('accounts.cancel')}</button>
              </form>
            </td>
          </tr>
        {:else}
          <tr class="grp">
            <td colspan="3">
              {g}
              <button class="cfp-btn quiet small" type="button" aria-label="{t('accounts.edit')} {g}" onclick={() => open({ group: { from: g, to: g } })}>{t('accounts.edit')}</button>
            </td>
          </tr>
        {/if}
        {#each list as c (c.id)}
          {@const n = counts.get(c.id) ?? 0}
          {#if editing?.id === c.id}
            <tr class="sel"><td colspan="3">{@render fields(editing)}</td></tr>
          {:else if deleting?.id === c.id}
            <tr class="err">
              <td colspan="3">
                <form onsubmit={remove}>
                  <span class="grow">{t(n ? 'category.delete_move' : 'category.delete_confirm', { name: c.name })}</span>
                  {#if n}
                    <select class="cfp-input" aria-label={t('expenses.category')} required bind:value={deleting.to}>
                      <option value="" disabled>{t('expenses.category')}</option>
                      <CategoryOptions categories={categories.filter((o) => o.id !== c.id)} />
                    </select>
                  {/if}
                  <button class="cfp-btn" type="submit">{t(n ? 'category.move_yes' : 'category.delete_yes')}</button>
                  <button class="cfp-btn quiet" type="button" onclick={() => open({})}>{t('accounts.cancel')}</button>
                </form>
              </td>
            </tr>
          {:else}
            <tr>
              <td>
                {c.name}
                <button class="cfp-btn quiet small" type="button" aria-label="{t('accounts.edit')} {c.name}" onclick={() => open({ editing: { ...c } })}>{t('accounts.edit')}</button>
              </td>
              <td class="cfp-caption">{t(c.fixed ? 'import.fixed' : 'import.variable')}</td>
              <td class="r cfp-num">{n || '—'}</td>
            </tr>
          {/if}
        {/each}
      {/each}
    </tbody>
  </table>
</section>

<style>
  .sheet {
    overflow: hidden;
  }
  form {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
  }
  .grow {
    flex: 1;
    max-width: 480px;
  }
  .add.open td {
    background: var(--paper);
  }
  .small {
    height: 22px;
    font-size: 12px;
    margin-left: var(--space-2);
    visibility: hidden;
  }
  tr:hover .small,
  .small:focus-visible {
    visibility: visible;
  }
</style>
