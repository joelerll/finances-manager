use super::*;

impl Book {
    pub(super) fn holidays(&self) -> Res<Vec<Vec<String>>> {
        self.db.query("SELECT id,name,description,start_date,end_date FROM holidays ORDER BY start_date,end_date,name,id",&[])
    }

    pub(super) fn save_holiday(
        &self,
        key: &str,
        name: &str,
        description: &str,
        start: &str,
        end: &str,
    ) -> Res<String> {
        let name = name.trim();
        let description = description.trim();
        if name.is_empty()
            || description.is_empty()
            || name
                .chars()
                .chain(description.chars())
                .any(char::is_control)
        {
            return Err("Completa el nombre y la descripción en una línea cada uno".into());
        }
        validate_date(start)?;
        validate_date(end)?;
        if end < start {
            return Err("La fecha de fin debe ser igual o posterior al inicio".into());
        }
        if key.is_empty() {
            self.db.scalar("INSERT INTO holidays(name,description,start_date,end_date) VALUES(?,?,?,?) RETURNING id",&[name,description,start,end])
        } else {
            id(key)?;
            self.db.scalar("UPDATE holidays SET name=?,description=?,start_date=?,end_date=? WHERE id=? RETURNING id",&[name,description,start,end,key])
        }
    }

    pub(super) fn delete_holiday(&self, key: &str) -> Res<()> {
        id(key)?;
        self.db
            .scalar("DELETE FROM holidays WHERE id=? RETURNING id", &[key])?;
        Ok(())
    }
}
