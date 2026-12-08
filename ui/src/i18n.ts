// All visible text goes through t(). fr-CA arrives in 1.0.
export const locale = 'en-CA';

const en = {
  'nav.net_worth': 'Net worth',
  'net_worth.title': 'Net worth',
  'net_worth.as_of': 'As of {date}',
  'net_worth.assets': 'Assets',
  'net_worth.liabilities': 'Liabilities',
  'net_worth.total': 'Net worth',
    'accounts.col.account': 'Account',
  'accounts.col.type': 'Type',
  'accounts.col.balance': 'Balance',
  'accounts.col.as_of': 'As of',
  'accounts.none': 'No balance yet',
  'accounts.share': '{pct}% yours',
  'accounts.empty': 'Add your first account to start.',
  'add_account.title': 'Add an account',
  'add_account.name': 'Name',
  'add_account.kind': 'Type',
  'add_account.balance': 'Current balance',
  'add_account.share': 'Your share %',
  'add_account.submit': 'Add account',
  'check_in.title': 'Check-in',
  'check_in.date': 'Date',
  'check_in.help': 'Change the balances that changed. For investment and registered accounts, enter money put in or taken out since the last check-in.',
  'check_in.money_in': 'Money in',
  'check_in.money_out': 'Money out',
  'check_in.transfer': 'Direct transfer',
  'check_in.save_anyway': 'Save anyway',
  'check_in.keep_editing': 'Keep editing',
  'check_in.submit': 'Save check-in',
  'check_in.nothing': 'Enter at least one balance.',
  'check_in.bad_amount': '"{value}" is not an amount.',
  'kind.tfsa': 'TFSA',
  'kind.rrsp': 'RRSP',
  'kind.fhsa': 'FHSA',
  'kind.non_registered': 'Non-registered',
  'kind.cash': 'Cash',
  'kind.credit_card': 'Credit card',
  'kind.loan': 'Loan',
} as const;

export type Key = keyof typeof en;

export function t(key: Key, vars: Record<string, string> = {}): string {
  return en[key].replace(/\{(\w+)\}/g, (_, k: string) => vars[k] ?? `{${k}}`);
}

const money = new Intl.NumberFormat(locale, { style: 'currency', currency: 'CAD' });
export const formatCents = (cents: number) => money.format(cents / 100);

const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeZone: 'UTC' });
export const formatDate = (iso: string) => dates.format(new Date(`${iso}T00:00:00Z`));
