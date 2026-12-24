use super::*;

pub(super) fn valid_link_target(target: &str) -> bool {
    let host = target.split(['/', '?', '#']).next().unwrap_or_default();
    !host.is_empty()
        && !host.starts_with(':')
        && !host.contains('@')
        && !target.contains('\\')
        && !target.chars().any(|c| c.is_whitespace() || c.is_control())
}

const ITEMS: &str =
    "SELECT c.id,c.kind,c.name,c.bank,b.name,c.max_credit,c.cutoff,c.house,c.balance,c.logo,c.due_day
 FROM catalog c LEFT JOIN catalog b ON b.id=c.bank ORDER BY c.kind,c.name,c.id";
impl Book {
    pub(super) fn catalog_save(
        &mut self,
        kind: &str,
        key: &str,
        name: &str,
        bank: &str,
        limit: &str,
        cutoff: &str,
    ) -> Res<String> {
        let name = name.trim();
        if name.is_empty() || name.contains(char::is_control) {
            return Err("Nombre inválido".into());
        }
        if !key.is_empty() {
            id(key)?;
        }
        if matches!(kind, "account" | "card") {
            self.db
                .scalar("SELECT id FROM catalog WHERE id=? AND kind='bank'", &[bank])
                .map_err(|_| "Selecciona un banco válido")?;
        } else if !bank.is_empty() {
            return Err("Banco inesperado".into());
        }
        if kind == "card" {
            if cents(limit)? == 0 {
                return Err("El cupo debe ser positivo".into());
            }
            if !(1..=31).contains(&cutoff.parse::<u8>().unwrap_or_default()) {
                return Err("El día de corte debe estar entre 1 y 31".into());
            }
        } else if !limit.is_empty() || !cutoff.is_empty() {
            return Err("Solo las tarjetas admiten cupo y corte".into());
        }
        let house = if kind == "category" && name.eq_ignore_ascii_case("Casa") {
            "1"
        } else {
            "0"
        };
        let result = if key.is_empty() {
            self.db.scalar("INSERT INTO catalog(kind,name,bank,max_credit,cutoff,house) VALUES(?,?,nullif(?,''),nullif(?,''),nullif(?,''),?) RETURNING id",&[kind,name,bank,limit,cutoff,house])
        } else {
            self.db.scalar("UPDATE catalog SET name=?,bank=nullif(?,''),max_credit=nullif(?,''),cutoff=nullif(?,'') WHERE id=? AND kind=? RETURNING id",&[name,bank,limit,cutoff,key,kind])
        };
        let id = result.map_err(|e| {
            if e.contains("UNIQUE") {
                "Ya existe un registro con ese nombre".into()
            } else {
                e
            }
        })?;
        self.reload()?;
        Ok(id)
    }
    pub(super) fn category_group(&mut self, key: &str, house: &str) -> Res<()> {
        if !matches!(house, "0" | "1") {
            return Err("Grupo de categoría inválido".into());
        }
        self.db.scalar(
            "UPDATE catalog SET house=? WHERE kind='category' AND id=? RETURNING id",
            &[house, key],
        )?;
        self.reload()
    }
    pub(super) fn account_balance(&self, key: &str, value: &str) -> Res<()> {
        if !value.is_empty() {
            cents(value)?;
        }
        self.db.scalar(
            "UPDATE catalog SET balance=nullif(?,'') WHERE kind='account' AND id=? RETURNING id",
            &[value, key],
        )?;
        Ok(())
    }
    pub(super) fn card_due_day(&self, key: &str, day: &str) -> Res<()> {
        if !day.is_empty() && !matches!(day.parse::<u8>(), Ok(1..=31)) {
            return Err("El día máximo de pago debe estar entre 1 y 31".into());
        }
        self.db.scalar(
            "UPDATE catalog SET due_day=nullif(?,'') WHERE id=? AND kind='card' RETURNING id",
            &[day, key],
        )?;
        Ok(())
    }
    pub(super) fn bank_logo(&self, key: &str, data: &str) -> Res<()> {
        if let Some(url) = data.strip_prefix("https://") {
            if !valid_link_target(url) {
                return Err("Enlace de logo inválido".into());
            }
        } else if !data.is_empty() {
            let png = data
                .strip_prefix("data:image/png;base64,iVBORw0KGgo")
                .ok_or("Formato de logo inválido")?;
            if png.len() > 40000
                || png.is_empty()
                || !png
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))
            {
                return Err("Logo inválido".into());
            }
        }
        self.db.scalar(
            "UPDATE catalog SET logo=nullif(?,'') WHERE id=? AND kind='bank' RETURNING id",
            &[data, key],
        )?;
        Ok(())
    }
    pub(super) fn catalog_list(&self) -> Res<String> {
        let mut lines = vec![
            "ID\tTipo\tNombre\tBanco\tCupo USD\tDía de corte\tSaldo USD\tDía máximo de pago"
                .to_string(),
        ];
        for f in self.db.query(ITEMS, &[])? {
            let kind = match f[1].as_str() {
                "card" => "Tarjeta",
                "account" => "Ahorros",
                "bank" => "Banco",
                "category" => "Categoría",
                _ => "Método",
            };
            let limit = if f[5].is_empty() {
                String::new()
            } else {
                cli::usd(cents(&f[5])?)
            };
            let balance = match (f[1].as_str(), f[8].as_str()) {
                ("account", "") => "Sin informar".to_string(),
                ("account", amount) => cli::usd(cents(amount)?),
                _ => String::new(),
            };
            lines.push(format!(
                "{}\t{kind}\t{}\t{}\t{limit}\t{}\t{balance}\t{}",
                f[0], f[2], f[4], f[6], f[10]
            ));
        }
        Ok(lines.join("\n"))
    }
    pub(super) fn catalog_json(&self) -> Res<String> {
        let mut items = vec![];
        for f in self.db.query(ITEMS, &[])? {
            let num = |i: usize| {
                if f[i].is_empty() {
                    "null"
                } else {
                    f[i].as_str()
                }
            };
            items.push(format!(
                r#"{{"key":{},"kind":{},"name":{},"bank":{},"limit":{},"cutoff":{},"house":{},"balance":{},"logo":{},"dueDay":{}}}"#,
                f[0],
                http::quote(&f[1]),
                http::quote(&f[2]),
                num(3),
                num(5),
                num(6),
                f[7] == "1",num(8),http::quote(&f[9]),num(10)
            ));
        }
        Ok(items.join(","))
    }
    pub(super) fn check_card_month(&self, card: &str, month: &str) -> Res<()> {
        id(card)?;
        self.db
            .scalar("SELECT id FROM catalog WHERE id=? AND kind='card'", &[card])
            .map_err(|_| "Tarjeta inexistente")?;
        if !self.months.contains_key(month) {
            return Err("Mes inexistente".into());
        }
        Ok(())
    }
    pub(super) fn set_statement(&self, card: &str, month: &str, amount: &str) -> Res<()> {
        self.check_card_month(card, month)?;
        if amount.is_empty() {
            self.db.query(
                "DELETE FROM card_statements WHERE card=? AND month=?",
                &[card, month],
            )?;
        } else {
            cents(amount)?;
            self.db.query(
                "INSERT INTO card_statements(card,month,amount) VALUES(?,?,?)
                ON CONFLICT(card,month) DO UPDATE SET amount=excluded.amount",
                &[card, month, amount],
            )?;
        }
        Ok(())
    }
    pub(super) fn set_due_paid(&self, card: &str, month: &str, paid: &str, date: &str) -> Res<()> {
        self.check_card_month(card, month)?;
        if !matches!(paid, "0" | "1") {
            return Err("Estado de pago inválido".into());
        }
        if !date.is_empty() {
            validate_date(date)?;
        }
        self.db.query(
            "INSERT INTO card_due_payments(card,month,paid,due_date) VALUES(?,?,?,?)
            ON CONFLICT(card,month) DO UPDATE SET paid=excluded.paid,due_date=excluded.due_date",
            &[card, month, paid, date],
        )?;
        Ok(())
    }
    pub(super) fn expenses(&self, card: &str) -> Res<Vec<Vec<String>>> {
        if !card.is_empty() {
            self.db
                .scalar("SELECT id FROM catalog WHERE id=? AND kind='card'", &[card])
                .map_err(|_| "Tarjeta inexistente")?;
        }
        let mut totals = self.db.query(
            "SELECT c.id,m.month,coalesce(sum(t.amount) FILTER(WHERE t.paid=1),0),
 coalesce(sum(t.amount) FILTER(WHERE t.paid=0),0),c.cutoff,s.amount,coalesce(d.paid,0),d.due_date,c.due_day
 FROM catalog c CROSS JOIN months m LEFT JOIN transactions t ON t.source=c.id AND t.month=m.month
 LEFT JOIN card_due_payments d ON d.card=c.id AND d.month=m.month
 LEFT JOIN card_statements s ON s.card=c.id AND s.month=m.month
 WHERE c.kind='card' AND (?='' OR c.id=?) GROUP BY c.id,m.month ORDER BY c.id,m.month DESC",
            &[card, card],
        )?;
        for f in &mut totals {
            if !f[8].is_empty() {
                let day = f[8]
                    .parse::<u8>()
                    .map_err(|_| "Día máximo de pago inválido")?
                    .min(days(&f[1])?);
                f[8] = format!("{}-{day:02}", f[1]);
            }
            if !f[4].is_empty() {
                let day = f[4]
                    .parse::<u8>()
                    .map_err(|_| "Día de corte inválido")?
                    .min(days(&f[1])?);
                f[4] = format!("{}-{day:02}", f[1]);
            }
        }
        Ok(totals)
    }
    pub(super) fn expenses_json(&self) -> Res<String> {
        Ok(self
            .expenses("")?
            .iter()
            .map(|f| {
                format!(
                    r#"{{"card":{},"month":"{}","spent":{},"pending":{},"date":"{}","actual":{},"settled":{},"dueDate":{},"cardDueDate":{}}}"#,
                    f[0],
                    f[1],
                    f[2],
                    f[3],
                    f[4],
                    if f[5].is_empty() { "null" } else { &f[5] },f[6]=="1",http::quote(&f[7]),http::quote(&f[8])
                )
            })
            .collect::<Vec<_>>()
            .join(","))
    }
}
