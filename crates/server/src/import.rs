//! History import: the wide, long, expenses, pay and room CSV layouts documented in docs/IMPORT.md.

use crate::expenses::same;
use chrono::NaiveDate;
use engine::expenses::{Category, Expense};
use engine::pay::{Pay, PayKind};
use engine::room::{Pool, RoomYear};
use engine::{Account, AccountBalance, Cents, Movement, MovementKind, NewCheckIn};
use std::collections::{BTreeMap, HashMap};

/// A parsed check-in with the file row it starts on, for error messages.
pub type Parsed = Vec<(usize, NewCheckIn)>;

/// "1,234.56", "$1,234.56", "-12", "(12.00)" -> cents. None if not an amount.
pub(crate) fn parse_amount(s: &str) -> Option<Cents> {
    let s: String = s.chars().filter(|c| !matches!(c, ' ' | ',' | '$')).collect();
    let (neg, s) = match s.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        Some(inner) => (true, inner.to_owned()),
        None => match s.strip_prefix('-') {
            Some(rest) => (true, rest.to_owned()),
            None => (false, s),
        },
    };
    let (whole, frac) = s.split_once('.').unwrap_or((&s, ""));
    if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) || frac.len() > 2 || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let cents = whole.parse::<i64>().ok()?.checked_mul(100)? + format!("{frac:0<2}").parse::<i64>().ok()?;
    Some(Cents(if neg { -cents } else { cents }))
}

fn parse_date(row: usize, s: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| format!("Row {row}: “{s}” is not a date (use YYYY-MM-DD)."))
}

fn find<'a>(accounts: &'a [Account], name: &str) -> Option<&'a Account> {
    accounts.iter().find(|a| a.name.eq_ignore_ascii_case(name.trim()))
}

fn reader(text: &str) -> csv::Reader<&[u8]> {
    csv::ReaderBuilder::new().trim(csv::Trim::All).from_reader(text.as_bytes())
}

fn unknown_accounts(names: &[String]) -> String {
    format!(
        "These columns don't match an account: {}. Add the accounts first, or rename the columns to match.",
        names.join(", ")
    )
}

/// Wide: a `date` column, then one column per account headed by its name, with
/// optional `<name> [in]` and `<name> [out]` columns for money in and out.
pub fn wide(text: &str, accounts: &[Account]) -> Result<Parsed, String> {
    #[derive(Clone, Copy, PartialEq)]
    enum Role {
        Balance,
        In,
        Out,
    }
    let mut rdr = reader(text);
    let headers = rdr.headers().map_err(|e| e.to_string())?.clone();
    if !headers.get(0).is_some_and(|h| h.eq_ignore_ascii_case("date")) {
        return Err("The first column must be headed “date”.".into());
    }

    let mut columns: Vec<(&Account, Role)> = vec![];
    let mut unknown = vec![];
    for h in headers.iter().skip(1) {
        let (name, role) = if let Some(n) = h.strip_suffix("[in]") {
            (n.trim(), Role::In)
        } else if let Some(n) = h.strip_suffix("[out]") {
            (n.trim(), Role::Out)
        } else {
            (h, Role::Balance)
        };
        let Some(account) = find(accounts, name) else {
            unknown.push(name.to_owned());
            continue;
        };
        if columns.iter().any(|(a, r)| a.id == account.id && *r == role) {
            return Err(format!("“{h}” appears twice in the header."));
        }
        if role != Role::Balance && !account.kind.tracks_movements() {
            return Err(format!(
                "Money in and out columns are only for investment, registered and property accounts; {} isn't one.",
                account.name
            ));
        }
        columns.push((account, role));
    }
    if !unknown.is_empty() {
        return Err(unknown_accounts(&unknown));
    }
    for (a, role) in &columns {
        if *role != Role::Balance && !columns.iter().any(|(b, r)| b.id == a.id && *r == Role::Balance) {
            return Err(format!("“{}” has money in or out columns but no balance column.", a.name));
        }
    }
    // Accounts with an in or out column have money in/out data on every row.
    let has_movements = |a: &Account| columns.iter().any(|(b, r)| b.id == a.id && *r != Role::Balance);

    let mut out: Parsed = vec![];
    for (i, record) in rdr.records().enumerate() {
        let row = i + 2; // the header is row 1
        let record = record.map_err(|e| format!("Row {row}: {e}"))?;
        let date = parse_date(row, record.get(0).unwrap_or(""))?;
        if out.iter().any(|(_, c)| c.date == date) {
            return Err(format!("Row {row}: {date} appears twice; each date is one row."));
        }
        let mut c = NewCheckIn { date, balances: vec![], movements: vec![] };
        for ((account, role), cell) in columns.iter().zip(record.iter().skip(1)) {
            if cell.is_empty() {
                continue;
            }
            let cents = parse_amount(cell)
                .ok_or_else(|| format!("Row {row}, column “{}”: “{cell}” is not an amount.", account.name))?;
            match role {
                Role::Balance => c.balances.push(AccountBalance {
                    account_id: account.id,
                    cents,
                    movements_recorded: !account.kind.tracks_movements() || has_movements(account),
                }),
                Role::In | Role::Out if cents.0 < 0 => {
                    return Err(format!("Row {row}: money in and out for {} must be positive.", account.name));
                }
                Role::In | Role::Out if cents.0 == 0 => {}
                Role::In | Role::Out => c.movements.push(Movement {
                    account_id: account.id,
                    kind: if *role == Role::In { MovementKind::Contribution } else { MovementKind::Withdrawal },
                    cents,
                    counterpart_account_id: None,
                    employer: false,
                    date: None,
                }),
            }
        }
        if let Some(m) = c.movements.iter().find(|m| !c.balances.iter().any(|b| b.account_id == m.account_id)) {
            let name = &accounts.iter().find(|a| a.id == m.account_id).expect("known").name;
            return Err(format!("Row {row}: {name} has money in or out but no balance."));
        }
        if !c.balances.is_empty() {
            out.push((row, c));
        }
    }
    out.sort_by_key(|(_, c)| c.date);
    Ok(out)
}

/// Long: one record per row, with columns `date`, `account`, `record`
/// (balance, contribution, withdrawal, transfer_in, transfer_out), `amount`,
/// and optional `counterpart` (the other account) and `moved_on` (the day
/// money moved, when not the row's date).
pub fn long(text: &str, accounts: &[Account]) -> Result<Parsed, String> {
    let mut rdr = reader(text);
    let headers = rdr.headers().map_err(|e| e.to_string())?.clone();
    let col = |name: &str| headers.iter().position(|h| h.eq_ignore_ascii_case(name));
    let (Some(date_col), Some(account_col), Some(record_col), Some(amount_col)) =
        (col("date"), col("account"), col("record"), col("amount"))
    else {
        return Err("The header must have the columns date, account, record and amount.".into());
    };
    let counterpart_col = col("counterpart");
    let moved_col = col("moved_on");

    let mut by_date: BTreeMap<NaiveDate, (usize, NewCheckIn)> = BTreeMap::new();
    let mut unknown: Vec<String> = vec![];
    for (i, record) in rdr.records().enumerate() {
        let row = i + 2;
        let record = record.map_err(|e| format!("Row {row}: {e}"))?;
        let get = |c: usize| record.get(c).unwrap_or("");
        let date = parse_date(row, get(date_col))?;
        let Some(account) = find(accounts, get(account_col)) else {
            if !unknown.contains(&get(account_col).to_owned()) {
                unknown.push(get(account_col).to_owned());
            }
            continue;
        };
        let amount = get(amount_col);
        let cents = parse_amount(amount).ok_or_else(|| format!("Row {row}: “{amount}” is not an amount."))?;
        let c = &mut by_date.entry(date).or_insert_with(|| (row, NewCheckIn { date, balances: vec![], movements: vec![] })).1;
        let record_kind = get(record_col).to_ascii_lowercase();
        if record_kind == "balance" {
            if c.balances.iter().any(|b| b.account_id == account.id) {
                return Err(format!("Row {row}: {} already has a balance on {date}.", account.name));
            }
            c.balances.push(AccountBalance { account_id: account.id, cents, movements_recorded: true });
            continue;
        }
        // An employer contribution is a contribution made by the employer.
        let employer = record_kind == "employer_contribution";
        let record_kind = if employer { "contribution".to_owned() } else { record_kind };
        let Some(kind) = MovementKind::parse(&record_kind) else {
            return Err(format!(
                "Row {row}: “{}” is not a record type (balance, contribution, employer_contribution, withdrawal, transfer_in, transfer_out).",
                get(record_col)
            ));
        };
        let counterpart = counterpart_col.map(get).filter(|s| !s.is_empty());
        let counterpart_account_id = match counterpart {
            Some(name) => Some(find(accounts, name).ok_or_else(|| unknown_accounts(&[name.to_owned()]))?.id),
            None => None,
        };
        let moved_on = moved_col.map(get).filter(|s| !s.is_empty()).map(|s| parse_date(row, s)).transpose()?;
        c.movements.push(Movement { account_id: account.id, kind, cents, counterpart_account_id, employer, date: moved_on });
    }
    if !unknown.is_empty() {
        return Err(unknown_accounts(&unknown));
    }
    Ok(by_date.into_values().collect())
}

/// Finds the columns named in the header. An unknown one is refused, so that a
/// misspelled one isn't lost.
fn columns<const N: usize>(rdr: &mut csv::Reader<&[u8]>, names: [&str; N], required: &[&str]) -> Result<[Option<usize>; N], String> {
    let headers = rdr.headers().map_err(|e| e.to_string())?;
    let mut at = [None; N];
    for (i, h) in headers.iter().enumerate() {
        let Some(c) = names.iter().position(|c| c.eq_ignore_ascii_case(h)) else {
            return Err(format!("“{h}” is not a column of this layout ({}).", names.join(", ")));
        };
        if at[c].replace(i).is_some() {
            return Err(format!("“{h}” appears twice in the header."));
        }
    }
    if required.iter().any(|r| at[names.iter().position(|n| n == r).expect("a column")].is_none()) {
        let (last, rest) = required.split_last().expect("some are required");
        return Err(format!("The header must have the columns {} and {last}.", rest.join(", ")));
    }
    Ok(at)
}

/// The line each record starts on in the file, as a quoted cell can run over
/// several. Counted here because csv's own count is off after \r\n and blank lines.
struct Lines<'a> {
    text: &'a [u8],
    row: usize,
    counted: usize,
}

impl Lines<'_> {
    fn new(text: &str) -> Lines<'_> {
        Lines { text: text.as_bytes(), row: 1, counted: 0 }
    }

    /// Call for each record in turn.
    fn row(&mut self, record: &csv::StringRecord) -> usize {
        let mut start = record.position().map_or(0, |p| p.byte() as usize);
        start += self.text[start..].iter().take_while(|b| matches!(b, b'\r' | b'\n')).count();
        self.row += self.text[self.counted..start].iter().filter(|b| **b == b'\n').count();
        self.counted = start;
        self.row
    }
}

const EXPENSE_COLUMNS: [&str; 8] = ["date", "amount", "group", "category", "note", "type", "account", "one_off"];

/// Parsed expenses, in file order.
#[derive(Default)]
pub struct ParsedExpenses {
    /// Categories Snowbank doesn't have yet, with temporary (negative) ids.
    pub new_categories: Vec<Category>,
    /// Each with its file row.
    pub expenses: Vec<(usize, Expense)>,
}

/// Expenses: one per row, with columns `date`, `amount`, `group`, `category`,
/// and optional `note`, `type` (fixed or variable), `account` and `one_off` (yes or no).
pub fn expenses(text: &str, accounts: &[Account], categories: &[Category]) -> Result<ParsedExpenses, String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut rdr = reader(text);
    let at = columns(&mut rdr, EXPENSE_COLUMNS, &["date", "amount", "group", "category"])?;

    let mut out = ParsedExpenses::default();
    // Lowercase group and category -> id, and lowercase group -> its spelling.
    let key = |g: &str, n: &str| (g.to_lowercase(), n.to_lowercase());
    let mut ids: HashMap<(String, String), i64> = categories.iter().map(|c| (key(&c.group, &c.name), c.id)).collect();
    let mut groups: HashMap<String, String> = HashMap::new();
    for c in categories {
        groups.entry(c.group.to_lowercase()).or_insert_with(|| c.group.clone());
    }
    // The type given for each new category, with its row.
    let mut types: HashMap<i64, (usize, bool)> = HashMap::new();
    let mut unknown: Vec<String> = vec![];
    let mut lines = Lines::new(text);
    for record in rdr.records() {
        let record = record.map_err(|e| e.to_string())?;
        let row = lines.row(&record);
        let [date, amount, group, category, note, kind, account, one_off] = at.map(|i| i.and_then(|i| record.get(i)).unwrap_or(""));
        let date = parse_date(row, date)?;
        let cents = parse_amount(amount).ok_or_else(|| format!("Row {row}: “{amount}” is not an amount."))?;
        if group.is_empty() || category.is_empty() {
            return Err(format!("Row {row}: an expense needs a group and a category."));
        }
        let fixed = match kind {
            "" => None,
            k if same(k, "fixed") => Some(true),
            k if same(k, "variable") => Some(false),
            k => return Err(format!("Row {row}: “{k}” is not a type (fixed or variable).")),
        };
        let one_off = match one_off {
            "" => false,
            o if same(o, "no") => false,
            o if same(o, "yes") => true,
            o => return Err(format!("Row {row}: “{o}” is not yes or no (one_off).")),
        };
        let account_id = match account {
            "" => None,
            name => match find(accounts, name) {
                Some(a) => Some(a.id),
                None => {
                    if !unknown.iter().any(|u| same(u, name)) {
                        unknown.push(name.to_owned());
                    }
                    continue;
                }
            },
        };
        let category_id = *ids.entry(key(group, category)).or_insert_with(|| {
            let id = -(out.new_categories.len() as i64) - 1;
            let group = groups.entry(group.to_lowercase()).or_insert_with(|| group.to_owned()).clone();
            out.new_categories.push(Category { id, group, name: category.to_owned(), fixed: false });
            id
        });
        // The type is for new categories; one Snowbank has keeps its own.
        if let (Some(new), Some(fixed)) = (out.new_categories.iter_mut().find(|c| c.id == category_id), fixed) {
            let (first, was) = *types.entry(category_id).or_insert((row, fixed));
            if was != fixed {
                let name = |f: bool| if f { "fixed" } else { "variable" };
                return Err(format!(
                    "Row {row}: {} → {} is {} here but {} on row {first}. A category is one or the other.",
                    new.group, new.name, name(fixed), name(was)
                ));
            }
            new.fixed = fixed;
        }
        let note = (!note.is_empty()).then(|| note.to_owned());
        out.expenses.push((row, Expense { id: 0, date, cents, category_id, note, account_id, one_off, bill_id: None, confirmed: true, label: None }));
    }
    if !unknown.is_empty() {
        return Err(format!("These accounts aren't in Snowbank: {}. Add them first, or leave the account blank.", unknown.join(", ")));
    }
    Ok(out)
}

pub const PAY_COLUMNS: [&str; 9] = ["date", "source", "gross", "taxable_benefits", "pre_tax", "taxes", "post_tax", "take_home", "type"];

/// Pay: one per row, with columns `date`, `source`, `gross`, and optional
/// `taxable_benefits`, `pre_tax`, `taxes`, `post_tax`, `take_home` and `type`
/// (pay or other). Each comes with its file row, in file order.
pub fn pay(text: &str) -> Result<Vec<(usize, Pay)>, String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut rdr = reader(text);
    let at = columns(&mut rdr, PAY_COLUMNS, &["date", "source", "gross"])?;
    let mut lines = Lines::new(text);
    let mut out = vec![];
    for record in rdr.records() {
        let record = record.map_err(|e| e.to_string())?;
        let row = lines.row(&record);
        let [date, source, gross, benefits, pre_tax, taxes, post_tax, take_home, kind] = at.map(|i| i.and_then(|i| record.get(i)).unwrap_or(""));
        let date = parse_date(row, date)?;
        if source.is_empty() {
            return Err(format!("Row {row}: pay needs a source, such as the employer."));
        }
        let amount = |s: &str| parse_amount(s).ok_or_else(|| format!("Row {row}: “{s}” is not an amount."));
        let or_zero = |s: &str| if s.is_empty() { Ok(Cents(0)) } else { amount(s) };
        let (gross, pre_tax, taxes, post_tax) = (amount(gross)?, or_zero(pre_tax)?, or_zero(taxes)?, or_zero(post_tax)?);
        let kind = match kind.to_lowercase().as_str() {
            "" => PayKind::Pay,
            k => PayKind::parse(k).ok_or_else(|| format!("Row {row}: “{kind}” is not a type (pay or other)."))?,
        };
        let take_home = if take_home.is_empty() { engine::pay::take_home(gross, pre_tax, taxes, post_tax) } else { amount(take_home)? };
        out.push((row, Pay { id: 0, date, source: source.to_owned(), kind, gross, taxable_benefits: or_zero(benefits)?, pre_tax, taxes, post_tax, take_home }));
    }
    Ok(out)
}

/// Room: one year of one plan per row, with columns `account` (TFSA, RRSP or
/// FHSA), `year`, `total room`, `contributions` and optional `unused room`.
/// Each comes with its file row and the unused room given, in file order.
pub fn room(text: &str) -> Result<Vec<(usize, RoomYear, Option<Cents>)>, String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut rdr = reader(text);
    let names = ["account", "year", "total room", "contributions", "unused room"];
    let at = columns(&mut rdr, names, &["account", "year", "total room", "contributions"])?;
    let mut lines = Lines::new(text);
    let mut out: Vec<(usize, RoomYear, Option<Cents>)> = vec![];
    for record in rdr.records() {
        let record = record.map_err(|e| e.to_string())?;
        let row = lines.row(&record);
        let [account, year, room, contributions, unused] = at.map(|i| i.and_then(|i| record.get(i)).unwrap_or(""));
        let pool = Pool::parse(&account.to_lowercase()).ok_or_else(|| format!("Row {row}: “{account}” is not TFSA, RRSP or FHSA."))?;
        let year = year.parse::<i32>().ok().filter(|y| (1957..=2200).contains(y)).ok_or_else(|| format!("Row {row}: “{year}” is not a year."))?;
        let amount = |s: &str| parse_amount(s).ok_or_else(|| format!("Row {row}: “{s}” is not an amount."));
        if out.iter().any(|(_, y, _)| (y.pool, y.year) == (pool, year)) {
            return Err(format!("Row {row}: {} {year} appears twice; each year of an account is one row.", account.to_uppercase()));
        }
        let unused = if unused.is_empty() { None } else { Some(amount(unused)?) };
        out.push((row, RoomYear { pool, year, room: amount(room)?, contributions: amount(contributions)? }, unused));
    }
    Ok(out)
}
