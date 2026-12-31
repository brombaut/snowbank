// Types come from docs/openapi.json (generated into schema.d.ts by `npm run types`).
import type { components } from './schema';

type S = components['schemas'];
export type AccountKind = S['AccountKind'];
export type Account = S['Account'];
export type AccountColour = S['AccountColour'];
export type NetWorth = S['NetWorth'];
export type Flag = S['Flag'];
export type NewCheckIn = S['NewCheckIn'];
export type CheckIn = S['CheckIn'];
export type ChangeReport = S['ChangeReport'];
export type Status = S['Status'];
export type CheckInResult = S['CheckInResult'];
export type ImportResult = S['ImportResult'];
export type ImportBatch = S['ImportBatch'];
export type HistoryPoint = S['HistoryPoint'];
export type Pace = S['Pace'];
export type RoomReport = S['RoomReport'];
export type Statement = S['Statement'];
export type RoomStart = S['RoomStart'];
export type Pool = S['Pool'];
export type Profile = S['Profile'];
export type Payoff = S['Payoff'];
export type LoanDetails = S['LoanDetails'];
export type AssetMix = S['AssetMix'];

// A record, so the compiler flags any account kind missing here. Order is display order.
const kindOrder: Record<AccountKind, true> = {
  cash: true, tfsa: true, rrsp: true, fhsa: true, non_registered: true, property: true, credit_card: true, loan: true,
};
export const kinds = Object.keys(kindOrder) as AccountKind[];

/** Account colour families, one picker row each, shaded 1 (light) to 4 (dark). */
export const colourFamilies = ['red', 'orange', 'yellow', 'green', 'teal', 'blue', 'indigo', 'purple', 'pink', 'brown'] as const;
export const colourRows = colourFamilies.map((f) => [1, 2, 3, 4].map((n) => `${f}-${n}` as AccountColour));
// Same order as the server's: the third shade of each family, then the second, fourth and first.
const nextFamilies = ['blue', 'green', 'orange', 'purple', 'teal', 'red', 'yellow', 'pink', 'indigo', 'brown'];
const nextOrder = [3, 2, 4, 1].flatMap((n) => nextFamilies.map((f) => `${f}-${n}` as AccountColour));
export const nextColour = (used: AccountColour[]) => nextOrder.find((c) => !used.includes(c)) ?? nextOrder[used.length % nextOrder.length];

async function call<T>(method: string, path: string, body?: unknown): Promise<T> {
  const res = await fetch(path, {
    method,
    headers: body ? { 'content-type': 'application/json' } : {},
    body: body ? JSON.stringify(body) : undefined,
  });
  const text = await res.text();
  if (!res.ok) {
    let msg = text;
    try { msg = JSON.parse(text).error ?? text; } catch { /* plain-text error */ }
    throw new Error(msg);
  }
  return (text ? JSON.parse(text) : undefined) as T;
}

export const getStatus = () => call<S['Status']>('GET', '/api/status');
export const getNetWorth = () => call<NetWorth>('GET', '/api/net-worth');
export const getChange = () => call<ChangeReport>('GET', '/api/change');
export const getCheckIns = () => call<CheckIn[]>('GET', '/api/check-ins');
export const addAccount = (body: S['NewAccount']) => call<Account>('POST', '/api/accounts', body);
export const updateAccount = (id: number, body: S['AccountChanges']) =>
  call<Account>('PATCH', `/api/accounts/${id}`, body);
export const addCheckIn = (body: NewCheckIn) => call<S['CheckInResult']>('POST', '/api/check-ins', body);
export const previewCheckIn = (body: NewCheckIn) =>
  call<S['CheckInResult']>('POST', '/api/check-ins?preview=true', body);
export const getHistory = (months = 24) => call<HistoryPoint[]>('GET', `/api/history?months=${months}`);
export function getPace(o: Record<string, string | number | undefined> = {}) {
  const q = new URLSearchParams(Object.entries(o).filter(([, v]) => v !== undefined && v !== '').map(([k, v]) => [k, String(v)]));
  return call<Pace>('GET', `/api/pace?${q}`);
}
export const getRoom = () => call<RoomReport>('GET', '/api/room');
export const addRoomStart = (body: Omit<RoomStart, 'id'>) =>
  call<S['RoomStartResult']>('POST', '/api/room-starts', body);
export type SavedAssumptions = S['SavedAssumptions'];
export const getPaceAssumptions = () => call<SavedAssumptions>('GET', '/api/pace/assumptions');
export const putPaceAssumptions = (body: SavedAssumptions) => call<SavedAssumptions>('PUT', '/api/pace/assumptions', body);
export const getProfile = () => call<Profile>('GET', '/api/profile');
export const putProfile = (body: Profile) => call<Profile>('PUT', '/api/profile', body);
export const getLoans = () => call<Payoff[]>('GET', '/api/loans');
export const setLoan = (id: number, body: LoanDetails) => call<LoanDetails>('PUT', `/api/accounts/${id}/loan`, body);
export const setDataFolder = (path: string) => call<Status>('PUT', '/api/data-folder', { path });
export const getImports = () => call<ImportBatch[]>('GET', '/api/imports');
export type Layout = 'wide' | 'long' | 'expenses' | 'pay' | 'room';
export async function importHistory(layout: Layout, name: string, csv: string, preview: boolean): Promise<ImportResult> {
  const q = new URLSearchParams({ layout, name, preview: String(preview) });
  const res = await fetch(`/api/imports?${q}`, { method: 'POST', headers: { 'content-type': 'text/csv' }, body: csv });
  const body = await res.json();
  if (!res.ok) throw new Error(body.error);
  return body;
}
export const deleteImport = (id: number) => call<void>('DELETE', `/api/imports/${id}`);
export const deleteCheckIn = (id: number) => call<void>('DELETE', `/api/check-ins/${id}`);
export type Draft = S['Draft'];
export type DraftMove = S['DraftMove'];
export const getDraft = () => call<Draft | null>('GET', '/api/check-ins/draft');
export const putDraft = (body: Draft) => call<Draft>('PUT', '/api/check-ins/draft', body);
export const deleteDraft = () => call<void>('DELETE', '/api/check-ins/draft');
export const finishDraft = (preview: boolean) =>
  call<CheckInResult>('POST', `/api/check-ins/draft/finish${preview ? '?preview=true' : ''}`);

export type Category = S['Category'];
export type Expense = S['Expense'];
export type ExpenseEntry = S['ExpenseEntry'];
export const getCategories = () => call<Category[]>('GET', '/api/categories');
export const addCategory = (body: S['NewCategory']) => call<Category>('POST', '/api/categories', body);
export const updateCategory = (id: number, body: S['CategoryChanges']) => call<Category>('PATCH', `/api/categories/${id}`, body);
export const renameGroup = (from: string, to: string) => call<Category[]>('POST', '/api/categories/rename-group', { from, to });
export const deleteCategory = (id: number, moveTo: number | null) =>
  call<void>('DELETE', `/api/categories/${id}${moveTo === null ? '' : `?move_to=${moveTo}`}`);
export const getExpenses = () => call<Expense[]>('GET', '/api/expenses');
export const addExpense = (body: ExpenseEntry) => call<Expense>('POST', '/api/expenses', body);
export const updateExpense = (id: number, body: ExpenseEntry) => call<Expense>('PUT', `/api/expenses/${id}`, body);
export const deleteExpense = (id: number) => call<void>('DELETE', `/api/expenses/${id}`);
export const markOneOff = (ids: number[], one_off: boolean) => call<void>('POST', '/api/expenses/one-off', { ids, one_off });
export type Spending = S['Spending'];
export type Figures = S['Figures'];
/** `period`: '' for all dates, '2026' or '2026-11'. `filter`: 'all', 'g:Food' or a category id.
 *  `months`: how many months a month is shown among. */
export function getSpending(period: string, filter: string, months: number) {
  const q = new URLSearchParams({ period: period || 'all', months: String(months) });
  if (filter.startsWith('g:')) q.set('group', filter.slice(2));
  else if (filter !== 'all') q.set('category_id', filter);
  return call<Spending | null>('GET', `/api/spending?${q}`);
}

export type Pay = S['Pay'];
export type PayEntry = S['PayEntry'];
export type YearPay = S['YearPay'];
export const getPay = () => call<Pay[]>('GET', '/api/pay');
export const getPayYears = () => call<YearPay[]>('GET', '/api/pay/years');
export type PayReport = S['PayReport'];
/** `year`: '' for all years, or '2026'. */
export const getPayReport = (year: string) => call<PayReport | null>('GET', `/api/pay/report${year && `?year=${year}`}`);
export const addPay = (body: PayEntry) => call<Pay>('POST', '/api/pay', body);
export const updatePay = (id: number, body: PayEntry) => call<Pay>('PUT', `/api/pay/${id}`, body);
export const deletePay = (id: number) => call<void>('DELETE', `/api/pay/${id}`);

export type Milestones = S['Milestones'];
export type Stretch = S['Stretch'];
export const getMilestones = () => call<Milestones | null>('GET', '/api/milestones');

export type CashFlow = S['CashFlow'];
export type Flow = S['Flow'];
export type FlowMonth = S['FlowMonth'];
/** `period`: '2026-11', '2026' or 'all'; '' for the last month that is over. */
export const getCashFlow = (period: string, months: number) =>
  call<CashFlow | null>('GET', `/api/cash-flow?${new URLSearchParams({ ...(period && { period }), months: String(months) })}`);

export type Bills = S['Bills'];
export type BillEntry = S['BillEntry'];
export const getBills = () => call<Bills>('GET', '/api/bills');
export const addBill = (body: BillEntry) => call<S['Bill']>('POST', '/api/bills', body);
export const updateBill = (id: number, body: BillEntry) => call<S['Bill']>('PUT', `/api/bills/${id}`, body);
export const deleteBill = (id: number) => call<void>('DELETE', `/api/bills/${id}`);
/** Records the bills that have come due, for the pages that show expenses. */
export const fillBills = () => call<S['Filled']>('POST', '/api/bills/fill');
export const confirmExpense = (id: number, cents: number) => call<Expense>('POST', `/api/expenses/${id}/confirm`, { cents });

export type BankColumns = S['BankColumns'];
export type BankFileResult = S['BankFileResult'];
export type BankFile = S['OpenBankFile'];
export type BankRow = S['RowToSort'];
/** Reads a bank's file, and unless previewing keeps its rows to sort. */
export const addBankFile = (body: S['NewBankFile'], preview: boolean) => call<BankFileResult>('POST', `/api/bank-files${preview ? '?preview=true' : ''}`, body);
export const getBankFiles = () => call<BankFile[]>('GET', '/api/bank-files');
export const sortBankRows = (body: S['RowChoice'][]) => call<void>('PUT', '/api/bank-files/rows', body);
export const saveBankFile = (id: number) => call<S['SavedRows']>('POST', `/api/bank-files/${id}/save`);
