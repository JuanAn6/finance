use std::collections::HashMap;

use encoding_rs::{Encoding, WINDOWS_1252};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::ImportPolicy;

const HEADER_SEARCH_ROWS: usize = 30;
const SAMPLE_ROWS: usize = 50;
const MAX_DESCRIPTION: usize = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Delimiter {
    Semicolon,
    Comma,
    Tab,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DateOrder {
    DayMonthYear,
    YearMonthDay,
    MonthDayYear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DecimalSeparator {
    Comma,
    Dot,
}

/// How to read a bank's CSV. Rows and columns count from zero.
#[laravel::input]
#[validate(authorize(ImportPolicy::manage, route))]
#[derive(Clone, Debug, PartialEq, Serialize, db::Json)]
pub struct CsvFormat {
    pub delimiter: Delimiter,
    pub header_row: Option<usize>,
    pub date: Option<usize>,
    pub description: Option<usize>,
    pub amount: Option<usize>,
    pub debit: Option<usize>,
    pub credit: Option<usize>,
    pub balance: Option<usize>,
    pub date_order: DateOrder,
    pub decimal_separator: DecimalSeparator,
}

/// The format of an account's last import, reused when a new file has the same titles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct SavedFormat {
    pub titles: Vec<String>,
    pub format: CsvFormat,
}

#[derive(Clone, Debug, Serialize)]
pub struct Row {
    pub line: usize,
    pub cells: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Movement {
    pub booked_on: Date,
    pub description: String,
    pub amount: Decimal,
    pub balance: Option<Decimal>,
    /// Tells apart identical movements on the same day, counting from one.
    pub occurrence: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RowError {
    pub line: usize,
    pub message: String,
}

pub fn decode(bytes: &[u8]) -> Result<String, &'static str> {
    const XLSX: &[u8] = b"PK\x03\x04";
    const XLS: &[u8] = b"\xD0\xCF\x11\xE0";

    if bytes.starts_with(XLSX) || bytes.starts_with(XLS) {
        return Err("Es un fichero de Excel. Ábrelo y guárdalo como CSV.");
    }

    let text = match (Encoding::for_bom(bytes), std::str::from_utf8(bytes)) {
        (Some((encoding, _)), _) => encoding.decode(bytes).0.into_owned(),
        (None, Ok(text)) => text.to_owned(),
        (None, Err(_)) => WINDOWS_1252.decode(bytes).0.into_owned(),
    };

    let text = text.replace("\r\n", "\n").replace('\r', "\n");

    if text.trim().is_empty() {
        Err("El fichero está vacío.")
    } else if text.trim_start().starts_with('<') {
        Err("Es una página web o un Excel antiguo. Ábrelo y guárdalo como CSV.")
    } else if text.contains('\0') {
        Err("El fichero no es un CSV.")
    } else {
        Ok(text)
    }
}

pub fn rows(text: &str, delimiter: Delimiter) -> Vec<Row> {
    let delimiter = match delimiter {
        Delimiter::Semicolon => b';',
        Delimiter::Comma => b',',
        Delimiter::Tab => b'\t',
    };

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(false)
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(text.as_bytes());
    let mut rows = Vec::new();
    let (mut line, mut counted) = (1, 0);

    for record in reader.records().flatten() {
        // The reader places a record before the blank lines that precede it...
        let position = record.position().map_or(counted, |position| position.byte() as usize);
        let blank = text[position..].bytes().take_while(|byte| *byte == b'\n').count();

        line += text[counted..position + blank].matches('\n').count();
        counted = position + blank;

        if record.iter().any(|cell| !cell.is_empty()) {
            rows.push(Row {
                line,
                cells: record.iter().map(str::to_owned).collect(),
            });
        }
    }

    rows
}

pub fn detect(text: &str, saved: Option<&SavedFormat>) -> CsvFormat {
    if let Some(format) = saved.and_then(|saved| reuse(text, saved)) {
        return format;
    }

    let delimiter = detect_delimiter(text);
    let rows = rows(text, delimiter);
    let mut format = CsvFormat {
        delimiter,
        header_row: None,
        date: None,
        description: None,
        amount: None,
        debit: None,
        credit: None,
        balance: None,
        date_order: DateOrder::DayMonthYear,
        decimal_separator: DecimalSeparator::Comma,
    };

    for (index, row) in rows.iter().take(HEADER_SEARCH_ROWS).enumerate() {
        let titles: Vec<String> = row.cells.iter().map(|cell| normalize(cell)).collect();
        let date = find_title(
            &titles,
            &[
                "fecha operacion",
                "fecha de operacion",
                "fecha contable",
                "fecha",
                "data",
                "date",
            ],
        );
        let description = find_title(
            &titles,
            &[
                "concepto",
                "concepte",
                "descripcion",
                "movimiento",
                "detalle",
                "description",
            ],
        );
        let amount = find_title(&titles, &["importe", "import", "cantidad", "amount"]);
        let debit = find_title(&titles, &["cargo", "debe", "gasto", "debit"]);
        let credit = find_title(&titles, &["abono", "haber", "ingreso", "credit"]);

        if date.is_some() && description.is_some() && (amount.is_some() || debit.is_some() || credit.is_some()) {
            format.header_row = Some(index);
            format.date = date;
            format.description = description;
            format.amount = amount;
            format.debit = debit.filter(|_| amount.is_none());
            format.credit = credit.filter(|_| amount.is_none());
            format.balance = find_title(&titles, &["saldo", "balance"]);

            break;
        }
    }

    detect_values(&rows, &mut format);

    format
}

/// What the user still has to choose before the file can be read.
pub fn missing(format: &CsvFormat) -> Option<&'static str> {
    if format.date.is_none() {
        Some("Elige la columna de la fecha.")
    } else if format.description.is_none() {
        Some("Elige la columna del concepto.")
    } else if format.amount.is_none() && format.debit.is_none() && format.credit.is_none() {
        Some("Elige la columna del importe, o las de cargo y abono.")
    } else {
        None
    }
}

pub fn parse(rows: &[Row], format: &CsvFormat) -> (Vec<Movement>, Vec<RowError>) {
    let mut movements = Vec::new();
    let mut errors = Vec::new();
    let mut seen: HashMap<(Date, Decimal, String), i32> = HashMap::new();

    for row in body(rows, format) {
        match parse_row(row, format) {
            Ok(mut movement) => {
                let key = (
                    movement.booked_on,
                    movement.amount.clone(),
                    movement.description.clone(),
                );
                let occurrence = seen.entry(key).or_default();

                *occurrence += 1;
                movement.occurrence = *occurrence;
                movements.push(movement);
            }
            Err(message) => errors.push(RowError {
                line: row.line,
                message,
            }),
        }
    }

    (movements, errors)
}

pub fn titles(rows: &[Row], format: &CsvFormat) -> Vec<String> {
    format
        .header_row
        .and_then(|index| rows.get(index))
        .map(|row| row.cells.clone())
        .unwrap_or_default()
}

fn reuse(text: &str, saved: &SavedFormat) -> Option<CsvFormat> {
    if saved.titles.is_empty() {
        return None;
    }

    let header_row = rows(text, saved.format.delimiter)
        .iter()
        .take(HEADER_SEARCH_ROWS)
        .position(|row| row.cells == saved.titles)?;

    Some(CsvFormat {
        header_row: Some(header_row),
        ..saved.format.clone()
    })
}

/// Picks the delimiter that splits the most rows into the same number of columns.
fn detect_delimiter(text: &str) -> Delimiter {
    let score = |delimiter: &Delimiter| {
        let mut widths: HashMap<usize, usize> = HashMap::new();

        for row in rows(text, *delimiter).iter().take(SAMPLE_ROWS) {
            *widths.entry(row.cells.len()).or_default() += 1;
        }

        widths
            .into_iter()
            .filter(|(width, _)| *width > 1)
            .map(|(width, count)| width * count)
            .max()
    };

    [Delimiter::Tab, Delimiter::Comma, Delimiter::Semicolon]
        .into_iter()
        .max_by_key(score)
        .unwrap_or(Delimiter::Semicolon)
}

fn detect_values(rows: &[Row], format: &mut CsvFormat) {
    let cells = |column: Option<usize>| -> Vec<&str> {
        column.map_or_else(Vec::new, |column| {
            body(rows, format)
                .iter()
                .take(SAMPLE_ROWS)
                .filter_map(|row| row.cells.get(column))
                .map(String::as_str)
                .filter(|cell| !cell.is_empty())
                .collect()
        })
    };

    let dates = cells(format.date);
    let amounts = cells(format.amount.or(format.debit).or(format.credit));

    let most_dates = [
        DateOrder::MonthDayYear,
        DateOrder::YearMonthDay,
        DateOrder::DayMonthYear,
    ]
    .into_iter()
    .max_by_key(|order| dates.iter().filter(|cell| parse_date(cell, *order).is_some()).count());
    let most_amounts = [DecimalSeparator::Dot, DecimalSeparator::Comma]
        .into_iter()
        .max_by_key(|separator| {
            amounts
                .iter()
                .filter(|cell| parse_amount(cell, *separator).is_some())
                .count()
        });

    format.date_order = most_dates.unwrap_or(DateOrder::DayMonthYear);
    format.decimal_separator = most_amounts.unwrap_or(DecimalSeparator::Comma);
}

fn body<'a>(rows: &'a [Row], format: &CsvFormat) -> &'a [Row] {
    let start = format.header_row.map_or(0, |index| index.saturating_add(1));

    rows.get(start..).unwrap_or_default()
}

fn parse_row(row: &Row, format: &CsvFormat) -> Result<Movement, String> {
    let cell = |column: Option<usize>| {
        column
            .and_then(|column| row.cells.get(column))
            .map_or("", String::as_str)
    };

    // A stray quote makes the CSV reader swallow the lines that follow...
    if row.cells.iter().any(|cell| cell.contains('\n')) {
        return Err("Ocupa varias líneas. Revisa las comillas del fichero.".into());
    }

    let date = cell(format.date);
    let booked_on = parse_date(date, format.date_order).ok_or_else(|| format!("La fecha «{date}» no es válida."))?;

    let description: String = cell(format.description)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_DESCRIPTION)
        .collect();

    if description.is_empty() {
        return Err("No tiene concepto.".into());
    }

    let number = |column: Option<usize>, name: &str| -> Result<Option<Decimal>, String> {
        match cell(column) {
            "" => Ok(None),
            text => parse_amount(text, format.decimal_separator)
                .map(Some)
                .ok_or_else(|| format!("El {name} «{text}» no es válido.")),
        }
    };

    let amount = if format.amount.is_some() {
        number(format.amount, "importe")?
    } else {
        match (number(format.debit, "cargo")?, number(format.credit, "abono")?) {
            (None, None) => None,
            (debit, credit) => Some(
                credit.map_or_else(Decimal::default, |credit| credit.abs())
                    - debit.map_or_else(Decimal::default, |debit| debit.abs()),
            ),
        }
    };

    Ok(Movement {
        booked_on,
        description,
        amount: amount.ok_or("No tiene importe.")?.with_scale(2),
        balance: number(format.balance, "saldo")?.map(|balance| balance.with_scale(2)),
        occurrence: 1,
    })
}

fn parse_date(text: &str, order: DateOrder) -> Option<Date> {
    let date = text.split([' ', 'T']).next()?;
    let parts: Vec<&str> = date.split(['/', '-', '.']).collect();
    let [first, second, third] = parts[..] else {
        return None;
    };

    let (year, month, day) = match order {
        DateOrder::DayMonthYear => (third, second, first),
        DateOrder::YearMonthDay => (first, second, third),
        DateOrder::MonthDayYear => (third, first, second),
    };

    let year = match year.len() {
        4 => year.parse().ok()?,
        2 => 2000 + year.parse::<i16>().ok()?,
        _ => return None,
    };

    Date::new(year, month.parse().ok()?, day.parse().ok()?).ok()
}

/// Rejects anything ambiguous: `12.50` with a decimal comma would otherwise become 1250.
fn parse_amount(text: &str, separator: DecimalSeparator) -> Option<Decimal> {
    let (decimal, thousands) = match separator {
        DecimalSeparator::Comma => (',', '.'),
        DecimalSeparator::Dot => ('.', ','),
    };

    let text: String = text
        .to_uppercase()
        .replace("EUR", "")
        .replace('€', "")
        .replace('\u{2212}', "-")
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();

    let (negative, digits) = if let Some(digits) = text.strip_prefix('-').or_else(|| text.strip_suffix('-')) {
        (true, digits)
    } else if let Some(digits) = text.strip_prefix('(').and_then(|digits| digits.strip_suffix(')')) {
        (true, digits)
    } else {
        (false, text.strip_prefix('+').unwrap_or(&text))
    };

    let (whole, cents) = digits.split_once(decimal).unwrap_or((digits, "0"));
    let groups: Vec<&str> = whole.split(thousands).collect();
    let grouped =
        groups.len() == 1 || (matches!(groups[0].len(), 1..=3) && groups[1..].iter().all(|group| group.len() == 3));
    let whole = groups.concat();

    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());

    if !grouped || !is_number(&whole) || !is_number(cents) || whole.len() > 12 || cents.len() > 2 {
        return None;
    }

    let amount: Decimal = format!("{whole}.{cents}").parse().ok()?;

    Some(if negative { -amount } else { amount })
}

fn find_title(titles: &[String], names: &[&str]) -> Option<usize> {
    names
        .iter()
        .find_map(|name| titles.iter().position(|title| title == name))
        .or_else(|| {
            names
                .iter()
                .find_map(|name| titles.iter().position(|title| title.starts_with(name)))
        })
}

fn normalize(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .map(|character| match character {
            'á' | 'à' => 'a',
            'é' | 'è' => 'e',
            'í' | 'ï' => 'i',
            'ó' | 'ò' => 'o',
            'ú' | 'ü' => 'u',
            other => other,
        })
        .collect()
}
