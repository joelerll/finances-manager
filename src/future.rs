use super::*;

pub(super) fn migrate(db: &sqlite::Db) -> Res<()> {
    db.query(
        "CREATE TABLE projects (
        id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL CHECK(length(trim(name))>0)
    ) STRICT",
        &[],
    )?;
    db.query(
        "CREATE TABLE projections (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        project INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
        name TEXT NOT NULL CHECK(length(trim(name))>0),
        amount INTEGER NOT NULL CHECK(amount>0),
        category INTEGER REFERENCES catalog(id), method INTEGER REFERENCES catalog(id),
        source INTEGER REFERENCES catalog(id), notes TEXT NOT NULL
    ) STRICT",
        &[],
    )?;
    Ok(())
}

fn breakdown(fields: &BTreeMap<String, String>) -> Res<(String, String)> {
    let Some(count) = fields.get("parts") else {
        let amount = cents(fields.get("amount").ok_or("Falta el monto")?)?;
        if amount == 0 {
            return Err("El importe debe ser positivo".into());
        }
        return Ok((amount.to_string(), "[]".into()));
    };
    let count = id(count)?;
    let mut total = 0i64;
    let mut parts = vec![];
    for i in 0..count {
        let get = |field: &str| {
            fields
                .get(&format!("{field}{i}"))
                .map(String::as_str)
                .unwrap_or("")
                .trim()
        };
        let name = get("partName");
        if count > 1 && name.is_empty() {
            return Err("Escribe el nombre de cada concepto".into());
        }
        let amount = cents(get("partAmount"))?;
        if amount == 0 {
            return Err("El importe debe ser positivo".into());
        }
        total += amount;
        cents(&total.to_string())?;
        let mut links = vec![];
        for link in get("partLinks")
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let target = link
                .strip_prefix("https://")
                .or_else(|| link.strip_prefix("http://"));
            if !target.is_some_and(catalog::valid_link_target) {
                return Err("Usa enlaces HTTP o HTTPS sin credenciales, uno por línea".into());
            }
            links.push(http::quote(link));
        }
        parts.push(format!(
            r#"{{"name":{},"amount":{amount},"links":[{}]}}"#,
            http::quote(name),
            links.join(",")
        ));
    }
    Ok((total.to_string(), format!("[{}]", parts.join(","))))
}

impl Book {
    pub(super) fn projects_json(&self) -> Res<String> {
        self.db.scalar(
            "SELECT json_group_array(json_object(
            'id',p.id,'name',p.name,'items',json((SELECT json_group_array(json_object(
              'id',f.id,'name',f.name,'amount',f.amount,'category',c.name,
              'method',m.name,'source',f.source,'notes',f.notes,'details',json(f.details),'plannedDate',f.planned_date))
              FROM projections f LEFT JOIN catalog c ON c.id=f.category
              LEFT JOIN catalog m ON m.id=f.method WHERE f.project=p.id))
            )) FROM projects p",
            &[],
        )
    }

    pub(super) fn future(&mut self, action: &str, fields: &BTreeMap<String, String>) -> Res<()> {
        let get = |k: &str| fields.get(k).map(String::as_str).unwrap_or("");
        let key = get("id");
        let project = get("project");
        let name = get("name").trim();
        if !key.is_empty() {
            id(key)?;
        }
        if matches!(action, "project" | "projection")
            && (name.is_empty()
                || fields
                    .iter()
                    .any(|(key, v)| !key.starts_with("partLinks") && v.contains(char::is_control)))
        {
            return Err("Escribe un nombre y usa una sola línea por campo".into());
        }
        match action {
            "project" if key.is_empty() => {
                self.db
                    .query("INSERT INTO projects(name) VALUES(?)", &[name])?;
            }
            "project" => {
                self.db.scalar(
                    "UPDATE projects SET name=? WHERE id=? RETURNING id",
                    &[name, key],
                )?;
            }
            "delete-project" => {
                self.db
                    .scalar("DELETE FROM projects WHERE id=? RETURNING id", &[key])?;
            }
            "delete-projection" => {
                self.db.scalar(
                    "DELETE FROM projections WHERE project=? AND id=? RETURNING id",
                    &[project, key],
                )?;
            }
            "projection" => {
                id(project)?;
                let (amount, details) = breakdown(fields)?;
                let date = get("plannedDate");
                if !date.is_empty() {
                    validate_date(date)?;
                }
                let category = store::ensure(&self.db, "category", get("category"), "")?;
                let method = store::ensure(&self.db, "method", get("method"), "")?;
                let source = match get("card") {
                    "" => String::new(),
                    card => self.db.scalar(
                        "SELECT id FROM catalog WHERE id=? AND kind IN ('account','card')",
                        &[card.strip_prefix('#').ok_or("Origen inválido")?],
                    )?,
                };
                let values = [
                    name,
                    &amount,
                    &category,
                    &method,
                    &source,
                    get("notes"),
                    &details,
                    date,
                    project,
                ];
                if key.is_empty() {
                    self.db.query(
                        "INSERT INTO projections(name,amount,category,method,source,notes,details,planned_date,project)
                        VALUES(?,?,nullif(?,''),nullif(?,''),nullif(?,''),?,?,nullif(?,''),?)",
                        &values,
                    )?;
                } else {
                    let mut args = values.to_vec();
                    args.push(key);
                    self.db.scalar("UPDATE projections SET name=?,amount=?,category=nullif(?,''),method=nullif(?,''),source=nullif(?,''),notes=?,details=?,planned_date=nullif(?,'')
                        WHERE project=? AND id=? RETURNING id",&args)?;
                }
                cents(&self.db.scalar(
                    "SELECT sum(amount) FROM projections WHERE project=?",
                    &[project],
                )?)?;
            }
            "move-projections" => {
                id(project)?;
                if !fields.contains_key("id") {
                    return Err("Selecciona la transacción o el proyecto completo".into());
                }
                let month = get("month");
                let date = get("date");
                validate_date(date)?;
                if !self
                    .months
                    .get(month)
                    .is_some_and(|period| period.contains(date))
                {
                    return Err("Elige una fecha dentro del mes contable".into());
                }
                // Both statements run inside with_book's transaction, including the totals check.
                let moved=self.db.query("INSERT INTO transactions(month,date,name,amount,category,method,source,paid,notes,details)
                    SELECT ?,?,f.name,f.amount,f.category,f.method,f.source,0,
                      p.name || CASE WHEN f.notes='' THEN '' ELSE ' · '||f.notes END,f.details
                    FROM projections f JOIN projects p ON p.id=f.project
                    WHERE f.project=? AND (?='' OR f.id=?4) RETURNING id",
                    &[month,date,project,key])?;
                if moved.is_empty() {
                    return Err("Ya no hay transacciones para mover".into());
                }
                self.db.query(
                    "DELETE FROM projections WHERE project=? AND (?='' OR id=?2)",
                    &[project, key],
                )?;
                self.reload()?;
            }
            _ => return Err("Acción inválida".into()),
        }
        Ok(())
    }
}
