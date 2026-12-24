//! Independent purchase schedule. Marking a payment never creates a duplicate expense.
use super::*;
use sqlite::Db;

pub(super) fn migrate(db: &Db) -> Res<()> {
    db.query(
        "CREATE TABLE house(
        id INTEGER PRIMARY KEY CHECK(id=1), price INTEGER NOT NULL,
        goal INTEGER NOT NULL CHECK(goal BETWEEN 0 AND price),
        payment INTEGER NOT NULL, rate INTEGER NOT NULL, bank TEXT NOT NULL,
        extras INTEGER NOT NULL
    ) STRICT",
        &[],
    )?;
    db.query(
        "CREATE TABLE house_payments(
        number INTEGER PRIMARY KEY, date TEXT UNIQUE NOT NULL,
        amount INTEGER NOT NULL CHECK(amount>0), paperwork INTEGER NOT NULL,
        paid INTEGER NOT NULL CHECK(paid IN (0,1)), note TEXT NOT NULL
    ) STRICT",
        &[],
    )?;
    db.query(
        "CREATE TABLE house_estimates(
        name TEXT NOT NULL, amount INTEGER, note TEXT NOT NULL,
        kind TEXT NOT NULL CHECK(kind IN ('extra','outside','future'))
    ) STRICT",
        &[],
    )?;
    db.query(
        "CREATE VIEW house_summary AS
        SELECT h.*,p.paid,p.scheduled,p.paperwork,p.paid_count,p.total_count,
        h.price-p.paid AS balance, max(0,h.goal-p.paid) AS entry_due,
        p.scheduled-p.paid AS due, h.goal-p.scheduled AS additional,
        h.price-h.goal AS loan, h.price-p.scheduled AS after_schedule
        FROM house h CROSS JOIN (
            SELECT sum(amount*paid) paid,sum(amount) scheduled,sum(paperwork) paperwork,
                   sum(paid) paid_count,count(*) total_count FROM house_payments
        ) p",
        &[],
    )?;
    db.query("PRAGMA user_version=5", &[])?;
    Ok(())
}

pub fn import_house(dir: &Path, stage: &Path) -> Res<String> {
    with_book(dir, |book| {
        if !stage.join("house.tsv").exists() {
            return Err("El libro no contiene la hoja Casa".into());
        }
        book.read_house(stage)?;
        book.house_report()
    })
}
impl Book {
    pub(super) fn read_house(&self, stage: &Path) -> Res<()> {
        if !stage.join("house.tsv").exists() {
            return Ok(());
        }
        if !self.db.query("SELECT id FROM house", &[])?.is_empty() {
            return Err("Ya existe un plan de Casa. Se conservaron los pagos registrados.".into());
        }
        let config = read(&stage.join("house.tsv"))?;
        let fields = config
            .trim_end_matches('\n')
            .split('\t')
            .collect::<Vec<_>>();
        self.db
            .query("INSERT INTO house VALUES(1,?,?,?,?,?,?)", &fields)?;
        let payments = read(&stage.join("house_payments.tsv"))?;
        if payments.is_empty() {
            return Err("Falta el calendario de abonos".into());
        }
        for line in payments.lines() {
            self.db.query(
                "INSERT INTO house_payments VALUES(?,?,?,?,?,?)",
                &line.split('\t').collect::<Vec<_>>(),
            )?;
        }
        for line in read(&stage.join("house_estimates.tsv"))?.lines() {
            self.db.query(
                "INSERT INTO house_estimates VALUES(?,nullif(?,''),?,?)",
                &line.split('\t').collect::<Vec<_>>(),
            )?;
        }
        Ok(())
    }
    pub(super) fn house_paid(&self, number: &str, paid: &str) -> Res<()> {
        if !matches!(paid, "0" | "1") {
            return Err("Estado de abono inválido".into());
        }
        self.db.scalar(
            "UPDATE house_payments SET paid=? WHERE number=? RETURNING number",
            &[paid, number],
        )?;
        Ok(())
    }
    pub(super) fn house_report(&self) -> Res<String> {
        let rows=self.db.query("SELECT price,paid,balance,goal,entry_due,due,additional,loan,payment,extras,paperwork FROM house_summary",&[])?;
        let f = rows
            .first()
            .ok_or("Importa la hoja Casa con importar-casa archivo.xlsx")?;
        let labels = [
            "Precio",
            "Abonado",
            "Saldo del precio",
            "Meta de entrada",
            "Falta para la entrada",
            "Abonos pendientes",
            "Entrada adicional",
            "Préstamo estimado",
            "Cuota posible",
            "Extras estimados",
            "Papeleo",
        ];
        let mut lines = Vec::new();
        for (label, value) in labels.iter().zip(f) {
            lines.push(format!(
                "{label}\tUSD {}",
                cli::usd(value.parse().map_err(|_| "Importe inválido")?)
            ));
        }
        lines.push("N.º\tFecha\tAbono USD\tEstado\tNotas".into());
        for p in self.db.query(
            "SELECT number,date,amount,paid,note FROM house_payments ORDER BY number",
            &[],
        )? {
            lines.push(format!(
                "{}\t{}\t{}\t{}\t{}",
                p[0],
                p[1],
                cli::usd(cents(&p[2])?),
                if p[3] == "1" { "Pagado" } else { "Pendiente" },
                p[4]
            ));
        }
        Ok(lines.join("\n"))
    }
    pub(super) fn house_json(&self) -> Res<String> {
        self.db.scalar("SELECT coalesce((SELECT json_object(
          'price',price,'goal',goal,'payment',payment,'rate',rate,'bank',bank,'extras',extras,
          'paid',paid,'scheduled',scheduled,'paperwork',paperwork,'paidCount',paid_count,'totalCount',total_count,
          'balance',balance,'entryDue',entry_due,'due',due,'additional',additional,'loan',loan,'afterSchedule',after_schedule,
          'payments',json((SELECT json_group_array(json_object('number',number,'date',date,'amount',amount,
              'paid',paid,'note',note,'paperwork',paperwork)) FROM (SELECT * FROM house_payments ORDER BY number))),
          'estimates',json((SELECT json_group_array(json_object('name',name,'amount',amount,'note',note,'kind',kind))
              FROM house_estimates))
        ) FROM house_summary),'null')",&[])
    }
}
