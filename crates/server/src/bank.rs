//! Bank files: read with the columns the user picks, sorted row by row, then
//! saved as expenses (docs/IMPORT.md).

use crate::bills::AsOf;
use crate::expenses::{ExpenseEntry, check_expense};
use crate::import::parse_amount;
use crate::{ApiResult, AppState, ErrorBody, PreviewQuery, bad, not_found};
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::{Datelike, NaiveDate};
use engine::Cents;
use engine::bank::BankRow;
use engine::bills::{Bill, month};
use engine::expenses::Expense;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use storage::{BankFile, BankSave, Store};
use utoipa::ToSchema;

/// Which column of the file holds what, counted from 0.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub(crate) struct BankColumns {
    date: usize,
    /// Joined in this order, with a space between.
    labels: Vec<usize>,
    /// The amount; only money out when `money_in` is a column of its own.
    amount: usize,
    money_in: Option<usize>,
    /// In a single amount column, whether what you spent is negative.
    #[serde(default)]
    spent_negative: bool,
    /// How the dates are written, one of the result's `date_formats`. The first that fits when left out.
    date_format: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct NewBankFile {
    name: String,
    /// The CSV file's text.
    text: String,
    /// Those last used for a file with this header, or a guess, when left out.
    columns: Option<BankColumns>,
    /// The account the file is from, set on every row.
    account_id: Option<i64>,
}

#[derive(Serialize, ToSchema)]
pub(crate) struct BankFileResult {
    saved: bool,
    /// Its import's id; null for a preview.
    id: Option<i64>,
    columns: BankColumns,
    /// The file's columns: their names, if it has a header, and first values.
    file_columns: Vec<FileColumn>,
    /// The ways every date in the date column can be read, as in "%m/%d/%Y".
    date_formats: Vec<String>,
    /// Why these columns don't work, if they don't. Then there are no rows.
    problem: Option<String>,
    count: usize,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
    /// Every row, as read.
    rows: Vec<ReadRow>,
}

#[derive(Serialize, ToSchema)]
struct FileColumn {
    name: Option<String>,
    sample: String,
}

#[derive(Clone, Serialize, ToSchema)]
struct ReadRow {
    date: NaiveDate,
    /// Money out. Negative for money in.
    cents: Cents,
    label: String,
}

const DATE_FORMATS: &[&str] = &["%Y-%m-%d", "%Y/%m/%d", "%Y%m%d", "%m/%d/%Y", "%d/%m/%Y", "%m-%d-%Y", "%d-%m-%Y", "%m/%d/%y", "%d/%m/%y", "%B %d, %Y", "%d %B %Y", "%d-%B-%Y", "%d-%B-%y"];

fn date(s: &str, format: &str) -> Option<NaiveDate> {
    // %Y also reads "26" as the year 26, and %Y%m%d any long number.
    NaiveDate::parse_from_str(s, format).ok().filter(|d| (1990..2100).contains(&d.year()))
}

/// Like the other layouts' amounts, and also "1 234,56" and "+12.00".
fn amount(s: &str) -> Option<Cents> {
    let mut s: String = s.trim().trim_start_matches('+').chars().filter(|c| !c.is_whitespace()).collect();
    if let Some((_, frac)) = s.rsplit_once(',')
        && !s.contains('.')
        && frac.trim_end_matches(['$', ')']).len() < 3
    {
        s = s.replace(',', ".");
    }
    parse_amount(&s)
}

/// A file's cells, without the lines some banks put above the header.
struct Sheet {
    /// None when the first line is already a transaction.
    header: Option<Vec<String>>,
    /// Each with its line in the file.
    rows: Vec<(u64, Vec<String>)>,
}

fn read(text: &str) -> Result<Sheet, String> {
    let text = text.trim_start_matches('\u{feff}');
    let count = |c: char| text.matches(c).count();
    let delimiter = if count(';') > count(',') { b';' } else if count('\t') > count(',') { b'\t' } else { b',' };
    let mut rows = vec![];
    for r in csv::ReaderBuilder::new().has_headers(false).flexible(true).trim(csv::Trim::All).delimiter(delimiter).from_reader(text.as_bytes()).records() {
        let r = r.map_err(|e| e.to_string())?;
        let cells: Vec<String> = r.iter().map(str::to_owned).collect();
        if cells.iter().any(|c| !c.is_empty()) {
            rows.push((r.position().map_or(0, |p| p.line()), cells));
        }
    }
    let width = rows.iter().map(|(_, r)| r.len()).max().unwrap_or(0);
    if width < 3 {
        return Err("The file needs at least three columns: a date, a label and an amount, separated by commas.".into());
    }
    // Lines above the header are shorter; a transaction can be too, but has a date.
    let is_transaction = |r: &[String]| r.iter().any(|c| DATE_FORMATS.iter().any(|f| date(c, f).is_some())) && r.iter().any(|c| amount(c).is_some());
    let start = rows.iter().position(|(_, r)| r.len() == width || is_transaction(r)).unwrap_or(0);
    rows.drain(..start);
    let header = (!is_transaction(&rows[0].1)).then(|| rows.remove(0).1);
    if rows.is_empty() {
        return Err("The file has no transactions.".into());
    }
    Ok(Sheet { header, rows })
}

impl Sheet {
    fn width(&self) -> usize {
        self.rows.iter().map(|(_, r)| r.len()).chain(self.header.iter().map(Vec::len)).max().unwrap_or(0)
    }

    fn cells(&self, column: usize) -> impl Iterator<Item = &str> {
        self.rows.iter().map(move |(_, r)| r.get(column).map_or("", String::as_str))
    }

    /// Tells one bank's files from another's.
    fn signature(&self) -> String {
        self.header.as_ref().map_or_else(|| format!("{} columns", self.width()), |h| h.join("\n").to_lowercase())
    }

    fn date_formats(&self, column: usize) -> Vec<String> {
        DATE_FORMATS.iter().filter(|f| self.cells(column).all(|c| date(c, f).is_some())).map(|f| f.to_string()).collect()
    }

    /// A first guess: from the header's words, else from what the cells hold.
    fn guess(&self) -> BankColumns {
        let columns = 0..self.width();
        let named = |words: &[&str]| {
            let h = self.header.as_ref()?;
            words.iter().find_map(|w| h.iter().position(|n| n.to_lowercase().contains(w)))
        };
        let dates: Vec<usize> = columns.clone().filter(|c| !self.date_formats(*c).is_empty()).collect();
        let date = named(&["date"]).filter(|c| dates.contains(c)).or(dates.first().copied()).unwrap_or(0);
        let some = |c: usize| self.cells(c).any(|x| !x.is_empty());
        let money: Vec<usize> = columns.clone().filter(|c| !dates.contains(c) && some(*c) && self.cells(*c).all(|x| x.is_empty() || amount(x).is_some())).collect();
        let is_money = |c: &usize| money.contains(c);
        let label = named(&["description", "label", "merchant", "payee", "detail", "détail", "name", "memo"]).filter(|c| *c != date && !is_money(c)).unwrap_or_else(|| {
            // The column with the most letters.
            columns.clone().filter(|c| *c != date).max_by_key(|c| self.cells(*c).flat_map(str::chars).filter(|x| x.is_alphabetic()).count()).unwrap_or(1)
        });
        let out = named(&["debit", "débit", "withdraw", "retrait", "money out", "paid out"]).filter(is_money);
        let money_in = named(&["credit", "crédit", "deposit", "dépôt", "money in", "paid in"]).filter(is_money);
        // Without names, a pair of columns where each row fills only one.
        let pair = || money.windows(2).find(|w| self.cells(w[0]).zip(self.cells(w[1])).all(|(a, b)| a.is_empty() != b.is_empty())).map(|w| (w[0], w[1]));
        let single = named(&["amount", "montant", "cad"]).filter(is_money);
        let (amount_column, money_in) = match (out, money_in, single) {
            (Some(o), Some(i), _) if o != i => (o, Some(i)),
            (_, _, Some(a)) => (a, None),
            _ => pair().map_or((money.first().copied().unwrap_or(2), None), |(o, i)| (o, Some(i))),
        };
        // Most rows of a file are spending.
        let negative = self.cells(amount_column).filter(|x| amount(x).is_some_and(|c| c.0 < 0)).count();
        BankColumns { date, labels: vec![label], amount: amount_column, money_in, spent_negative: money_in.is_none() && negative * 2 > self.rows.len(), date_format: None }
    }

    fn rows(&self, c: &BankColumns, formats: &[String]) -> Result<Vec<ReadRow>, String> {
        if c.labels.is_empty() {
            return Err("Choose a column for the label.".into());
        }
        let columns: Vec<usize> = [c.date, c.amount].into_iter().chain(c.money_in).chain(c.labels.iter().copied()).collect();
        if columns.iter().any(|x| *x >= self.width()) {
            return Err("One of the columns isn't in the file.".into());
        }
        if columns.iter().collect::<HashSet<_>>().len() < columns.len() {
            return Err("Choose a different column for each.".into());
        }
        let format = match &c.date_format {
            Some(f) if formats.contains(f) => f,
            _ => match formats.first() {
                Some(f) => f,
                None => {
                    let (line, cell) = self.rows.iter().map(|(n, _)| n).zip(self.cells(c.date)).find(|(_, x)| DATE_FORMATS.iter().all(|f| date(x, f).is_none())).unwrap_or((&self.rows[0].0, "The dates"));
                    return Err(format!("Row {line}: “{cell}” isn't a date Snowbank can read, or isn't written like the others."));
                }
            },
        };
        let mut out = vec![];
        for (line, r) in &self.rows {
            let cell = |i: usize| r.get(i).map_or("", String::as_str);
            let money = |i: usize| match cell(i) {
                "" => Ok(None),
                x => amount(x).map(Some).ok_or_else(|| format!("Row {line}: “{x}” isn't an amount.")),
            };
            let cents = match (money(c.amount)?, c.money_in.map(money).transpose()?.flatten()) {
                (None, None) => return Err(format!("Row {line} has no amount.")),
                // Two columns: some banks write money out as negative there too.
                (o, i) if c.money_in.is_some() => o.map_or(0, |x| x.0.abs()) - i.map_or(0, |x| x.0.abs()),
                (o, _) => o.map_or(0, |x| x.0) * if c.spent_negative { -1 } else { 1 },
            };
            let label = c.labels.iter().flat_map(|i| cell(*i).split_whitespace()).collect::<Vec<_>>().join(" ");
            // Checked for every row by date_formats.
            out.push(ReadRow { date: date(cell(c.date), format).ok_or_else(|| format!("Row {line} has no date."))?, cents: Cents(cents), label });
        }
        Ok(out)
    }
}

/// Reads a bank's CSV file and keeps its rows to sort into expenses. With
/// `preview=true`, returns what the columns give without saving.
#[utoipa::path(post, path = "/api/bank-files", params(PreviewQuery), request_body = NewBankFile, responses(
    (status = 201, description = "Added", body = BankFileResult), (status = 200, description = "Preview, not saved", body = BankFileResult), (status = 400, body = ErrorBody)))]
pub(crate) async fn add_bank_file(State(s): State<AppState>, Query(q): Query<PreviewQuery>, body: Result<Json<NewBankFile>, JsonRejection>) -> ApiResult<(StatusCode, Json<BankFileResult>)> {
    let Json(b) = body?;
    let sheet = read(&b.text).map_err(bad)?;
    let mut store = s.lock().unwrap();
    if let Some(a) = b.account_id
        && !store.accounts()?.iter().any(|x| x.id == a)
    {
        return Err(bad(format!("No account with id {a}.")));
    }
    let mut columns = match b.columns {
        Some(c) => c,
        // Guessed again if they were saved in an older form.
        None => store.bank_columns(&sheet.signature())?.and_then(|c| serde_json::from_str(&c).ok()).unwrap_or_else(|| sheet.guess()),
    };
    let date_formats = sheet.date_formats(columns.date);
    if !columns.date_format.as_ref().is_some_and(|f| date_formats.contains(f)) {
        columns.date_format = date_formats.first().cloned();
    }
    let (rows, problem) = match sheet.rows(&columns, &date_formats) {
        Ok(r) => (r, None),
        Err(e) => (vec![], Some(e)),
    };
    let mut res = BankFileResult {
        saved: false,
        id: None,
        file_columns: (0..sheet.width())
            .map(|i| FileColumn {
                name: sheet.header.as_ref().and_then(|h| h.get(i)).filter(|n| !n.is_empty()).cloned(),
                sample: sheet.cells(i).find(|c| !c.is_empty()).unwrap_or("").to_owned(),
            })
            .collect(),
        columns,
        date_formats,
        problem,
        count: rows.len(),
        from: rows.iter().map(|r| r.date).min(),
        to: rows.iter().map(|r| r.date).max(),
        rows: rows.clone(),
    };
    if q.preview {
        return Ok((StatusCode::OK, Json(res)));
    }
    if let Some(p) = res.problem {
        return Err(bad(p));
    }
    let rows: Vec<BankRow> = rows
        .into_iter()
        .map(|r| BankRow { id: 0, date: r.date, cents: r.cents, label: r.label, category_id: None, bill_id: None, note: None, account_id: b.account_id, one_off: false, skipped: false })
        .collect();
    let columns = serde_json::to_string(&res.columns).expect("columns serialize");
    res.id = Some(store.add_bank_file(&b.name, &sheet.signature(), &columns, &rows)?);
    res.saved = true;
    Ok((StatusCode::CREATED, Json(res)))
}

#[derive(Serialize, ToSchema)]
pub(crate) struct OpenBankFile {
    /// Its import's id, to undo it with.
    id: i64,
    name: String,
    /// Rows already saved as expenses.
    saved: i64,
    /// Rows not saved yet, in the file's order.
    rows: Vec<RowToSort>,
}

#[derive(Serialize, ToSchema)]
struct RowToSort {
    #[serde(flatten)]
    row: BankRow,
    /// What it looks like a repeat of, if anything.
    repeats: Option<Repeats>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case", tag = "kind")]
enum Repeats {
    /// The same row is in an earlier bank file.
    File,
    /// An expense of the same amount within three days.
    Expense { date: NaiveDate, category_id: i64, note: Option<String> },
    /// A recurring bill's expense of the same amount that month.
    Bill { bill_id: i64 },
}

fn repeats(row: &BankRow, seen: &HashSet<i64>, expenses: &[&Expense]) -> Option<Repeats> {
    if seen.contains(&row.id) {
        return Some(Repeats::File);
    }
    let same = || expenses.iter().filter(|e| e.cents == row.cents);
    if let Some(bill_id) = same().filter(|e| month(e.date) == month(row.date)).find_map(|e| e.bill_id) {
        return Some(Repeats::Bill { bill_id });
    }
    let e = same().filter(|e| (e.date - row.date).num_days().abs() <= 3).min_by_key(|e| (e.date - row.date).num_days().abs())?;
    Some(Repeats::Expense { date: e.date, category_id: e.category_id, note: e.note.clone() })
}

/// Bank files with rows still to sort, newest first.
#[utoipa::path(get, path = "/api/bank-files", responses((status = 200, body = Vec<OpenBankFile>)))]
pub(crate) async fn list_bank_files(State(s): State<AppState>) -> ApiResult<Json<Vec<OpenBankFile>>> {
    let store = s.lock().unwrap();
    let files = store.bank_files()?;
    if files.is_empty() {
        return Ok(Json(vec![]));
    }
    let expenses = store.expenses(None, None, None)?;
    let mut out = vec![];
    for f in files {
        let (seen, own) = (store.bank_rows_seen(f.id)?, store.bank_expenses(Some(f.id))?);
        let others: Vec<&Expense> = expenses.iter().filter(|e| !own.contains(&e.id)).collect();
        let rows = f.rows.into_iter().map(|row| RowToSort { repeats: repeats(&row, &seen, &others), row }).collect();
        out.push(OpenBankFile { id: f.id, name: f.name, saved: f.saved, rows });
    }
    Ok(Json(out))
}

/// What the user chose for a row. Anything left out is removed.
#[derive(Deserialize, ToSchema)]
pub(crate) struct RowChoice {
    id: i64,
    category_id: Option<i64>,
    /// The recurring bill it pays, instead of a category. The bill's category and note are used.
    bill_id: Option<i64>,
    note: Option<String>,
    account_id: Option<i64>,
    #[serde(default)]
    one_off: bool,
    #[serde(default)]
    skipped: bool,
}

/// Records what the user chose for rows of open bank files, all or none.
#[utoipa::path(put, path = "/api/bank-files/rows", request_body = Vec<RowChoice>, responses(
    (status = 204, description = "Recorded"), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn sort_bank_rows(State(s): State<AppState>, body: Result<Json<Vec<RowChoice>>, JsonRejection>) -> ApiResult<StatusCode> {
    let Json(b) = body?;
    let mut store = s.lock().unwrap();
    let (categories, accounts, bills) = (store.categories()?, store.accounts()?, store.bills()?);
    let mut rows = vec![];
    for r in b {
        if r.category_id.is_some() && r.bill_id.is_some() {
            return Err(bad("A row has a category or a bill, not both."));
        }
        if let Some(c) = r.category_id.filter(|id| !categories.iter().any(|c| c.id == *id)) {
            return Err(bad(format!("No category with id {c}.")));
        }
        if let Some(a) = r.account_id.filter(|id| !accounts.iter().any(|a| a.id == *id)) {
            return Err(bad(format!("No account with id {a}.")));
        }
        if let Some(b) = r.bill_id.filter(|id| !bills.iter().any(|b| b.id == *id)) {
            return Err(bad(format!("No bill with id {b}.")));
        }
        let note = r.note.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty());
        // The date, amount and label stay the file's.
        rows.push(BankRow { id: r.id, date: NaiveDate::MIN, cents: Cents(0), label: String::new(), category_id: r.category_id, bill_id: r.bill_id, note, account_id: r.account_id, one_off: r.one_off, skipped: r.skipped });
    }
    match store.sort_bank_rows(&rows)? {
        None => Ok(StatusCode::NO_CONTENT),
        Some(id) => Err(not_found(format!("No row to sort with id {id}."))),
    }
}

#[derive(Serialize, ToSchema)]
pub(crate) struct SavedRows {
    /// Rows saved as expenses.
    saved: usize,
    /// Rows still to sort. The file is finished when there are none.
    left: usize,
}

/// Saves a bank file's sorted rows as expenses. A row assigned to a bill
/// becomes, or confirms, that bill's expense for the month.
#[utoipa::path(post, path = "/api/bank-files/{id}/save", params(AsOf), responses(
    (status = 200, body = SavedRows), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn save_bank_file(State(s): State<AppState>, Path(id): Path<i64>, Query(q): Query<AsOf>) -> ApiResult<Json<SavedRows>> {
    let mut store = s.lock().unwrap();
    // First, so that a bill's expense for the month is there to confirm.
    store.fill_bills(q.today())?;
    let Some(file) = store.bank_files()?.into_iter().find(|f| f.id == id) else {
        return Err(not_found(format!("No open bank file with id {id}.")));
    };
    let saves = plan(&store, &file)?;
    let left = file.rows.iter().filter(|r| !r.skipped && !r.sorted()).count();
    store.save_bank_rows(id, &saves, left == 0)?;
    Ok(Json(SavedRows { saved: saves.len(), left }))
}

/// What each sorted row becomes.
fn plan(store: &Store, file: &BankFile) -> ApiResult<Vec<BankSave>> {
    let expenses = store.expenses(None, None, None)?;
    let bills = store.bills()?;
    let taken = store.bank_expenses(None)?;
    let mut paid: HashSet<(i64, i32)> = HashSet::new();
    let mut rows: Vec<&BankRow> = file.rows.iter().filter(|r| r.sorted()).collect();
    // Oldest first, so that a bill keeps its latest amount.
    rows.sort_by_key(|r| r.date);
    let mut out = vec![];
    for r in rows {
        let bill: Option<&Bill> = r.bill_id.and_then(|id| bills.iter().find(|b| b.id == id));
        let (category_id, note) = bill.map_or((r.category_id, r.note.clone()), |b| (Some(b.category_id), b.note.clone()));
        let entry = ExpenseEntry { date: r.date, cents: r.cents, category_id: category_id.unwrap_or_default(), note, account_id: r.account_id, one_off: r.one_off };
        let mut e = check_expense(store, 0, entry)?;
        e.label = Some(r.label.clone()).filter(|l| !l.is_empty());
        if let Some(b) = bill {
            // The bill's expense that month, or one entered by hand that the bill would take as its own.
            let theirs = expenses
                .iter()
                .find(|x| x.bill_id == Some(b.id) && month(x.date) == month(r.date))
                .or_else(|| expenses.iter().find(|x| x.bill_id.is_none() && b.matches(x, r.date)));
            if !paid.insert((b.id, month(r.date))) || theirs.is_some_and(|x| taken.contains(&x.id)) {
                let name = store.categories()?.into_iter().find(|c| c.id == b.category_id).map_or_else(String::new, |c| c.name);
                return Err(bad(format!("The {name} bill has more than one row in {}. Keep one, and give the other a category.", r.date.format("%B %Y"))));
            }
            match theirs {
                Some(x) => {
                    e.id = x.id;
                    e.account_id = e.account_id.or(x.account_id);
                    e.one_off |= x.one_off;
                }
                None => {
                    e.account_id = e.account_id.or(b.account_id);
                    // Before the bill is due that month: it takes the expense as its own then.
                    e.bill_id = (month(b.next) != month(r.date)).then_some(b.id);
                }
            }
        }
        out.push(BankSave { row_id: r.id, expense: e, bill_id: r.bill_id });
    }
    Ok(out)
}
