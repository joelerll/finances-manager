use super::*;

pub(super) fn migrate(db: &sqlite::Db) -> Res<()> {
    db.query(
        "CREATE TABLE fixed_expenses (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        start TEXT NOT NULL, end TEXT CHECK(end IS NULL OR end>=start),
        name TEXT NOT NULL, amount INTEGER NOT NULL CHECK(amount>0),
        category INTEGER REFERENCES catalog(id), method INTEGER REFERENCES catalog(id),
        source INTEGER REFERENCES catalog(id), notes TEXT NOT NULL
    ) STRICT",
        &[],
    )?;
    db.query("ALTER TABLE transactions ADD COLUMN fixed_id INTEGER REFERENCES fixed_expenses(id) ON DELETE SET NULL",&[])?;
    db.query(
        "CREATE UNIQUE INDEX fixed_month ON transactions(fixed_id,month)",
        &[],
    )?;
    Ok(())
}

pub(super) fn migrate_charge_day(db: &sqlite::Db) -> Res<()> {
    db.query("ALTER TABLE fixed_expenses ADD COLUMN charge_day INTEGER NOT NULL DEFAULT 1 CHECK(charge_day BETWEEN 1 AND 31)",&[])?;
    db.query(
        "UPDATE fixed_expenses SET charge_day=substr(start,9,2)",
        &[],
    )?;
    Ok(())
}
pub(super) fn create_schedule(db: &sqlite::Db) -> Res<()> {
    db.query("DROP TRIGGER IF EXISTS fixed_new_month", &[])?;
    db.query("DROP VIEW IF EXISTS fixed_schedule", &[])?;
    // Keep the original day across short months, including leap years.
    db.query(
        "CREATE VIEW fixed_schedule AS
        WITH charges AS (
            SELECT f.*,m.month,m.first,m.last,
              min(printf('%s-%02d',substr(m.first,1,7),f.charge_day),
                  coalesce(date(m.first,'start of month','+1 month','-1 day'),m.last)) AS candidate
            FROM fixed_expenses f CROSS JOIN periods m
            WHERE m.last>=f.start AND (f.end IS NULL OR m.first<=f.end)
        )
        SELECT *,min(last,CASE WHEN candidate>=first THEN candidate
            ELSE printf('%s-%02d',substr(last,1,7),charge_day) END) AS due FROM charges",
        &[],
    )?;
    db.query(
        &format!(
            "CREATE TRIGGER fixed_new_month AFTER INSERT ON months BEGIN
        {GENERATE} AND month=NEW.month; END"
        ),
        &[],
    )?;
    Ok(())
}

const GENERATE: &str =
    "INSERT INTO transactions(fixed_id,month,date,name,amount,category,method,source,notes,paid,vat_rate,vat_base)
    SELECT id,month,due,name,amount,category,method,source,notes,0,vat_rate,vat_base FROM fixed_schedule
    WHERE due>=start AND (end IS NULL OR due<=end)";

impl Book {
    pub(super) fn repeat(
        &mut self,
        key: u64,
        end: &str,
        charge: &str,
        existing: bool,
    ) -> Res<String> {
        let row = self.regular(key)?;
        if row.fixed.is_some() {
            return Err("Este movimiento ya se repite".into());
        }
        let day = row.date[8..].parse::<u8>().map_err(|_| "Día inválido")?;
        let period = &self.months[&row.month];
        let start = if existing && !charge.is_empty() {
            period.start.clone()
        } else {
            period.charge_date(day)?
        };
        if !end.is_empty() {
            validate_date(end)?;
            if end < start.as_str() {
                return Err("El fin debe ser igual o posterior al inicio".into());
            }
        }
        let tx = key.to_string();
        let rule=self.db.scalar("INSERT INTO fixed_expenses(start,end,name,amount,category,method,source,notes,charge_day,vat_rate,vat_base)
            SELECT ?,nullif(?,''),name,amount,category,method,
            CASE WHEN source IN (SELECT id FROM catalog WHERE kind IN ('account','card')) THEN source END, notes,?,vat_rate,vat_base
            FROM transactions WHERE id=? RETURNING id",&[&start,end,&day.to_string(),&tx])?;
        self.db.query(
            "UPDATE transactions SET fixed_id=? WHERE id=?",
            &[&rule, &tx],
        )?;
        self.db.query(
            &format!("{GENERATE} AND id=? AND month>?"),
            &[&rule, &row.month],
        )?;
        if charge.is_empty() {
            self.reload()?;
        } else {
            self.charge_day(&rule, charge)?;
        }
        Ok(rule)
    }

    pub(super) fn charge_day(&mut self, rule: &str, day: &str) -> Res<()> {
        id(rule)?;
        let charge = day
            .parse::<u8>()
            .ok()
            .filter(|day| (1..=31).contains(day))
            .ok_or("El día de cobro debe estar entre 1 y 31")?;
        // Only boundary months can enter the schedule when the day changes.
        // Leave individual months deliberately removed by the user alone.
        let outside = self.db.query(
            "SELECT month FROM fixed_schedule WHERE id=? AND (due<start OR due>end)",
            &[rule],
        )?;
        self.db.scalar(
            "UPDATE fixed_expenses SET charge_day=? WHERE id=? RETURNING id",
            &[day, rule],
        )?;
        let bounds = self.db.query(
            "SELECT start,end,due FROM fixed_schedule
            WHERE id=? AND start BETWEEN first AND last AND end IS NOT NULL",
            &[rule],
        )?;
        if let Some(f) = bounds.first() {
            let first = if f[2] >= f[0] {
                f[2].clone()
            } else {
                let next = self
                    .db
                    .scalar("SELECT date(?,'start of month','+1 month')", &[&f[0]])?;
                let month = next.get(..7).ok_or("Mes fuera de rango")?;
                let day = charge.min(days(month)?);
                format!("{month}-{day:02}")
            };
            if first > f[1] {
                return Err("No hay ninguna fecha de cobro dentro del período".into());
            }
        }
        self.db.query("UPDATE transactions SET date=s.due FROM fixed_schedule s
            WHERE transactions.fixed_id=s.id AND transactions.month=s.month AND s.id=? AND transactions.paid=0",&[rule])?;
        self.db.query(
            "DELETE FROM transactions WHERE fixed_id=? AND paid=0 AND month IN
            (SELECT month FROM fixed_schedule WHERE id=? AND (due<start OR due>end))",
            &[rule, rule],
        )?;
        for m in outside {
            self.db.query(
                &format!(
                    "{GENERATE} AND id=? AND month=? AND NOT EXISTS
                (SELECT 1 FROM transactions WHERE fixed_id=? AND month=?)"
                ),
                &[rule, &m[0], rule, &m[0]],
            )?;
        }
        self.reload()
    }

    pub(super) fn stop_fixed(&mut self, rule: &str, month: &str) -> Res<()> {
        id(rule)?;
        days(month)?;
        self.db.query(
            "DELETE FROM transactions WHERE fixed_id=? AND paid=0 AND month>=?",
            &[rule, month],
        )?;
        self.db.scalar(
            "DELETE FROM fixed_expenses WHERE id=? RETURNING id",
            &[rule],
        )?;
        self.reload()
    }

    pub(super) fn fixed_list(&self) -> Res<Vec<Vec<String>>> {
        self.db.query(
            "SELECT f.id,f.name,f.amount,f.start,f.end,f.charge_day,coalesce(c.house,0)
             FROM fixed_expenses f LEFT JOIN catalog c ON c.id=f.category ORDER BY f.start,f.name,f.id",
            &[],
        )
    }
}
