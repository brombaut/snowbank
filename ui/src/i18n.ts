// All visible text goes through t(). fr-CA arrives in 1.0.
export const locale = 'en-CA';

const en = {
  'nav.net_worth': 'Net worth',
  'nav.check_in': 'Check-in',
  'nav.accounts': 'Accounts',
  'nav.room': 'Contribution room',
  'nav.pace': 'Savings pace',
  'nav.import': 'Import & export',
  'side.data_folder': 'Data folder',
  'side.backed_up': 'Backed up {when}',
  'side.not_backed_up': 'No backup yet',

  'net_worth.title': 'Net worth',
  'net_worth.as_of': 'As of',
  'net_worth.previous': 'Previous check-in',
  'net_worth.assets_liabilities': 'Assets {assets} · Liabilities',
  'net_worth.since': 'Since {date}',
  'net_worth.days': '{n} days',
  'net_worth.put_in': 'Saved',
  'net_worth.growth': 'Market growth',
  'net_worth.share_of_change': '{pct}% of the change',
  'net_worth.unsplit': '{amount} of the change isn’t split into saved and growth: imported history without money in/out.',
  'net_worth.principal': '{name} principal paid: {amount} · counted as savings',
  'net_worth.added': 'Plus {amount} from accounts first recorded in this period.',
  'net_worth.accounts': 'Accounts',
  'net_worth.accounts_caption': 'Amounts in CAD at your ownership share',
  'net_worth.foot': 'Change = saved + growth. For cash and debt accounts, the whole change counts as saved.',
  'net_worth.empty': 'No balances recorded yet.',

  'col.account': 'Account',
  'col.type': 'Type',
  'col.share': 'Share',
  'col.your_share': 'Your share',
  'col.balance': 'Balance',
  'col.change': 'Change',
  'col.put_in': 'Saved',
  'col.growth': 'Growth',
  'col.as_of': 'As of',
  'col.money_in': 'Money in',
  'col.money_out': 'Money out',
  'col.kind': 'Kind',
  'col.date': 'Date',
  'col.accounts_updated': 'Accounts updated',

  'group.cash': 'Cash & chequing',
  'group.registered': 'Registered',
  'group.non_registered': 'Non-registered',
  'group.property': 'Property',
  'group.liabilities': 'Liabilities',

  'check_in.label': 'Check-in',
  'check_in.filled_from': 'Filled from',
  'check_in.title': 'Balances on {date}',
  'check_in.step': 'step {n} of 2',
  'check_in.review_title': 'Review balances on {date}',
  'check_in.date': 'Check-in date',
  'check_in.transfer': 'Direct transfer',
  'check_in.transfer_amount': '{amount} direct transfer',
  'check_in.transfer_other': 'Direct transfer · other institution',
  'check_in.undo_other': 'Not a direct transfer',
  'check_in.mark_transfer': 'Direct transfer?',
  'check_in.incl_employer': 'incl. employer',
  'check_in.pair_note': '{from} went from {before} to {after}. It is marked as a direct transfer to {to}, so no room is used',
  'check_in.pair_note_tfsa': ' and nothing is restored on 1 January',
  'check_in.pair_note_end': '. If you withdrew the money and deposited it yourself, change it to a withdrawal.',
  'check_in.keep_transfer': 'Keep as direct transfer',
  'check_in.was_withdrawal': 'It was a withdrawal',
  'check_in.mark_both': 'Mark both as a direct transfer',
  'check_in.room_intro': 'Money in on registered accounts is checked against your room as you type.',
  'check_in.room_line': '{pool}: {amount} of {available} available for {year}.',
  'check_in.room_over': '{pool}: {amount} against {available} available for {year}, {over} over.',
  'check_in.back': 'Back',
  'check_in.review': 'Review & save',
  'check_in.show_all': 'Show all {n}',
  'check_in.show_fewer': 'Show fewer',
  'check_in.flag_heading': 'Check {account} before saving',
  'check_in.flag_heading_general': 'Check before saving',
  'check_in.summary': 'This check-in',
  'check_in.nw_change': 'Net worth change',
  'check_in.added': 'Accounts first recorded',
  'check_in.new_nw': 'New net worth',
  'check_in.save': 'Save check-in',
  'check_in.nothing': 'Nothing has changed yet. Type over a balance to record it.',
  'check_in.bad_amount': '“{value}” is not an amount.',
  'check_in.past': 'Past check-ins',
  'check_in.delete': 'Delete',
  'check_in.delete_confirm': 'Delete the check-in of {date}? Its balances and money moved are removed.',
  'check_in.delete_yes': 'Delete check-in',
  'check_in.cancel': 'Cancel',

  'accounts.title': 'Accounts',
  'accounts.edit': 'Edit',
  'accounts.colour': 'Colour',
  'accounts.colour_tip': 'Change colour',
  'colour.teal': 'Teal',
  'colour.amber': 'Amber',
  'colour.violet': 'Violet',
  'colour.green': 'Green',
  'colour.rose': 'Rose',
  'colour.blue': 'Blue',
  'colour.ochre': 'Ochre',
  'colour.jade': 'Jade',
  'colour.rust': 'Rust',
  'colour.plum': 'Plum',
  'accounts.save': 'Save',
  'accounts.cancel': 'Cancel',
  'accounts.add': 'Add account',
  'accounts.name': 'Name',
  'accounts.balance_today': 'Balance today',

  'first_run.label': 'Setup · required',
  'first_run.title': 'Start with one balance.',
  'first_run.intro': 'You’ll see your net worth as soon as one account is in. Everything else is optional and can wait. There is no sign-up: your records stay in a folder on this computer.',
  'first_run.folder': 'Data folder',
  'first_run.chosen': 'Chosen',
  'first_run.change': 'Change…',
  'first_run.use_folder': 'Use this folder',
  'first_run.folder_env': 'SNOWBANK_DATA is set, so the next start opens that folder again.',
  'first_run.accounts': 'Your accounts',
  'first_run.backups': 'Backups',
  'first_run.accounts_caption': 'Balances as of today · {date}',
  'first_run.so_far': 'Net worth so far, your share:',
  'first_run.done': 'See my net worth',

  'import.title': 'Import & export',
  'import.file': 'File',
  'import.layout': 'Layout',
  'import.wide': 'Wide: one row per date, one column per account',
  'import.long': 'Long: one record per row (the app’s own format)',
  'import.example': 'Header, for example',
  'import.preview': 'Check the file',
  'import.result': '{check_ins} check-ins from {from} to {to}: {balances} balances, {movements} amounts of money moved.',
  'import.save': 'Import',
  'import.done': 'Imported {name}: {check_ins} check-ins.',
  'import.past': 'Past imports',
  'import.col.name': 'File',
  'import.col.when': 'Imported',
  'import.col.check_ins': 'Check-ins',
  'import.undo': 'Undo',
  'import.undo_confirm': 'Undo {name}? Its {check_ins} check-ins are deleted.',
  'import.undo_yes': 'Undo import',
  'import.docs': 'The layouts are described in docs/IMPORT.md.',
  'chart.monthly': 'Where each month’s change came from',
  'chart.put_in': 'Saved',
  'chart.growth': 'Market growth',
  'chart.loss': 'Market loss',
  'chart.unsplit': 'Not split',
  'chart.over_time': 'Net worth over time',
  'chart.over_time_caption': 'At each month end, your share',
  'chart.net_worth': 'Net worth',
  'chart.months': 'Months',
  'col.month': 'Month',
  'col.net_worth': 'Net worth',
  'col.unsplit': 'Not split',
  'col.added': 'Accounts added',
  'pace.title': 'Savings pace',
  'pace.average': 'Saved per month · 12-mo average',
  'pace.average_over': 'Over {n} months with savings data',
  'pace.no_average': 'Needs two check-ins a month or more apart.',
  'pace.this_year': 'Saved in {year}',
  'pace.at_pace': 'At this pace, in {years} years',
  'pace.at_pace_age': 'At this pace, age {age}',
  'pace.at_pace_caption': '{year} · in today’s dollars · pre-tax',
  'pace.months': 'Saved each month',
  'pace.months_caption': 'CAD, your share',
  'pace.saved': 'Saved',
  'pace.projection': 'At your current pace',
  'pace.projection_caption': 'Net worth, today’s dollars',
  'pace.recorded': 'Recorded',
  'pace.projected': 'Projected',
  'pace.end': 'In {year} · {amount}',
  'pace.end_age': 'Age {age} · {amount}',
  'pace.incl_employer': 'incl. employer contributions {amount} / mo',
  'pace.this_year_range': 'Jan – {to}',
  'pace.of_which_employer': 'Of which employer',
  'pace.ours_short': 'Asset mixes and the fee default are Snowbank’s.',
  'pace.pretax': 'Pre-tax: tax, benefits and withdrawals arrive in 1.0.',
  'pace.assumptions': 'Assumptions',
  'pace.reset': 'Reset',
  'pace.mix': 'Asset mix',
  'pace.mix.conservative': 'Conservative · 30 / 70',
  'pace.mix.balanced': 'Balanced · 60 / 40',
  'pace.mix.growth': 'Growth · 80 / 20',
  'pace.mix.all_equity': 'All equities',
  'pace.return': 'Return, before fees',
  'pace.fees': 'Fees',
  'pace.inflation': 'Inflation',
  'pace.monthly': 'Monthly savings',
  'pace.monthly_default': 'From your last {n} months',
  'pace.years': 'Years ahead',
  'pace.source': 'Default from the {source}.',
  'pace.ours': 'Asset mixes (equities split evenly between Canadian, U.S. and international markets) and the 0.50% fee are Snowbank defaults.',
  'pace.model': 'Investments grow at the return less fees and inflation and receive the monthly savings; cash, property and debts stay level in today’s dollars. Pre-tax: tax, benefits and withdrawals arrive in 1.0.',
  'room.title': 'Contribution room {year}',
  'room.confirmed': 'Confirmed',
  'room.entered': 'Entered',
  'room.over': 'Over',
  'room.cushion': 'In the allowance',
  'room.update': 'Update from CRA',
  'room.update_pool': '{pool} starting point from CRA',
  'room.noa_due': 'NOA due spring',
  'room.transfers_in': 'Direct transfers in · {n}',
  'room.you_employer': 'you {you} + employer {employer}',
  'room.unrecorded': 'Contributions not recorded in Snowbank',
  'room.estimate': 'indexed estimate',
  'room.lifetime_used_short': 'Lifetime {amount} used',
  'room.n_accounts': '{n} accounts',
  'room.italic': 'Italic indigo',
  'room.row.carried': 'Carried in',
  'room.row.restored': 'Withdrawals restored',
  'room.limit_footnote': '* {year} limit not yet published; indexed estimate until an app update brings CRA’s figure.',
  'room.confirm_noa': 'Confirm against NOA',
  'room.set_up': 'Set up',
  'room.not_set_up': 'Copy your starting point from CRA My Account or your latest Notice of Assessment (NOA).',
  'room.source.my_account': 'CRA My Account',
  'room.source.noa': 'NOA',
  'room.source.manual': 'entered',
  'room.room_jan1': 'Room on 1 Jan {year}',
  'room.from_start': 'carried from room on 1 Jan {year}',
  'room.contributions': 'Contributions',
  'room.contributions_n': 'Contributions · {n} accounts',
  'room.contributions_after': 'Contributions after {date}',
  'room.contributions_after_n': 'Contributions after {date} · {n} accounts',
  'room.available': 'Available today',
  'room.withdrawals_back': 'Withdrawals {year}, back on 1 Jan',
  'room.limit': '{year} limit',
  'room.limit_estimated': '{year} limit · estimated, not yet published',
  'room.deduction_limit': 'Deduction limit {year}',
  'room.unused': 'Unused contributions',
  'room.room_for': 'Room for {year}',
  'room.allowance': 'Cushion before penalty tax',
  'room.annual': 'Annual room {year}',
  'room.carried': 'Carried forward from {year}',
  'room.participation': 'Participation room {year}',
  'room.lifetime_used': 'Lifetime used · of 40,000',
  'room.lifetime_left': 'Lifetime left',
  'room.room_next': 'Room for {year}',
  'room.used': '{amount} used',
  'room.left': '{amount} left',
  'room.over_by': '{amount} over',
  'room.tfsa_note': 'No over-contribution allowance. A withdrawal does not free up room until next year.',
  'room.rrsp_note': 'Shared by every RRSP you contribute to, including a group RRSP. Contributions up to {date} can count for {year}.',
  'room.fhsa_note': 'Opened in {year}. Participation period ends 31 Dec {end}. Carry-forward capped at 8,000.',
  'room.by_year': 'TFSA by year',
  'room.by_year_caption': '= projected, not yet confirmed by CRA',
  'room.row.room': 'Room on 1 Jan',
  'room.row.limit': 'Annual limit',
  'room.row.contributions': 'Contributions',
  'room.row.withdrawals': 'Withdrawals',
  'room.row.left': 'Room at year end',
  'room.projected_col': '{year} · projected',
  'room.limits_source': 'Limits: {source}.',
  'room.form.year': 'Year',
  'room.form.source': 'From',
  'room.form.tfsa_room': 'Room on 1 January',
  'room.form.rrsp_limit': 'RRSP deduction limit',
  'room.form.rrsp_unused': 'Unused RRSP contributions',
  'room.form.rrsp_help': 'On your NOA for the previous year: “RRSP deduction limit for {year}” and “unused RRSP contributions”.',
  'room.form.fhsa_first': 'Year you opened your first FHSA',
  'room.form.fhsa_room': 'Participation room (optional)',
  'room.form.fhsa_lifetime': 'Contributed in earlier years (optional)',
  'room.form.unrecorded_c': 'Contributions since then, not recorded in Snowbank',
  'room.form.unrecorded_w': 'Withdrawals since then, not recorded in Snowbank',
  'room.form.save': 'Save',
  'room.form.cancel': 'Cancel',
  'room.difference': 'Entered {entered}; Snowbank had projected {projected}. Difference {difference}.',
  'room.difference_none': 'Entered {entered}; it matches Snowbank’s projection.',
  'loan.details': 'Loan details',
  'loan.rate': 'Interest rate',
  'loan.payment': 'Payment',
  'loan.frequency': 'Every',
  'loan.frequency.monthly': 'Month',
  'loan.frequency.semi_monthly': 'Half month',
  'loan.frequency.biweekly': 'Two weeks',
  'loan.frequency.weekly': 'Week',
  'loan.compounding': 'Compounding',
  'loan.compounding.semi_annual': 'Semi-annual (fixed-rate mortgage)',
  'loan.compounding.monthly': 'Monthly',
  'loan.summary': '{rate}% · {payment} every {frequency}',
  'loan.payoff': 'Debt payoff',
  'loan.payoff_caption': 'Whole loan, at the current rate and payment',
  'col.rate': 'Rate',
  'col.payment': 'Payment',
  'col.paid': 'Paid down',
  'col.payoff': 'Paid off',
  'col.interest_left': 'Interest left',
  'loan.fixed': 'fixed',
  'loan.paid_since': '{amount} since {date}',
  'loan.never': 'Payment doesn’t cover the interest',
  'export.title': 'Export',
  'export.json': 'Export everything as JSON',
  'export.json_caption': 'Profile, accounts, check-ins, imports, room starting points and loan details, in one file.',
  'export.csv': 'Export all records as CSV',
  'export.csv_caption': 'Every balance and amount moved, in the long layout: it imports back as is.',
  'profile.title': 'Profile',
  'profile.birth_year': 'Birth year',
  'profile.province': 'Province',
  'profile.save': 'Save',
  'profile.saved': 'Saved.',
  'checklist.label': 'Optional · any time',
  'checklist.title': 'Setup checklist',
  'checklist.folder': 'Choose a data folder',
  'checklist.account': 'Add an account',
  'checklist.profile': 'Profile',
  'checklist.profile_caption': 'Province and birth year · 1 min',
  'checklist.room': 'Contribution room',
  'checklist.room_caption': 'From CRA My Account or your latest NOA · 3 min',
  'checklist.loans': 'Loan details',
  'checklist.loans_caption': 'Rate, payment, compounding · for a payoff date',
  'checklist.import': 'Import history',
  'checklist.import_caption': 'Your old spreadsheet, one column per account',
  'checklist.foot': 'Nothing leaves this computer. No sign-up, no analytics.',
  'kind.tfsa': 'TFSA',
  'kind.rrsp': 'RRSP',
  'kind.fhsa': 'FHSA',
  'kind.non_registered': 'Non-registered',
  'kind.cash': 'Cash',
  'kind.property': 'Property',
  'kind.credit_card': 'Credit card',
  'kind.loan': 'Loan',
} as const;

export type Key = keyof typeof en;

export function t(key: Key, vars: Record<string, string | number> = {}): string {
  return en[key].replace(/\{(\w+)\}/g, (_, k: string) => String(vars[k] ?? `{${k}}`));
}

// Numbers, per docs/design/README.md "Numbers".
const amounts = new Intl.NumberFormat(locale, { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const headline = new Intl.NumberFormat(locale, { style: 'currency', currency: 'CAD', maximumFractionDigits: 0 });

/** Table amount without sign or $: 123456 -> "1,234.56". Callers add parentheses or "+". */
export const formatAmount = (cents: number) => amounts.format(Math.abs(cents) / 100);
const whole = new Intl.NumberFormat(locale, { maximumFractionDigits: 0 });
/** Whole dollars without sign or $: 123456 -> "1,235". */
export const formatWhole = (cents: number) => whole.format(Math.abs(cents) / 100);
/** Headline figure, whole dollars with $: "$414,461". */
export const formatHeadline = (cents: number) => headline.format(Math.abs(cents) / 100);

// Dates are ISO strings (YYYY-MM-DD) from the API, formatted day-month-year.
function parts(iso: string, opts: Intl.DateTimeFormatOptions) {
  const p = new Intl.DateTimeFormat(locale, { ...opts, timeZone: 'UTC' }).formatToParts(new Date(`${iso}T00:00:00Z`));
  return (type: string) => p.find((x) => x.type === type)?.value ?? '';
}
/** "1 Dec 2026" */
export function formatDate(iso: string) {
  const p = parts(iso, { day: 'numeric', month: 'short', year: 'numeric' });
  return `${p('day')} ${p('month')} ${p('year')}`;
}
/** "Tue 1 Dec 2026" */
export function formatDateLong(iso: string) {
  const p = parts(iso, { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' });
  return `${p('weekday')} ${p('day')} ${p('month')} ${p('year')}`;
}
/** "15 Nov" */
export function formatDayMonth(iso: string) {
  const p = parts(iso, { day: 'numeric', month: 'short' });
  return `${p('day')} ${p('month')}`;
}
/** "1 December" */
export function formatDayMonthLong(iso: string) {
  const p = parts(iso, { day: 'numeric', month: 'long' });
  return `${p('day')} ${p('month')}`;
}
/** A timestamp as "today, 09:12" or "1 Dec 2026, 09:12" in local time. */
export function formatWhen(timestamp: string) {
  const d = new Date(timestamp);
  const time = d.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit', hour12: false });
  const day = d.toLocaleDateString('en-CA') === new Date().toLocaleDateString('en-CA') ? 'today' : formatDate(d.toLocaleDateString('en-CA'));
  return `${day}, ${time}`;
}
/** "Jan" */
export function formatMonth(iso: string) {
  return parts(iso, { month: 'short' })('month');
}
/** "Jan 2026" */
export function formatMonthYear(iso: string) {
  const p = parts(iso, { month: 'short', year: 'numeric' });
  return `${p('month')} ${p('year')}`;
}
/** Axis label: 2000000 cents -> "20k". */
export function formatAxis(cents: number) {
  const d = cents / 100;
  const abs = Math.abs(d);
  const s = abs >= 1_000_000 ? `${+(abs / 1_000_000).toFixed(1)}M` : abs >= 1000 ? `${+(abs / 1000).toFixed(0)}k` : `${abs}`;
  return d < 0 ? `-${s}` : s;
}
/** "Tue 1 Dec" (no year) when in the current year, else "Tue 1 Dec 2026". */
export function formatDateShort(iso: string) {
  const p = parts(iso, { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' });
  const sameYear = p('year') === String(new Date().getFullYear());
  return `${p('weekday')} ${p('day')} ${p('month')}${sameYear ? '' : ` ${p('year')}`}`;
}
/** Days between two ISO dates. */
export const daysBetween = (from: string, to: string) => Math.round((Date.parse(to) - Date.parse(from)) / 86_400_000);
