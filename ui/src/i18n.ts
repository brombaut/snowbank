// All visible text goes through t(). fr-CA arrives in 1.0.
export const locale = 'en-CA';

const en = {
  'nav.net_worth': 'Net worth',
  'nav.check_in': 'Check-in',
  'nav.expenses': 'Expenses',
  'nav.accounts': 'Accounts',
  'nav.room': 'Contribution room',
  'nav.pace': 'Investing pace',
  'nav.import': 'Import & export',
  'side.data_folder': 'Data folder',
  'side.backed_up': 'Backed up {when}',
  'side.not_backed_up': 'No backup yet',

  'net_worth.title': 'Net worth',
  'net_worth.as_of': 'As of',
  'net_worth.assets_liabilities': 'Assets {assets} · Liabilities',
  'net_worth.change': 'Change',
  'net_worth.days': '{n} days',
  'net_worth.put_in': 'Saved',
  'net_worth.growth': 'Market growth',
  'net_worth.accounts': 'Accounts',
  'net_worth.accounts_caption': 'Amounts in CAD at your ownership share',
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
  'col.amount': 'Amount',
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
  'check_in.room_intro': 'Contributions are checked against your room as you type.',
  'check_in.room_line': '{pool}: {amount} of {available} available for {year}.',
  'check_in.room_over': '{pool}: {amount} against {available} available for {year}, {over} over.',
  'check_in.back': 'Back',
  'check_in.draft': 'Draft',
  'check_in.open': 'Open',
  'check_in.saved_at': 'Saved {time}',
  'check_in.moves': 'Money moved',
  'check_in.add_move': 'Add',
  'check_in.remove_move': 'Remove this entry',
  'check_in.discard': 'Discard draft',
  'check_in.discard_confirm': 'Discard every balance and entry typed this month?',
  'check_in.discard_yes': 'Discard',
  'check_in.finish': 'Finish check-in',
  'check_in.bad_date': '“{value}” is not a date (YYYY-MM-DD).',
  'move.contribution': 'Contribution',
  'move.withdrawal': 'Withdrawal',
  'move.employer': 'Employer contribution',
  'move.outside': 'Outside Snowbank',
  'move.institution': 'Direct transfer, other institution',
  'col.from_to': 'From / to',
  'check_in.review': 'Review',
  'check_in.show_all': 'Show all {n}',
  'check_in.show_fewer': 'Show fewer',
  'check_in.flag_heading': 'Check {account} before saving',
  'check_in.flag_heading_general': 'Check before saving',
  'check_in.summary': 'This check-in',
  'check_in.nw_change': 'Net worth change',
  'check_in.new_nw': 'New net worth',
  'check_in.bad_amount': '“{value}” is not an amount.',
  'check_in.past': 'Past check-ins',
  'check_in.delete': 'Delete',
  'check_in.delete_confirm': 'Delete the check-in of {date}? Its balances and money moved are removed.',
  'check_in.delete_yes': 'Delete check-in',
  'check_in.cancel': 'Cancel',

  'expenses.title': 'Expenses',
  'expenses.view.expenses': 'Expenses',
  'expenses.view.categories': 'Categories',
  'expenses.total': 'Total',
  'expenses.date': 'Date',
  'expenses.category': 'Category',
  'expenses.note': 'Note',
  'expenses.account': 'Account',
  'expenses.no_account': 'No account',
  'expenses.amount': 'Amount',
  'expenses.period': 'Period',
  'expenses.all_dates': 'All dates',
  'expenses.all_categories': 'All categories',
  'expenses.all_of': 'All of {name}',
  'expenses.add': 'Add expense',
  'expenses.done': 'Close',
  'expenses.empty': 'No expenses recorded.',
  'expenses.delete_confirm': 'Delete {category}, {amount}, on {date}?',
  'expenses.delete_yes': 'Delete expense',
  'spending.spent': 'Spent',
  'spending.compared': 'Compared with {period}',
  'spending.compared_average': 'Compared with average',
  'spending.more': '{amount} more',
  'spending.less': '{amount} less',
  'spending.same': 'The same',
  'spending.was': '{amount} spent',
  'spending.average': 'Monthly average',
  'spending.average_so_far': 'Average by the same day',
  'spending.average_of': 'Average {amount}',
  'spending.average_over': '{amount} a month, {period}',
  'spending.average_days': '{amount} by day {day} of the month',
  'spending.monthly': 'Monthly spending',
  'spending.yearly': 'Yearly spending',
  'spending.by_category': 'Spending by category',
  'spending.year_before': 'Year before',
  'spending.vs_average': 'Against average',
  'spending.vs_year': 'Against year before',
  'category.group': 'Group',
  'category.name': 'Name',
  'category.add': 'Add category',
  'category.delete_confirm': 'Delete {name}?',
  'category.delete_move': 'Delete {name} and move its expenses to:',
  'category.delete_yes': 'Delete category',
  'category.move_yes': 'Move and delete',
  'accounts.title': 'Accounts',
  'accounts.edit': 'Edit',
  'accounts.colour': 'Colour',
  'accounts.colour_tip': 'Change colour',
  'colour.red': 'Red',
  'colour.orange': 'Orange',
  'colour.yellow': 'Yellow',
  'colour.green': 'Green',
  'colour.teal': 'Teal',
  'colour.blue': 'Blue',
  'colour.indigo': 'Indigo',
  'colour.purple': 'Purple',
  'colour.pink': 'Pink',
  'colour.brown': 'Brown',
  'accounts.save': 'Save',
  'accounts.cancel': 'Cancel',
  'accounts.add': 'Add account',
  'accounts.name': 'Name',
  'accounts.balance_today': 'Balance today',

  'first_run.label': 'Setup · required',
  'first_run.title': 'Set up',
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
  'import.expenses': 'Expenses: one expense per row',
  'import.example': 'Header, for example',
  'import.preview': 'Check the file',
  'import.result': '{check_ins} check-ins from {from} to {to}: {balances} balances, {movements} amounts of money moved.',
  'import.result_expenses': '{count} expenses from {from} to {to}, {total} in all.',
  'import.new_categories': 'New categories',
  'import.rows': 'Rows to check',
  'import.col.group': 'Group',
  'import.col.category': 'Category',
  'import.col.type': 'Type',
  'import.col.expenses': 'Expenses',
  'import.col.total': 'Total',
  'import.col.row': 'Row',
  'import.col.date': 'Date',
  'import.col.note': 'Note',
  'import.col.amount': 'Amount',
  'import.col.reason': 'Reason',
  'import.fixed': 'Fixed',
  'import.variable': 'Variable',
  'import.reason.zero': 'Zero amount',
  'import.reason.repeat': 'Repeats an earlier row',
  'import.reason.recorded': 'Already recorded',
  'import.save': 'Import',
  'import.done': 'Imported {name}: {check_ins} check-ins.',
  'import.done_expenses': 'Imported {name}: {count} expenses.',
  'import.past': 'Past imports',
  'import.col.name': 'File',
  'import.col.when': 'Imported',
  'import.col.records': 'Records',
  'import.check_ins': '{count} check-ins',
  'import.expense_count': '{count} expenses',
  'import.undo': 'Undo',
  'import.undo_confirm': 'Undo {name}? Its {records} are deleted.',
  'import.undo_yes': 'Undo import',
  'import.docs': 'The layouts are described in docs/IMPORT.md.',
  'chart.monthly': 'Monthly change',
  'chart.change': 'Change',
  'chart.put_in': 'Saved',
  'chart.saved_cash': 'Chequing & savings',
  'chart.saved_invested': 'Investment contributions',
  'chart.saved_debt': 'Debt paid',
  'chart.growth': 'Market growth',
  'chart.unsplit': 'Not split',
  'chart.net_worth': 'Net worth',
  'chart.range': 'Range',
  'chart.range_last': 'Last',
  'chart.total': 'Total',
  'chart.average_month': 'Monthly average',
  'chart.average_year': 'Yearly average',
  'chart.rolling_month': '3-month average',
  'chart.rolling_year': '3-year average',
  'chart.range_year': 'Calendar year',
  'chart.range_1y': '1 year',
  'chart.range_3y': '3 years',
  'chart.range_5y': '5 years',
  'chart.range_all': 'All',
  'col.month': 'Month',
  'col.net_worth': 'Net worth',
  'col.unsplit': 'Not split',
  'pace.title': 'Investing pace',
  'pace.average': 'Invested per month · 12-mo average',
  'pace.average_over': 'Over {n} months',
  'pace.no_average': 'Needs two check-ins a month or more apart.',
  'pace.return_year': 'Return in {year}',
  'pace.return_year_caption': 'So far this year',
  'pace.at_pace': 'Investments in {years} years',
  'pace.at_pace_age': 'Investments at age {age}',
  'pace.at_pace_caption': 'Put in {put_in} · market growth {growth}',
  'pace.projection': 'Projection',
  'pace.projection_caption': 'Investments · ahead in today’s dollars',
  'pace.put_in': 'Put in',
  'pace.growth': 'Market growth',
  'pace.incl_employer': 'incl. employer contributions {amount} / mo',
  'pace.of_which_employer': 'Of which employer',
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
  'pace.monthly': 'Invested per month',
  'pace.monthly_default': 'From your last {n} months',
  'pace.years': 'Years ahead',
  'pace.to_age': 'Projection to age',
  'pace.runway': 'Registered room runs out',
  'pace.runway_never': 'Not at this pace',
  'pace.runway_caption': 'Unused {available} · new {yearly} / yr',
  'pace.next_milestone': 'Next milestone · {amount}',
  'pace.next_milestone_caption': 'In {time}',
  'pace.milestones': 'Milestones',
  'pace.milestones_caption': 'Investments · ahead in the dollars of the day',
  'pace.milestone': 'Milestone',
  'pace.reached': 'Reached',
  'pace.time_taken': 'Time taken',
  'pace.col.age': 'Age',
  'pace.return_row': 'Return',
  'pace.yours': 'Yours since {year}: {pct} / yr after fees',
  'pace.yours_five': 'Yours over 5 years: {pct} / yr after fees',
  'pace.col.investments': 'Investments',
  'pace.source': 'Default from the {source}.',
  'room.title': 'Contribution room {year}',
  'room.over': 'Over',
  'room.cushion': 'In the allowance',
  'room.contributions_sheet': 'Contributions',
  'room.contributions_view': 'Year',
  'room.all_years': 'All years',
  'room.total': 'Total',
  'room.edit.tfsa': 'Edit starting room',
  'room.edit.rrsp': 'Edit starting room and income',
  'room.edit.fhsa': 'Edit opening year and starting room',
  'room.edit_title.tfsa': 'TFSA starting room',
  'room.edit_title.rrsp': 'RRSP starting room and income',
  'room.edit_title.fhsa': 'FHSA opening year and starting room',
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
  'room.set_up': 'Set up',
  'room.not_set_up': 'Enter your room for the year your history starts.',
  'room.not_set_up_fhsa': 'Enter the year you opened your first FHSA.',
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
  'room.new_room': 'New room from {year} income',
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
  'room.form.room_jan1': 'Room on 1 January',
  'room.form.room_for': 'Room for the year',
  'room.form.earned_income': 'Earned income {year}',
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
  'export.json_caption': 'Everything Snowbank records, in one file.',
  'export.csv': 'Export balances and money moved as CSV',
  'export.expenses': 'Export expenses as CSV',
  'export.expenses_caption': 'Every expense, in the expenses layout: it imports back as is.',
  'export.csv_caption': 'Every balance and amount moved, in the long layout: it imports back as is.',
  'profile.title': 'Profile',
  'profile.birth_year': 'Birth year',
  'profile.province': 'Province of residence',
  'profile.save': 'Save',
  'profile.saved': 'Saved.',
  'checklist.label': 'Optional · any time',
  'checklist.title': 'Setup checklist',
  'checklist.folder': 'Choose a data folder',
  'checklist.account': 'Add an account',
  'checklist.profile': 'Profile',
  'checklist.profile_caption': 'Province of residence and birth year · 1 min',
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
/** "Nov 2026" for a whole month, "2026" for a whole year, "Jan 2026 – Nov 2026"
 *  for several months, "1–24 Nov 2026" or "1 Jan – 24 Nov 2026" otherwise. */
export function formatSpan(from: string, to: string) {
  const lastDay = new Date(Date.UTC(Number(to.slice(0, 4)), Number(to.slice(5, 7)), 0)).getUTCDate();
  if (!from.endsWith('-01') || Number(to.slice(8)) !== lastDay) {
    if (from.slice(0, 7) === to.slice(0, 7)) return `${Number(from.slice(8))}–${formatDate(to)}`;
    return `${from.slice(0, 4) === to.slice(0, 4) ? formatDayMonth(from) : formatDate(from)} – ${formatDate(to)}`;
  }
  if (from.slice(0, 7) === to.slice(0, 7)) return formatMonthYear(from);
  if (from.slice(0, 4) === to.slice(0, 4) && from.slice(5, 7) === '01' && to.slice(5, 7) === '12') return from.slice(0, 4);
  return `${formatMonthYear(from)} – ${formatMonthYear(to)}`;
}
/** "Jan 2026" */
export function formatMonthYear(iso: string) {
  const p = parts(iso, { month: 'short', year: 'numeric' });
  return `${p('month')} ${p('year')}`;
}
/** Months as "1 yr 9 mo", "9 mo" or "2 yr"; under a month, "< 1 mo". */
export function formatMonths(n: number) {
  const [y, m] = [Math.floor(n / 12), n % 12];
  return [y && `${y} yr`, m && `${m} mo`].filter(Boolean).join(' ') || '< 1 mo';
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
