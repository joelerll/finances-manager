use super::*;
use sqlite::Db;

pub(super) fn with_book(dir: &Path, op: impl FnOnce(&mut Book) -> Res<String>) -> Res<String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let db = Db::open(&dir.join("finanzas.sqlite3"))?;
    db.query("PRAGMA foreign_keys=ON", &[])?;
    // Errors drop the connection, rolling back the whole migration or edit.
    db.query("BEGIN IMMEDIATE", &[])?;
    let version: u32 = db
        .scalar("PRAGMA user_version", &[])?
        .parse()
        .map_err(|_| "Versión inválida")?;
    const SCHEMA_VERSION: u32 = 18;
    if version > SCHEMA_VERSION {
        return Err("Versión de base de datos no compatible".into());
    }
    if version == 0 {
        migrate(&db, dir)?
    }
    if version < 2 {
        db.query("ALTER TABLE catalog ADD COLUMN balance INTEGER
                CHECK(balance IS NULL OR (kind='account' AND balance BETWEEN 0 AND 9007199254740991))",&[])?;
    }
    if version < 3 {
        installments::migrate(&db)?
    }
    if version < 4 {
        db.query(
            "ALTER TABLE catalog ADD COLUMN logo TEXT CHECK(logo IS NULL OR kind='bank')",
            &[],
        )?;
    }
    if version < 5 {
        house::migrate(&db)?
    }
    if version < 6 {
        db.query(
            "CREATE TABLE card_statements (
            card INTEGER NOT NULL REFERENCES catalog(id),
            month TEXT NOT NULL REFERENCES months(month),
            amount INTEGER NOT NULL CHECK(amount BETWEEN 0 AND 9007199254740991),
            PRIMARY KEY(card,month)
        ) STRICT",
            &[],
        )?;
        db.query("PRAGMA user_version=6", &[])?;
    }
    if version < 7 {
        db.query(
            "CREATE TABLE card_due_payments (
            card INTEGER NOT NULL REFERENCES catalog(id),
            month TEXT NOT NULL REFERENCES months(month),
            paid INTEGER NOT NULL CHECK(paid IN (0,1)),
            paid_on TEXT NOT NULL DEFAULT '',
            PRIMARY KEY(card,month)
        ) STRICT",
            &[],
        )?;
    }
    if version < 8 {
        db.query(
            "ALTER TABLE card_due_payments ADD COLUMN due_date TEXT NOT NULL DEFAULT ''",
            &[],
        )?;
    }
    if version < 10 {
        if version == 9 {
            db.query(
                "ALTER TABLE catalog RENAME COLUMN due_day TO bank_due_day",
                &[],
            )?;
        }
        db.query(
            "ALTER TABLE catalog ADD COLUMN due_day INTEGER
            CHECK(due_day IS NULL OR (kind='card' AND due_day BETWEEN 1 AND 31))",
            &[],
        )?;
        if version == 9 {
            db.query(
                "UPDATE catalog AS card SET due_day=(
                SELECT bank_due_day FROM catalog WHERE id=card.bank
            ) WHERE card.kind='card'",
                &[],
            )?;
            db.query("ALTER TABLE catalog DROP COLUMN bank_due_day", &[])?;
        }
    }
    if version < 11 {
        db.query(
            "CREATE TABLE holidays (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL, description TEXT NOT NULL,
            start_date TEXT NOT NULL, end_date TEXT NOT NULL CHECK(end_date>=start_date)
        ) STRICT",
            &[],
        )?;
    }
    if version < 12 {
        fixed::migrate(&db)?;
    }
    if version < 13 {
        fixed::migrate_charge_day(&db)?;
    }
    if version < 14 {
        db.query("CREATE TABLE settings (id INTEGER PRIMARY KEY CHECK(id=1), vat_rate INTEGER NOT NULL CHECK(vat_rate BETWEEN 0 AND 10000)) STRICT", &[])?;
        db.query("INSERT INTO settings VALUES(1,1500)", &[])?;
        for table in ["transactions", "fixed_expenses"] {
            db.query(&format!("ALTER TABLE {table} ADD COLUMN vat_rate INTEGER CHECK(vat_rate BETWEEN 0 AND 10000)"),&[])?;
            db.query(
                &format!("ALTER TABLE {table} ADD COLUMN vat_base INTEGER CHECK(vat_base>0)"),
                &[],
            )?;
        }
    }
    if version < 15 {
        db.query("ALTER TABLE months ADD COLUMN start_date TEXT", &[])?;
        db.query("ALTER TABLE months ADD COLUMN end_date TEXT", &[])?;
        db.query(
            "CREATE VIEW periods AS SELECT month,income,budget,
            coalesce(start_date,month||'-01') AS first,
            coalesce(end_date,date(month||'-01','+1 month','-1 day'),'9999-12-31') AS last
            FROM months",
            &[],
        )?;
        fixed::create_schedule(&db)?;
    }
    if version < 16 {
        future::migrate(&db)?;
    }
    if version < 17 {
        for table in ["projections", "transactions"] {
            db.query(&format!("ALTER TABLE {table} ADD COLUMN details TEXT NOT NULL DEFAULT '[]' CHECK(json_valid(details))"),&[])?;
        }
    }
    if version < 18 {
        db.query("ALTER TABLE projections ADD COLUMN planned_date TEXT", &[])?;
        db.query(&format!("PRAGMA user_version={SCHEMA_VERSION}"), &[])?;
    }
    let mut book = Book {
        db,
        months: BTreeMap::new(),
        rows: BTreeMap::new(),
    };
    book.reload()?;
    let result = op(&mut book)?;
    book.summary()?;
    book.db.query("COMMIT", &[])?;
    Ok(result)
}
fn migrate(db: &Db, dir: &Path) -> Res<()> {
    for sql in include_str!("schema.sql")
        .split(';')
        .filter(|s| !s.trim().is_empty())
    {
        db.query(sql, &[])?;
    }
    import_rows(db, dir)?;
    Ok(())
}
fn import_rows(db: &Db, dir: &Path) -> Res<()> {
    for line in read(&dir.join(MONTHS))?.lines() {
        let f = line.split('\t').collect::<Vec<_>>();
        let &[m, income, budget] = f.as_slice() else {
            return Err("Mes incompleto".into());
        };
        days(m)?;
        cents(income)?;
        cents(budget)?;
        db.query(
            "INSERT INTO months(month,income,budget) VALUES(?,?,?)",
            &[m, income, budget],
        )?;
    }
    for line in read(&dir.join(TRANSACTIONS))?.lines() {
        let (key, rest) = line.split_once('\t').ok_or("Falta ID")?;
        let row = Row::parse(&rest.split('\t').collect::<Vec<_>>())?;
        write_row(db, Some(id(key)?), &row, true)?;
    }
    Ok(())
}
pub fn import(dir: &Path, staging: &Path) -> Res<String> {
    with_book(dir, |book| {
        if !book.months.is_empty() || book.db.scalar("SELECT count(*) FROM catalog", &[])? != "0" {
            return Err("Ya hay datos en SQLite. Usa otro FINANZAS_DIR para importar.".into());
        }
        import_rows(&book.db, staging)?;
        book.read_house(staging)?;
        book.reload()?;
        Ok(format!(
            "SQLite actualizado con {} meses y {} movimientos.",
            book.months.len(),
            book.rows.len()
        ))
    })
}
pub(super) fn ensure(db: &Db, kind: &str, name: &str, bank: &str) -> Res<String> {
    let name = name.trim();
    if name.is_empty() {
        return Ok(String::new());
    }
    let house = if kind == "category" && name.eq_ignore_ascii_case("Casa") {
        "1"
    } else {
        "0"
    };
    db.query("INSERT INTO catalog(kind,name,bank,house) VALUES(?,?,nullif(?,''),?) ON CONFLICT DO NOTHING",&[kind,name,bank,house])?;
    db.scalar(
        "SELECT id FROM catalog WHERE kind=? AND name=? AND bank IS nullif(?,'')",
        &[kind, name, bank],
    )
}
fn write_row(db: &Db, key: Option<u64>, row: &Row, legacy: bool) -> Res<u64> {
    let category = ensure(db, "category", &row.category, "")?;
    let method = ensure(db, "method", &row.method, "")?;
    let source = if !legacy && row.card.starts_with('#') {
        db.scalar(
            "SELECT id FROM catalog WHERE id=? AND kind IN ('account','card')",
            &[&row.card[1..]],
        )
        .map_err(|_| "Selecciona una cuenta de ahorros o tarjeta válida")?
    } else if row.card.trim().is_empty() {
        String::new()
    } else {
        let is_card = row.method.trim().eq_ignore_ascii_case("Tarjeta");
        let kind = if is_card {
            "card"
        } else if legacy {
            "bank"
        } else {
            "account"
        };
        let existing = db.query(
            "SELECT id FROM catalog WHERE name=? AND kind=?",
            &[&row.card, kind],
        )?;
        match existing.as_slice() {
            [one] => one[0].clone(),
            [] if kind == "account" => {
                return Err("Cuenta de ahorros inexistente. Usa #ID del catálogo".into())
            }
            [] => {
                let bank = ensure(db, "bank", &row.card, "")?;
                if is_card {
                    ensure(db, "card", &row.card, &bank)?
                } else {
                    bank
                }
            }
            _ => return Err("Nombre ambiguo. Usa #ID del catálogo".into()),
        }
    };
    db.query(
        "INSERT INTO months(month,income,budget) VALUES(?,0,0) ON CONFLICT DO NOTHING",
        &[&row.month],
    )?;
    let sql = if key.is_some() && !legacy {
        "UPDATE transactions SET month=?,date=?,name=?,category=nullif(?,''),amount=?,method=nullif(?,''),source=CASE WHEN ?7='' AND source IN (SELECT id FROM catalog WHERE kind='bank') THEN source ELSE nullif(?7,'') END,paid=?,notes=? WHERE id=? RETURNING id"
    } else {
        "INSERT INTO transactions(month,date,name,category,amount,method,source,paid,notes,id) VALUES(?,?,?,nullif(?,''),?,nullif(?,''),nullif(?,''),?,?,nullif(?,'')) RETURNING id"
    };
    let saved = db.scalar(
        sql,
        &[
            &row.month,
            &row.date,
            &row.name,
            &category,
            &row.amount.to_string(),
            &method,
            &source,
            if row.paid { "1" } else { "0" },
            &row.notes,
            &key.map(|k| k.to_string()).unwrap_or_default(),
        ],
    )?;
    if let Some((rate, base)) = row.vat {
        db.query(
            "UPDATE transactions SET vat_rate=?,vat_base=? WHERE id=?",
            &[&rate.to_string(), &base.to_string(), &saved],
        )?;
    } else if key.is_some() && !legacy {
        db.query(
            "UPDATE transactions SET vat_rate=NULL,vat_base=NULL WHERE id=?",
            &[&saved],
        )?;
    }
    id(&saved)
}
impl Book {
    pub(super) fn vat_rate(&self) -> Res<i64> {
        cents(
            &self
                .db
                .scalar("SELECT vat_rate FROM settings WHERE id=1", &[])?,
        )
    }
    pub(super) fn set_vat_rate(&self, rate: i64) -> Res<()> {
        if !(0..=10000).contains(&rate) {
            return Err("El IVA debe estar entre 0 y 100 %".into());
        }
        self.db.query(
            "UPDATE settings SET vat_rate=? WHERE id=1",
            &[&rate.to_string()],
        )?;
        Ok(())
    }
    pub(super) fn reload(&mut self) -> Res<()> {
        self.months.clear();
        self.rows.clear();
        for f in self
            .db
            .query("SELECT month,income,budget,first,last FROM periods", &[])?
        {
            days(&f[0])?;
            validate_date(&f[3])?;
            validate_date(&f[4])?;
            self.months.insert(
                f[0].clone(),
                Period {
                    income: cents(&f[1])?,
                    budget: cents(&f[2])?,
                    start: f[3].clone(),
                    end: f[4].clone(),
                },
            );
        }
        // Bank-only references from the original workbook are historical metadata.
        // Never offer them as funding sources or carry them into a copied month.
        let sql="SELECT t.id,t.month,t.date,t.name,c.name,t.amount,m.name,s.name,t.paid,t.notes,CASE WHEN s.kind IN ('account','card') THEN s.id END,c.house,t.fixed_id,t.vat_rate,t.vat_base,json(t.details)
 FROM transactions t LEFT JOIN catalog c ON c.id=t.category LEFT JOIN catalog m ON m.id=t.method LEFT JOIN catalog s ON s.id=t.source";
        for f in self.db.query(sql, &[])? {
            let mut r = Row::parse(&f[1..10].iter().map(String::as_str).collect::<Vec<_>>())?;
            r.source = f[10].clone();
            r.details = f[15].clone();
            r.house = f[11] == "1";
            if !f[12].is_empty() {
                r.fixed = Some(id(&f[12])?);
            }
            if !f[13].is_empty() {
                r.vat = Some((cents(&f[13])?, cents(&f[14])?));
            }
            self.rows.insert(id(&f[0])?, r);
        }
        self.load_installments()
    }
    pub(super) fn month(
        &mut self,
        m: &str,
        income: i64,
        budget: i64,
        range: Option<(&str, &str)>,
    ) -> Res<()> {
        let first = format!("{m}-01");
        let last = format!("{m}-{:02}", days(m)?);
        let old = self.months.get(m);
        let original = old
            .map(|p| (p.start.as_str(), p.end.as_str()))
            .unwrap_or((&first, &last));
        let (start, end) = range.unwrap_or(original);
        validate_date(start)?;
        validate_date(end)?;
        if start > end {
            return Err("La fecha de inicio debe ser anterior o igual a la fecha de fin".into());
        }
        let changed = (start, end) != original;
        let calendar = start == first && end == last;
        if changed || (old.is_none() && range.is_some()) {
            let conflicts = self.db.query(
                "SELECT month FROM months WHERE month<>? AND start_date<=? AND end_date>=? LIMIT 1",
                &[m, end, start],
            )?;
            if let Some(other) = conflicts.first() {
                return Err(format!("El rango se cruza con el mes {}", other[0]));
            }
        }
        let (a, b) = if calendar { ("", "") } else { (start, end) };
        self.db.query(
            "INSERT INTO months(month,income,budget,start_date,end_date)
            VALUES(?,?,?,nullif(?,''),nullif(?,''))
            ON CONFLICT(month) DO UPDATE SET income=excluded.income,budget=excluded.budget,
            start_date=excluded.start_date,end_date=excluded.end_date",
            &[m, &income.to_string(), &budget.to_string(), a, b],
        )?;
        if changed {
            // Only take ordinary transactions from their original calendar month.
            self.db.query(
                "UPDATE transactions SET month=? WHERE month<>? AND month=substr(date,1,7)
                 AND date BETWEEN ? AND ? AND fixed_id IS NULL AND id NOT IN (SELECT tx FROM installments)",
                &[m,m,start,end],
            )?;
            if let Some(old) = old {
                self.db.query(
                    "UPDATE transactions SET month=substr(date,1,7)
                     WHERE month=? AND date BETWEEN ? AND ? AND date NOT BETWEEN ? AND ?
                     AND fixed_id IS NULL AND id NOT IN (SELECT tx FROM installments)
                     AND EXISTS(SELECT 1 FROM periods p WHERE p.month=substr(transactions.date,1,7)
                         AND transactions.date BETWEEN p.first AND p.last)",
                    &[m, &old.start, &old.end, start, end],
                )?;
                self.db.query(
                    "UPDATE transactions SET date=s.due FROM fixed_schedule s
                     WHERE transactions.month=? AND transactions.month=s.month AND transactions.fixed_id=s.id
                     AND transactions.paid=0 AND s.due>=s.start AND (s.end IS NULL OR s.due<=s.end)",
                    &[m],
                )?;
                let period = Period {
                    start: start.into(),
                    end: end.into(),
                    income,
                    budget,
                };
                for (key, row) in &self.rows {
                    if row.month != m || row.paid {
                        continue;
                    }
                    if let Some(i) = &row.installment {
                        if i.number > 1 {
                            let day = self.rows[&i.plan].date[8..]
                                .parse()
                                .map_err(|_| "Día inválido")?;
                            self.db.query(
                                "UPDATE transactions SET date=? WHERE id=?",
                                &[&period.charge_date(day)?, &key.to_string()],
                            )?;
                        }
                    }
                }
            }
        }
        self.reload()
    }
    pub(super) fn save(&mut self, key: Option<u64>, row: Row) -> Res<u64> {
        if let Some(k) = key {
            let old = self.regular(k)?;
            if old.fixed.is_some() && old.month != row.month {
                return Err("Un gasto fijo no puede cambiar de mes contable".into());
            }
        }
        let k = write_row(&self.db, key, &row, false)?;
        self.reload()?;
        Ok(k)
    }
    pub(super) fn classify_installment(
        &mut self,
        key: u64,
        category: &str,
        method: &str,
    ) -> Res<()> {
        if !self
            .rows
            .get(&key)
            .is_some_and(|row| row.installment.is_some())
        {
            return Err("Cuota inexistente".into());
        }
        if category.contains(char::is_control) || method.contains(char::is_control) {
            return Err("Nombre inválido".into());
        }
        let category = ensure(&self.db, "category", category, "")?;
        let method = ensure(&self.db, "method", method, "")?;
        self.db.query(
            "UPDATE transactions SET category=nullif(?,''), method=nullif(?,'') WHERE id=?",
            &[&category, &method, &key.to_string()],
        )?;
        Ok(())
    }
    pub(super) fn delete(&mut self, key: u64) -> Res<()> {
        self.regular(key)?;
        self.db.scalar(
            "DELETE FROM transactions WHERE id=? RETURNING id",
            &[&key.to_string()],
        )?;
        self.reload()
    }
    pub(super) fn copy_row(&self, row: &mut Row) -> Res<()> {
        row.card = if row.source.is_empty() {
            String::new()
        } else {
            format!("#{}", row.source)
        };
        write_row(&self.db, None, row, false)?;
        Ok(())
    }
}
