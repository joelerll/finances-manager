use super::*;

fn decode(s: &str) -> Res<String> {
    let mut out = Vec::new();
    let mut bytes = s.bytes();
    while let Some(b) = bytes.next() {
        match b {
            b'+' => out.push(b' '),
            b'%' => {
                let mut digit = || {
                    bytes
                        .next()
                        .and_then(|x| (x as char).to_digit(16))
                        .ok_or("Escape URL inválido")
                };
                out.push((digit()? * 16 + digit()?) as u8);
            }
            _ => out.push(b),
        }
    }
    String::from_utf8(out).map_err(|_| "UTF-8 inválido".into())
}

fn update(book: &mut Book, body: &str) -> Res<()> {
    let mut fields = BTreeMap::new();
    for pair in body.split('&') {
        let (k, v) = pair.split_once('=').ok_or("Formulario inválido")?;
        if fields.insert(decode(k)?, decode(v)?).is_some() {
            return Err("Campo duplicado".into());
        }
    }
    let get = |k: &str| {
        fields
            .get(k)
            .map(String::as_str)
            .ok_or_else(|| format!("Falta el campo {k}"))
    };
    match get("action")? {
        action @ ("project" | "delete-project" | "projection" | "delete-projection"
        | "move-projections") => book.future(action, &fields),
        "settings" => book.set_vat_rate(cents(get("vatRate")?)?),
        kind @ ("bank" | "category" | "account" | "card" | "method") => {
            let key = book.catalog_save(
                kind,
                get("id")?,
                get("name")?,
                get("bank").unwrap_or(""),
                get("limit").unwrap_or(""),
                get("cutoff").unwrap_or(""),
            )?;
            if let Some(day) = fields.get("dueDay") {
                book.card_due_day(&key, day)?;
            }
            if let Some(logo) = fields.get("logo") {
                book.bank_logo(&key, logo)?
            }
            if let Some(balance) = fields.get("balance") {
                book.account_balance(&key, balance)?;
            }
            if let Some(house) = fields.get("house") {
                book.category_group(&key, house)?
            }
            Ok(())
        }
        "stop-fixed" => book.stop_fixed(get("id")?, get("month")?),
        "charge-day" => book.charge_day(get("id")?, get("chargeDay")?),
        "repeat" => book
            .repeat(
                id(get("id")?)?,
                get("end")?,
                get("chargeDay").unwrap_or(""),
                true,
            )
            .map(|_| ()),
        action @ ("save" | "fixed") => {
            let key = match get("id")? {
                "" => None,
                s => Some(id(s)?),
            };
            let fixed = action == "fixed";
            let (month, date, paid) = if fixed {
                if key.is_some() {
                    return Err("Usa la opción de repetir un movimiento existente".into());
                }
                let start = get("start")?;
                if start.is_empty() {
                    let month = get("month")?;
                    let date = book
                        .months
                        .get(month)
                        .map(|p| p.start.clone())
                        .unwrap_or_else(|| format!("{month}-01"));
                    (month.to_owned(), date, "0")
                } else {
                    validate_date(start)?;
                    let month = book
                        .db
                        .query(
                            "SELECT month FROM months WHERE ? BETWEEN start_date AND end_date",
                            &[start],
                        )?
                        .first()
                        .map(|r| r[0].clone())
                        .unwrap_or_else(|| start[..7].to_owned());
                    (month, start.to_owned(), "0")
                }
            } else {
                (
                    get("month")?.to_owned(),
                    get("date")?.to_owned(),
                    get("paid")?,
                )
            };
            let mut row = Row::parse(&[
                &month,
                &date,
                get("name")?,
                get("category")?,
                get("amount")?,
                get("method")?,
                get("card")?,
                paid,
                get("notes")?,
            ])?;
            if let Some(value) = fields.get("vatRate") {
                let rate = key
                    .and_then(|id| book.rows.get(&id)?.vat)
                    .map(|(rate, _)| rate)
                    .unwrap_or(book.vat_rate()?);
                if cents(value)? != rate {
                    return Err("El IVA cambió. Recarga la página y revisa el monto.".into());
                }
                row.apply_vat(rate)?;
            }
            let k = book.save(key, row)?;
            if fixed {
                return book
                    .repeat(k, get("end")?, get("chargeDay").unwrap_or(""), false)
                    .map(|_| ());
            }
            let term = get("term").unwrap_or("1");
            let fee = cents(get("fee").unwrap_or("0"))?;
            if term != "1" {
                book.defer(k, term, fee)?
            } else if fee != 0 {
                return Err("El recargo requiere diferir el gasto".into());
            }
            Ok(())
        }
        "statement" => book.set_statement(get("card")?, get("month")?, get("amount")?),
        "due-payment" => {
            let card = get("card")?;
            let month = get("month")?;
            if let Some(amount) = fields.get("amount") {
                book.set_statement(card, month, amount)?;
            }
            book.set_due_paid(card, month, get("paid")?, get("date")?)
        }
        "house-payment" => book.house_paid(get("id")?, get("paid")?),
        "payment" => {
            let key = id(get("id")?)?;
            if fields.contains_key("category") || fields.contains_key("method") {
                book.classify_installment(key, get("category")?, get("method")?)?;
            }
            book.payment(key, get("paid")?)
        }
        "holiday" => book
            .save_holiday(
                get("id")?,
                get("name")?,
                get("description")?,
                get("start")?,
                get("end")?,
            )
            .map(|_| ()),
        "delete-holiday" => book.delete_holiday(get("id")?),
        "undo" => book.undo_plan(id(get("id")?)?),
        "delete" => book.delete(id(get("id")?)?),
        "month" => book.month(
            get("month")?,
            cents(get("income")?)?,
            cents(get("budget")?)?,
            if fields.contains_key("start") || fields.contains_key("end") {
                Some((get("start")?, get("end")?))
            } else {
                None
            },
        ),
        _ => Err("Acción inválida".into()),
    }
}

// Row validation excludes control characters.
pub(super) fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}
pub fn api(dir: &Path, body: Option<&str>) -> Res<String> {
    with_book(dir, |book| {
        if let Some(data) = body {
            update(book, data)?
        }
        let months=book.summary()?.into_iter().map(|(month,s)|{
            let period=&book.months[&month];
            format!(
            r#"{{"month":"{month}","start":"{}","end":"{}","income":{},"budget":{},"spent":{},"house":{},"pending":{},"balance":{}}}"#,
            period.start,period.end,s.income,s.budget,s.spent,s.house,s.pending,s.balance()
        )}).collect::<Vec<_>>().join(",");
        let rows=book.rows.iter().map(|(id,r)|format!(
            r#"{{"id":{id},"month":"{}","date":"{}","name":{},"category":{},"amount":{},"method":{},"card":{},"paid":{},"notes":{},"details":{},"source":{},"house":{},"fixed":{},"vat":{},"installment":{}}}"#,
            r.month,r.date,quote(&r.name),quote(&r.category),r.amount,quote(&r.method),quote(&r.card),r.paid,quote(&r.notes),r.details,quote(&r.source),r.house,r.fixed.map_or_else(||"null".to_string(),|k|k.to_string()),r.vat.map_or_else(||"null".to_string(),|(rate,base)|format!(r#"{{"rate":{rate},"base":{base}}}"#)),r.installment.as_ref().map_or_else(||"null".to_string(),|i|i.json())
        )).collect::<Vec<_>>().join(",");
        let fixed = book
            .fixed_list()?
            .iter()
            .map(|f| {
                format!(
                    r#"{{"id":{},"name":{},"amount":{},"start":"{}","end":"{}","chargeDay":{},"house":{}}}"#,
                    f[0],
                    quote(&f[1]),
                    f[2],
                    f[3],
                    f[4],
                    f[5],
                    f[6]=="1"
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let holidays = book
            .holidays()?
            .iter()
            .map(|row| {
                format!(
                    r#"{{"id":{},"name":{},"description":{},"start":{},"end":{}}}"#,
                    row[0],
                    quote(&row[1]),
                    quote(&row[2]),
                    quote(&row[3]),
                    quote(&row[4])
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        Ok(format!(
            r#"{{"months":[{months}],"transactions":[{rows}],"catalog":[{}],"expenses":[{}],"home":{},"fixed":[{fixed}],"holidays":[{holidays}],"projects":{},"vatRate":{}}}"#,
            book.catalog_json()?,
            book.expenses_json()?,
            book.house_json()?,
            book.projects_json()?,
            book.vat_rate()?
        ))
    })
}
