/** "1,234.5", "$1,234.50", "-12", "(12.00)" -> cents. Integer maths only; null if not an amount. */
export function parseCents(input: string): number | null {
  let s = input.replace(/[\s,$]/g, '');
  let neg = false;
  const paren = /^\((.*)\)$/.exec(s);
  if (paren) [s, neg] = [paren[1], true];
  if (s.startsWith('-')) [s, neg] = [s.slice(1), true];
  const m = /^(\d+)(?:\.(\d{1,2}))?$/.exec(s);
  if (!m) return null;
  const cents = Number(m[1]) * 100 + Number((m[2] ?? '').padEnd(2, '0'));
  return neg ? -cents : cents;
}

/** 123450 -> "1234.50", for editing. */
export function centsToInput(cents: number): string {
  const abs = Math.abs(cents);
  return `${cents < 0 ? '-' : ''}${Math.trunc(abs / 100)}.${String(abs % 100).padStart(2, '0')}`;
}
