<script lang="ts">
  import { data, groups } from '../data.svelte';
  import { daysBetween, formatAmount, formatDate, formatDateLong, formatDateShort, formatDayMonth, formatHeadline, formatWhole, t } from '../i18n';
  import Amount from '../lib/Amount.svelte';
  import Swatch from '../lib/Swatch.svelte';
  import MonthlyChange from '../lib/MonthlyChange.svelte';
  import NetWorthHistory from '../lib/NetWorthHistory.svelte';

  const nw = $derived(data.nw!);
  const change = $derived(data.change!);
  const recorded = $derived(nw.accounts.filter((l) => l.counted));
  const hasPeriod = $derived(change.from !== change.to);
  const lineFor = (id: number) => change.accounts.find((c) => c.account_id === id);
  const loanFor = (id: number) => data.loans.find((l) => l.account_id === id);
  const months = $derived(data.history.filter((p) => p.recorded));
  const year = new Date().getFullYear();
  const thisYear = $derived(months.filter((p) => p.to.startsWith(String(year)) && p.from >= months[0]?.to));
  // Shares of the change only mean something when both parts point the same way.
  const sameWay = $derived(change.change !== 0 && !change.unsplit && change.put_in * change.change >= 0 && change.growth * change.change >= 0);
  const pct = (part: number) => Math.round((part / change.change) * 100);
  const asOf = $derived(hasPeriod ? change.to : nw.as_of);
  /** "Mortgage · 4.19% fixed": semi-annual compounding is how fixed-rate mortgages compound. */
  function accountName(id: number, name: string) {
    const loan = loanFor(id);
    if (!loan) return name;
    return `${name} · ${loan.details.rate_pct}%${loan.details.compounding === 'semi_annual' ? ` ${t('loan.fixed')}` : ''}`;
  }
  /** Principal paid on loans over the period: debt paid down counts as savings. */
  const principal = $derived(
    data.loans
      .map((l) => ({ name: nw.accounts.find((x) => x.account.id === l.account_id)?.account.name ?? '', paid: lineFor(l.account_id)?.put_in ?? 0 }))
      .filter((p) => p.paid > 0),
  );
</script>

<header class="cfp-pagehead">
  <div>
    <h1 class="cfp-display">{t('net_worth.title')}</h1>
    <dl class="cfp-meta">
      <div><dt>{t('net_worth.as_of')}</dt><dd>{formatDate(asOf)}</dd></div>
      {#if hasPeriod}<div><dt>{t('net_worth.previous')}</dt><dd>{formatDate(change.from)}</dd></div>{/if}
      <div><dt>{t('net_worth.accounts')}</dt><dd>{recorded.length}</dd></div>
    </dl>
  </div>
</header>

<div class="cfp-strip">
  <div>
    <span class="cfp-label">{t('net_worth.title')}</span>
    <span class="cfp-num-xl" class:is-neg={nw.net_worth.cents < 0}>
      {nw.net_worth.cents < 0 ? `(${formatHeadline(nw.net_worth.cents)})` : formatHeadline(nw.net_worth.cents)}
    </span>
    <span class="cfp-caption nowrap">
      {t('net_worth.assets_liabilities', { assets: formatWhole(nw.assets.cents) })}
      <span class="is-neg">({formatWhole(nw.liabilities.cents)})</span>
    </span>
  </div>
  {#if hasPeriod}
    <div>
      <span class="cfp-label">{t('net_worth.since', { date: formatDayMonth(change.from) })}</span>
      <Amount cents={change.change} change size="lg" />
      <span class="cfp-caption">{t('net_worth.days', { n: daysBetween(change.from, change.to) })}</span>
    </div>
    <div>
      <span class="cfp-label">{t('net_worth.put_in')}</span>
      <Amount cents={change.put_in} size="lg" />
      {#if sameWay}<span class="cfp-caption">{t('net_worth.share_of_change', { pct: pct(change.put_in) })}</span>{/if}
    </div>
    <div>
      <span class="cfp-label">{t('net_worth.growth')}</span>
      <Amount cents={change.growth} size="lg" />
      {#if sameWay}<span class="cfp-caption">{t('net_worth.share_of_change', { pct: pct(change.growth) })}</span>{/if}
    </div>
  {/if}
</div>

{#if thisYear.length}
  <MonthlyChange points={thisYear} {year} />
{/if}

{#if recorded.length}
  <section class="cfp-panel sheet">
    <header>
      <h2 class="cfp-heading">{t('net_worth.accounts')}</h2>
      <span class="cfp-caption">{t('net_worth.accounts_caption')}</span>
    </header>
    <table class="cfp-sheet">
      <thead>
        <tr class="hdr">
          <th>{t('col.account')}</th>
          <th class="r">{t('col.share')}</th>
          <th class="r">{t('col.balance')}</th>
          {#if hasPeriod}
            <th class="r">{t('col.change')}</th>
            <th class="r">{t('col.put_in')}</th>
            <th class="r">{t('col.growth')}</th>
          {/if}
        </tr>
      </thead>
      <tbody>
        {#each groups as g (g.label)}
          {@const lines = recorded.filter((l) => g.kinds.includes(l.account.kind))}
          {#if lines.length}
            <tr class="grp"><td colspan={hasPeriod ? 6 : 3}>{t(g.label)}</td></tr>
            {#each lines as l (l.account.id)}
              {@const c = lineFor(l.account.id)}
              <tr>
                <td><Swatch colour={l.account.colour} />{accountName(l.account.id, l.account.name)}</td>
                <td class="r cfp-num">{l.account.share_pct}%</td>
                <td class="r"><Amount cents={c?.end ?? null} /></td>
                {#if hasPeriod}
                  <td class="r"><Amount cents={c?.start == null ? null : c.change} change /></td>
                  <td class="r"><Amount cents={c?.start == null || !c.put_in ? null : c.put_in} /></td>
                  <td class="r"><Amount cents={c?.start == null || !c.growth ? null : c.growth} /></td>
                {/if}
              </tr>
            {/each}
          {/if}
        {/each}
        <tr class="total">
          <td colspan="2">{t('net_worth.title')}</td>
          <td class="r"><Amount cents={nw.net_worth.cents} /></td>
          {#if hasPeriod}
            <td class="r"><Amount cents={change.change} change /></td>
            <td class="r"><Amount cents={change.put_in} /></td>
            <td class="r"><Amount cents={change.growth} /></td>
          {/if}
        </tr>
      </tbody>
    </table>
  </section>
  <div class="cfp-foot cfp-caption">
    {#if hasPeriod}<span>{t('net_worth.foot')}</span>{/if}
    {#each principal as p (p.name)}<span>{t('net_worth.principal', { name: p.name, amount: formatAmount(p.paid) })}</span>{/each}
    {#if change.unsplit}<span>{t('net_worth.unsplit', { amount: formatAmount(change.unsplit) })}</span>{/if}
    {#if change.added}<span>{t('net_worth.added', { amount: formatAmount(change.added) })}</span>{/if}
  </div>
{:else}
  <div class="cfp-note">{t('net_worth.empty')}</div>
{/if}

{#if months.length > 2}
  <NetWorthHistory points={months} accounts={nw.accounts.map((l) => l.account)} />
{/if}

{#if data.loans.length}
  <section class="cfp-panel sheet">
    <header><h2 class="cfp-heading">{t('loan.payoff')}</h2><span class="cfp-caption">{t('loan.payoff_caption')}</span></header>
    <table class="cfp-sheet">
      <thead>
        <tr class="hdr">
          <th>{t('col.account')}</th><th class="r">{t('col.balance')}</th><th class="r">{t('col.payment')}</th>
          <th class="paid">{t('col.paid')}</th><th class="r">{t('col.interest_left')}</th><th class="r">{t('col.payoff')}</th>
        </tr>
      </thead>
      <tbody>
        {#each data.loans as l (l.account_id)}
          {@const name = nw.accounts.find((x) => x.account.id === l.account_id)?.account.name ?? ''}
          {@const paid = l.first_balance - l.balance}
          <tr>
            <td>{accountName(l.account_id, name)}</td>
            <td class="r"><Amount cents={-l.balance} /></td>
            <td class="r"><span class="cfp-num">{formatAmount(l.details.payment)}</span> <span class="cfp-caption">/ {t(`loan.frequency.${l.details.frequency}`).toLowerCase()}</span></td>
            <td>
              <div class="cfp-meter"><b style:width="{l.first_balance > 0 ? Math.max(0, Math.min(100, (paid / l.first_balance) * 100)) : 0}%"></b></div>
              <span class="cfp-caption">{t('loan.paid_since', { amount: formatAmount(paid), date: formatDate(l.first_as_of) })}</span>
            </td>
            <td class="r">{#if l.interest_left != null}<span class="cfp-num is-pencil">{formatAmount(l.interest_left)}</span>{:else}<span class="cfp-num dash">—</span>{/if}</td>
            <td class="r">{#if l.payoff_date}<span class="cfp-num is-pencil">{formatDate(l.payoff_date)}</span>{:else}<span class="cfp-caption">{t('loan.never')}</span>{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
{/if}

<style>
  .sheet {
    overflow: hidden;
  }
  .nowrap {
    white-space: nowrap;
  }
  .paid {
    width: 24%;
  }
  .dash {
    color: var(--ink-3);
  }
</style>
