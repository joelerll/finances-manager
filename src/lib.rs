mod catalog;
mod fixed;
mod future;
mod holidays;
mod house;
pub use house::import_house;
mod installments;
#[cfg(any(test, target_os = "emscripten"))]
mod pages;
mod sqlite;
mod store;
pub use store::import;
use store::with_book;
mod cli;
mod http;
#[cfg(test)]
mod tests;
pub use cli::run;
pub use http::api;

use std::{collections::BTreeMap, fs, io, path::Path};

type Res<T> = Result<T, String>;
const TRANSACTIONS: &str = "transactions.tsv";
const MONTHS: &str = "months.tsv";

fn days(month: &str) -> Res<u8> {
    let invalid = "Mes inválido. Usa AAAA-MM";
    if month.len() != 7
        || !month.is_ascii()
        || month.as_bytes()[4] != b'-'
        || !month[..4].bytes().all(|b| b.is_ascii_digit())
    {
        return Err(invalid.into());
    }
    let y: u32 = month[..4].parse().map_err(|_| invalid)?;
    if y == 0 {
        return Err(invalid.into());
    }
    Ok(match &month[5..] {
        "01" | "03" | "05" | "07" | "08" | "10" | "12" => 31,
        "04" | "06" | "09" | "11" => 30,
        "02" if y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400)) => 29,
        "02" => 28,
        _ => return Err(invalid.into()),
    })
}

fn cents(value: &str) -> Res<i64> {
    let n = value
        .parse::<i64>()
        .map_err(|_| "Se requieren centavos enteros")?;
    if !(0..=9_007_199_254_740_991).contains(&n) {
        return Err("Importe fuera de rango".into());
    }
    Ok(n)
}
fn id(value: &str) -> Res<u64> {
    value
        .parse()
        .ok()
        .filter(|v| *v > 0)
        .ok_or_else(|| "ID inválido".into())
}
#[derive(Clone)]
struct Row {
    month: String,
    date: String,
    name: String,
    category: String,
    amount: i64,
    method: String,
    card: String,
    source: String,
    house: bool,
    paid: bool,
    notes: String,
    details: String,
    vat: Option<(i64, i64)>,
    fixed: Option<u64>,
    installment: Option<installments::Installment>,
}
fn validate_date(date: &str) -> Res<()> {
    if date.len() != 10
        || !date.is_ascii()
        || date.as_bytes()[7] != b'-'
        || !date[8..].bytes().all(|b| b.is_ascii_digit())
        || !(1..=days(&date[..7])?).contains(&date[8..].parse().unwrap_or(0))
    {
        return Err("Fecha inválida. Usa AAAA-MM-DD".into());
    }
    Ok(())
}

impl Row {
    // Rate is in hundredths of a percent. Round once to the nearest cent.
    fn apply_vat(&mut self, rate: i64) -> Res<()> {
        let base = self.amount;
        let tax = (i128::from(base) * i128::from(rate) + 5000) / 10000;
        self.amount = cents(&(i128::from(base) + tax).to_string())?;
        self.vat = Some((rate, base));
        Ok(())
    }

    fn parse(fields: &[&str]) -> Res<Self> {
        let &[month, date, name, category, amount, method, card, paid, notes] = fields else {
            return Err("Faltan o sobran campos".into());
        };
        days(month)?;
        validate_date(date)?;
        if fields.iter().any(|v| v.contains(char::is_control)) {
            return Err("Texto con caracteres de control".into());
        }
        if name.trim().is_empty() {
            return Err("Falta el nombre".into());
        }
        let amount = cents(amount)?;
        if amount == 0 {
            return Err("El importe debe ser positivo".into());
        }
        let paid = match paid {
            "1" => true,
            "0" => false,
            _ => return Err("Pago inválido. Usa 1 o 0".into()),
        };
        Ok(Self {
            month: month.into(),
            date: date.into(),
            name: name.into(),
            category: category.into(),
            amount,
            method: method.into(),
            card: card.into(),
            source: String::new(),
            house: false,
            paid,
            notes: notes.into(),
            details: "[]".into(),
            vat: None,
            fixed: None,
            installment: None,
        })
    }
}
#[derive(Default)]
struct Summary {
    income: i64,
    budget: i64,
    spent: i64,
    house: i64,
    pending: i64,
}
impl Summary {
    fn balance(&self) -> i64 {
        self.income - self.spent - self.house
    }
}
struct Period {
    income: i64,
    budget: i64,
    start: String,
    end: String,
}

impl Period {
    fn charge_date(&self, day: u8) -> Res<String> {
        for m in [&self.start[..7], &self.end[..7]] {
            let candidate = format!("{m}-{:02}", day.min(days(m)?));
            if self.contains(&candidate) {
                return Ok(candidate);
            }
        }
        Ok(self.end.clone())
    }

    fn contains(&self, date: &str) -> bool {
        self.start.as_str() <= date && date <= self.end.as_str()
    }
}

struct Book {
    db: sqlite::Db,
    months: BTreeMap<String, Period>,
    rows: BTreeMap<u64, Row>,
}

fn read(path: &Path) -> Res<String> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e.to_string()),
    }
}
impl Book {
    fn summary(&self) -> Res<BTreeMap<String, Summary>> {
        let mut totals = BTreeMap::new();
        for (m, period) in &self.months {
            totals.insert(
                m.clone(),
                Summary {
                    income: period.income,
                    budget: period.budget,
                    ..Summary::default()
                },
            );
        }
        for row in self.rows.values() {
            let s = totals.entry(row.month.clone()).or_default();
            let field = if !row.paid {
                &mut s.pending
            } else if row.house {
                &mut s.house
            } else {
                &mut s.spent
            };
            *field += row.amount;
            if s.spent + s.house + s.pending > 9_007_199_254_740_991 {
                return Err("Total mensual fuera de rango".into());
            }
        }
        Ok(totals)
    }
}
