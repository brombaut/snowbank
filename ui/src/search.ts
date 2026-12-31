import type { Category, Expense } from './api';

/** Lower case, without accents: "Café" -> "cafe". */
const plain = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

/** Expenses that match every word typed. A word is part of the note, the bank's
 *  label, category, group or account, or "one-off"; a number is also an amount ("40" finds 40.00 to 40.99,
 *  "40.5" finds 40.50 to 40.59) or a year. */
export function search(expenses: Expense[], typed: string, byId: Map<number, Category>, accountName: (id: number | null | undefined) => string): Expense[] {
  const words = plain(typed).split(/\s+/).filter(Boolean).map((w) => {
    const number = w.replace(/[$,]/g, '');
    return { w, number: /^-?\d+(\.\d{0,2})?$/.test(number) ? number : null };
  });
  return expenses.filter((e) => {
    const c = byId.get(e.category_id);
    const text = plain([c?.group, c?.name, e.note, e.label, accountName(e.account_id), e.one_off && 'one-off'].join('\n'));
    const amount = (Math.abs(e.cents) / 100).toFixed(2);
    return words.every(({ w, number }) => {
      if (text.includes(w)) return true;
      if (number === null) return false;
      const [n, refund] = [number.replace('-', ''), number.startsWith('-')];
      if (refund && e.cents >= 0) return false;
      return (n.includes('.') ? amount.startsWith(n) : amount.split('.')[0] === n) || e.date.slice(0, 4) === n;
    });
  });
}
