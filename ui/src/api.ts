// Types come from docs/openapi.json (generated into schema.d.ts by `npm run types`).
import type { components } from './schema';

type S = components['schemas'];
export type AccountKind = S['AccountKind'];
export type Account = S['Account'];
export type NetWorth = S['NetWorth'];
export type Flag = S['Flag'];
export type NewCheckIn = S['NewCheckIn'];

export const kinds: AccountKind[] = ['tfsa', 'rrsp', 'fhsa', 'non_registered', 'cash', 'credit_card', 'loan'];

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

export const getStatus = () => call<S['Status']>('GET', '/api/status');
export const getNetWorth = () => call<NetWorth>('GET', '/api/net-worth');
export const addAccount = (body: S['NewAccount']) => call<Account>('POST', '/api/accounts', body);
export const addCheckIn = (body: NewCheckIn) => call<S['CheckInResult']>('POST', '/api/check-ins', body);
export const previewCheckIn = (body: NewCheckIn) =>
  call<S['CheckInResult']>('POST', '/api/check-ins?preview=true', body);
