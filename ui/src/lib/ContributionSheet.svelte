<!-- Contributions to each pool: by month for one room year (the RRSP's year
     runs March to February), or by year over all history. -->
<script lang="ts">
  import type { Pool } from '../api';
  import { data } from '../data.svelte';
  import { formatAmount, formatMonthYear, t } from '../i18n';

  const room = $derived(data.room!);
  const thisYear = new Date().getFullYear();
  const titles: Record<Pool, string> = { tfsa: 'TFSA', rrsp: 'RRSP', fhsa: 'FHSA' };
  const pools = $derived((['tfsa', 'rrsp', 'fhsa'] as Pool[]).filter((p) => room[p] || room.contributions.some((c) => c.pool === p)));
  const years = $derived([...new Set([thisYear, ...room.contributions.map((c) => c.year)])].sort((a, b) => b - a));
  /** A year: that year by month. 'all': every year. */
  let view = $state<number | 'all'>(thisYear);

  const sum = (pool: Pool, keep: (c: (typeof room.contributions)[number]) => boolean) =>
    room.contributions.filter((c) => c.pool === pool && keep(c)).reduce((a, c) => a + c.cents, 0);

  /** Rows: months of the year (and January and February after it, for the RRSP), or years. */
  const rows = $derived.by(() => {
    if (view === 'all') return [...years].reverse().map((y) => ({ key: String(y), label: String(y), year: y, month: null as string | null }));
    const y = view;
    const months = Array.from({ length: pools.includes('rrsp') ? 14 : 12 }, (_, i) => {
      const d = new Date(y, i, 1);
      return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`;
    });
    return months.map((m) => ({ key: m, label: formatMonthYear(`${m}-01`), year: y, month: m as string | null }));
  });
  const cell = (pool: Pool, r: { year: number; month: string | null }) =>
    sum(pool, (c) => c.year === r.year && (r.month == null || c.month === r.month));
  /** A month outside the pool's year: January and February for the RRSP, the next year's for the others. */
  const outside = (pool: Pool, r: { year: number; month: string | null }) =>
    r.month != null && (pool === 'rrsp' ? r.month < `${r.year}-03` : !r.month.startsWith(String(r.year)));
  const rowTotal = (r: { year: number; month: string | null }) => pools.reduce((a, p) => a + cell(p, r), 0);
  const total = (pool: Pool) => sum(pool, (c) => view === 'all' || c.year === view);
</script>

<section class="cfp-panel sheet">
  <header>
    <h2 class="cfp-heading">{t('room.contributions_sheet')}</h2>
    <select class="cfp-input view" aria-label={t('room.contributions_view')} value={String(view)}
      onchange={(e) => { const v = e.currentTarget.value; view = v === 'all' ? 'all' : Number(v); }}>
      {#each years as y (y)}<option value={String(y)}>{y}</option>{/each}
      <option value="all">{t('room.all_years')}</option>
    </select>
  </header>
  <table class="cfp-sheet">
    <thead>
      <tr class="hdr">
        <th class="label"></th>
        {#each pools as p (p)}<th class="r">{titles[p]}</th>{/each}
        <th class="r">{t('room.total')}</th>
      </tr>
    </thead>
    <tbody>
      {#each rows as r (r.key)}
        <tr>
          <td>{r.label}</td>
          {#each pools as p (p)}
            {@const c = cell(p, r)}
            <td class="r" class:na={outside(p, r)}>{#if c}<span class="cfp-num">{formatAmount(c)}</span>{/if}</td>
          {/each}
          <td class="r sum">{#if rowTotal(r)}<span class="cfp-num">{formatAmount(rowTotal(r))}</span>{/if}</td>
        </tr>
      {/each}
      <tr class="total">
        <td>{t('room.total')}</td>
        {#each pools as p (p)}<td class="r"><span class="cfp-num">{formatAmount(total(p))}</span></td>{/each}
        <td class="r"><span class="cfp-num">{formatAmount(pools.reduce((a, p) => a + total(p), 0))}</span></td>
      </tr>
    </tbody>
  </table>
</section>

<style>
  .sheet { overflow: hidden; margin-top: var(--space-6); }
  .sheet header { display: flex; justify-content: space-between; align-items: center; }
  .view { width: auto; }
  .label { width: 32%; }
  .sum { font-weight: 600; }
  .na { background: var(--paper); }
</style>
