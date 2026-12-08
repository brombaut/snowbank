// Hand-written to match crates/server. ponytail: replace with types
// generated from OpenAPI once utoipa is in.

export const kinds = ['tfsa', 'rrsp', 'fhsa', 'non_registered', 'cash', 'credit_card', 'loan'] as const;
export type AccountKind = (typeof kinds)[number];

export interface Account { id: number; name: string; kind: AccountKind }
export interface Figure { cents: number; provenance: 'recorded'; as_of: string }
export interface NetWorth {
  as_of: string;
  assets: Figure;
  liabilities: Figure;
  net_worth: Figure;
  accounts: { account: Account; balance: Figure | null }[];
}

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
  return JSON.parse(text) as T;
}

export const getNetWorth = () => call<NetWorth>('GET', '/api/net-worth');
export const addAccount = (name: string, kind: AccountKind) =>
  call<Account>('POST', '/api/accounts', { name, kind });
export const addCheckIn = (date: string, balances: { account_id: number; cents: number }[]) =>
  call<{ id: number }>('POST', '/api/check-ins', { date, balances });
