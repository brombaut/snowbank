// Server data shared by all pages. Pages call run() for every API action.
import {
  getChange, getCheckIns, getHistory, getImports, getLoans, getNetWorth, getProfile, getRoom, getStatus,
  type AccountKind, type ChangeReport, type CheckIn, type HistoryPoint, type ImportBatch, type NetWorth, type Payoff, type Profile, type RoomReport, type Status,
} from './api';
import type { Key } from './i18n';

export const data = $state({
  nw: null as NetWorth | null,
  change: null as ChangeReport | null,
  checkIns: [] as CheckIn[],
  status: null as Status | null,
  imports: [] as ImportBatch[],
  history: [] as HistoryPoint[],
  room: null as RoomReport | null,
  profile: null as Profile | null,
  loans: [] as Payoff[],
  error: '',
});

export async function reload() {
  [data.nw, data.change, data.checkIns, data.status, data.imports, data.history, data.room, data.profile, data.loans] = await Promise.all([
    getNetWorth(), getChange(), getCheckIns(), getStatus(), getImports(), getHistory(120), getRoom(), getProfile(), getLoans(),
  ]);
}

/** Runs an API action, then reloads unless the action returns false. */
export async function run(action: () => Promise<unknown>) {
  data.error = '';
  try {
    if ((await action()) !== false) await reload();
  } catch (e) {
    data.error = e instanceof Error ? e.message : String(e);
  }
}

/** Every account, as choices for AccountSelect. */
export const accountOptions = () => (data.nw?.accounts ?? []).map(({ account: a }) => ({ value: a.id as number | null, label: a.name, colour: a.colour }));

export const liability = (k: AccountKind) => k === 'credit_card' || k === 'loan';
// Matches AccountKind::tracks_movements in crates/engine.
export const tracksMovements = (k: AccountKind) => ['tfsa', 'rrsp', 'fhsa', 'non_registered', 'property'].includes(k);

/** Saved over a history point in accounts of the kinds `pick` accepts. */
export const savedIn = (pick: (k: AccountKind) => boolean) => (p: HistoryPoint) =>
  p.accounts.reduce((a, v) => {
    const k = data.nw?.accounts.find((l) => l.account.id === v.account_id)?.account.kind;
    return k && pick(k) ? a + (v.put_in ?? 0) : a;
  }, 0);
/** Investment contributions: contributions minus withdrawals in accounts that track movements. */
export const invested = savedIn(tracksMovements);

/** Sheet groups, in display order (docs/design/screens/NetWorth). */
export const groups: { label: Key; kinds: AccountKind[] }[] = [
  { label: 'group.cash', kinds: ['cash'] },
  { label: 'group.registered', kinds: ['tfsa', 'rrsp', 'fhsa'] },
  { label: 'group.non_registered', kinds: ['non_registered'] },
  { label: 'group.property', kinds: ['property'] },
  { label: 'group.liabilities', kinds: ['credit_card', 'loan'] },
];
