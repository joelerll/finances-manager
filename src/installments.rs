use super::*;

#[derive(Clone)]
pub(super) struct Installment {
    pub plan: u64,
    pub number: u64,
    pub term: u64,
    pub fee: i64,
    pub principal: i64,
    pub remaining: i64,
    pub paid_count: i64,
}

impl Installment {
    pub fn json(&self) -> String {
        format!(
            r#"{{"plan":{},"number":{},"term":{},"fee":{},"principal":{},"remaining":{},"paidCount":{}}}"#,
            self.plan,
            self.number,
            self.term,
            self.fee,
            self.principal,
            self.remaining,
            self.paid_count
        )
    }
}

pub(super) fn migrate(db: &sqlite::Db) -> Res<()> {
    db.query(
        "CREATE TABLE plans(
        id INTEGER PRIMARY KEY REFERENCES transactions(id),
        principal INTEGER NOT NULL CHECK(principal>0),
        fee INTEGER NOT NULL CHECK(fee>=0),
        term INTEGER NOT NULL CHECK(term IN (3,6,9,12))
    ) STRICT",
        &[],
    )?;
    db.query(
        "CREATE TABLE installments(
        tx INTEGER PRIMARY KEY REFERENCES transactions(id),
        plan INTEGER NOT NULL REFERENCES plans(id),
        number INTEGER NOT NULL CHECK(number BETWEEN 1 AND 12),
        UNIQUE(plan, number)
    ) STRICT",
        &[],
    )?;
    db.query("PRAGMA user_version=3", &[])?;
    Ok(())
}

impl Book {
    pub(super) fn load_installments(&mut self) -> Res<()> {
        let sql = "SELECT i.tx,p.id,i.number,p.term,p.fee,p.principal,
                 sum(t.amount*(1-t.paid)) OVER (PARTITION BY p.id),
                 sum(t.paid) OVER (PARTITION BY p.id)
                 FROM installments i JOIN plans p ON p.id=i.plan
                 JOIN transactions t ON t.id=i.tx";
        for f in self.db.query(sql, &[])? {
            let row = self
                .rows
                .get_mut(&id(&f[0])?)
                .ok_or("Cuota sin movimiento")?;
            row.installment = Some(Installment {
                plan: id(&f[1])?,
                number: id(&f[2])?,
                term: id(&f[3])?,
                fee: cents(&f[4])?,
                principal: cents(&f[5])?,
                remaining: cents(&f[6])?,
                paid_count: cents(&f[7])?,
            });
        }
        Ok(())
    }
    pub(super) fn regular(&self, key: u64) -> Res<&Row> {
        let r = self.rows.get(&key).ok_or("Movimiento inexistente")?;
        if r.installment.is_some() {
            return Err(
                "Esta cuota pertenece a un diferido. Cambia su estado o deshaz el diferido.".into(),
            );
        }
        Ok(r)
    }
    pub(super) fn defer(&mut self, key: u64, term: &str, fee: i64) -> Res<()> {
        let count: i64 = match term {
            "3" => 3,
            "6" => 6,
            "9" => 9,
            "12" => 12,
            _ => return Err("Plazo válido de 3, 6, 9 o 12 meses".into()),
        };
        let r = self.regular(key)?;
        if r.fixed.is_some() {
            return Err("Este gasto ya se repite cada mes".into());
        }
        let total = cents(&(r.amount + fee).to_string())?;
        if total < count {
            return Err("El total debe cubrir al menos un centavo por cuota".into());
        }
        let year = r.month[..4].parse::<i64>().map_err(|_| "Año inválido")?;
        let month = r.month[5..].parse::<i64>().map_err(|_| "Mes inválido")?;
        let day = r.date[8..].parse::<u8>().map_err(|_| "Día inválido")?;
        let plan = key.to_string();
        self.db.query(
            "INSERT INTO plans VALUES(?,?,?,?)",
            &[&plan, &r.amount.to_string(), &fee.to_string(), term],
        )?;
        for index in 0..count {
            let amount = (total / count + i64::from(index < total % count)).to_string();
            let tx = if index == 0 {
                // Reuse the original row and payment state. Never count the purchase twice.
                self.db.query(
                    "UPDATE transactions SET amount=? WHERE id=?",
                    &[&amount, &plan],
                )?;
                plan.clone()
            } else {
                let m = month - 1 + index;
                let period = format!("{:04}-{:02}", year + m / 12, m % 12 + 1);
                let date = match self.months.get(&period) {
                    Some(range) => range.charge_date(day)?,
                    None => format!("{period}-{:02}", day.min(days(&period)?)),
                };
                self.db.query(
                    "INSERT INTO months(month,income,budget) VALUES(?,0,0) ON CONFLICT DO NOTHING",
                    &[&period],
                )?;
                self.db.scalar("INSERT INTO transactions(month,date,name,category,amount,method,source,paid,notes)
                    SELECT ?,?,name,category,?,method,CASE WHEN source IN
                    (SELECT id FROM catalog WHERE kind IN ('account','card')) THEN source END,0,notes
                    FROM transactions WHERE id=? RETURNING id",&[&period,&date,&amount,&plan])?
            };
            self.db.query(
                "INSERT INTO installments VALUES(?,?,?)",
                &[&tx, &plan, &(index + 1).to_string()],
            )?;
        }
        self.reload()
    }
    pub(super) fn payment(&mut self, key: u64, paid: &str) -> Res<()> {
        if !matches!(paid, "0" | "1") {
            return Err("Estado de pago inválido".into());
        }
        self.db.scalar(
            "UPDATE transactions SET paid=? WHERE id=? RETURNING id",
            &[paid, &key.to_string()],
        )?;
        self.reload()
    }
    pub(super) fn undo_plan(&mut self, key: u64) -> Res<()> {
        let installment = self
            .rows
            .get(&key)
            .and_then(|r| r.installment.as_ref())
            .ok_or("Movimiento sin diferido")?;
        let plan = installment.plan.to_string();
        let rest = self.db.query(
            "SELECT tx,paid FROM installments JOIN transactions ON id=tx WHERE plan=? AND number>1",
            &[&plan],
        )?;
        if rest.iter().any(|f| f[1] == "1") {
            return Err(
                "Hay cuotas posteriores pagadas. Revisa sus estados antes de deshacer el diferido."
                    .into(),
            );
        }
        self.db
            .query("DELETE FROM installments WHERE plan=?", &[&plan])?;
        self.db.query("DELETE FROM plans WHERE id=?", &[&plan])?;
        for f in rest {
            self.db
                .query("DELETE FROM transactions WHERE id=?", &[&f[0]])?;
        }
        self.db.query(
            "UPDATE transactions SET amount=? WHERE id=?",
            &[&installment.principal.to_string(), &plan],
        )?;
        self.reload()
    }
}
