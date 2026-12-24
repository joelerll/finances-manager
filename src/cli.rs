use super::*;

const HELP: &str = "Comandos de finanzas
  iva [PORCENTAJE]
  resumen [MES]
  listar [MES]
  agregar MES FECHA NOMBRE CATEGORÍA USD MÉTODO [ORIGEN] [PAGADO] [NOTAS]
  editar ID MES FECHA NOMBRE CATEGORÍA USD MÉTODO [ORIGEN] [PAGADO] [NOTAS]
  diferir ID 3|6|9|12 [RECARGO_TOTAL_USD]
  pagar ID
  pendiente ID
  deshacer-diferido ID
  eliminar ID
  mes MES INGRESO_USD PRESUPUESTO_USD [INICIO FIN]
  copiar MES_ORIGEN MES_DESTINO
  casa [NÚMERO_ABONO 1|0]
  fijos
  fijo ID_MOVIMIENTO [FECHA_FIN]
  fijo cobro ID_FIJO DIA
  fijo eliminar ID_FIJO MES
  feriados
  feriado nuevo|ID NOMBRE DESCRIPCIÓN INICIO FIN
  feriado eliminar ID
  catalogo
  categoria nueva|ID NOMBRE [casa|gasto]
  metodo nuevo|ID NOMBRE
  banco nuevo|ID NOMBRE
  cuenta nueva|ID ID_BANCO NOMBRE [SALDO_USD]
  tarjeta nueva|ID ID_BANCO NOMBRE CUPO_USD DIA_CORTE [DIA_MAXIMO|-]
  gastos ID_TARJETA
  pago-tarjeta ID_TARJETA MES 1|0 FECHA_MAXIMA|-
  real ID_TARJETA MES IMPORTE_USD|borrar

Usa '#ID' en ORIGEN para elegir una cuenta de ahorros o tarjeta del catálogo.

Usa AAAA-MM, fechas AAAA-MM-DD e importes como 12.50 en USD.
PAGADO admite 1 (por defecto) o 0. Usa \"\" para omitir el origen.
Copiar omite los gastos fijos y las cuotas y requiere un destino sin movimientos ordinarios. Conserva el día o usa
el último día válido. No cambia el ingreso ni el presupuesto.";

fn dollars(s: &str) -> Res<i64> {
    let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
    if whole.is_empty()
        || frac.len() > 2
        || !whole
            .bytes()
            .chain(frac.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err("Importe inválido. Usa USD con hasta dos decimales".into());
    }
    cents(&format!("{whole}{frac:0<2}"))
}
pub(super) fn usd(n: i64) -> String {
    let sign = if n < 0 { "-" } else { "" };
    format!("{sign}{}.{:02}", n.abs() / 100, n.abs() % 100)
}

fn copy(book: &mut Book, from: &str, to: &str) -> Res<String> {
    days(from)?;
    let last = days(to)?;
    if book
        .rows
        .values()
        .any(|r| r.month == to && r.installment.is_none() && r.fixed.is_none())
    {
        return Err("El destino ya tiene movimientos".into());
    }
    let rows = book
        .rows
        .values()
        .filter(|r| r.month == from && r.installment.is_none() && r.fixed.is_none())
        .cloned()
        .collect::<Vec<_>>();
    let count = rows.len();
    if count == 0 {
        return Err("No hay movimientos en el mes de origen".into());
    }
    for mut r in rows {
        let day = r.date[8..].parse::<u8>().map_err(|_| "Día inválido")?;
        r.date = match book.months.get(to) {
            Some(period) => period.charge_date(day)?,
            None => format!("{to}-{:02}", day.min(last)),
        };
        r.month = to.into();
        r.paid = false;
        book.copy_row(&mut r)?;
    }
    book.reload()?;
    Ok(format!("Se copiaron {count} movimientos a {to}"))
}

pub fn run(dir: &Path, args: &[String]) -> Res<String> {
    let args = args.iter().map(String::as_str).collect::<Vec<_>>();
    let args = if args.is_empty() {
        &["resumen"]
    } else {
        args.as_slice()
    };
    if matches!(args, ["ayuda" | "--help" | "-h"]) {
        return Ok(HELP.into());
    }
    with_book(dir, |book| match args {
        ["iva"] | ["iva", _] => {
            if let Some(rate) = args.get(1) {
                book.set_vat_rate(dollars(rate)?)?;
            }
            Ok(format!("IVA {} %", usd(book.vat_rate()?)))
        }
        ["resumen" | "listar"] | ["resumen" | "listar", _] => {
            let filter = args.get(1).copied();
            if let Some(m) = filter {
                days(m)?;
            }
            let show = |m: &str| filter.is_none_or(|f| m == f);
            let mut lines = Vec::new();
            if args[0] == "resumen" {
                lines
                    .push("Mes\tIngreso\tPresupuesto\tGastos\tCasa\tPendiente\tSaldo (USD)".into());
                for (m, s) in book.summary()? {
                    if show(&m) {
                        lines.push(format!(
                            "{m}\t{}\t{}\t{}\t{}\t{}\t{}",
                            usd(s.income),
                            usd(s.budget),
                            usd(s.spent),
                            usd(s.house),
                            usd(s.pending),
                            usd(s.balance())
                        ))
                    }
                }
            } else {
                lines.push(
                    "ID\tMes\tFecha\tNombre\tCategoría\tUSD\tMétodo\tOrigen\tPagado\tNotas\tCuota"
                        .into(),
                );
                for (id, r) in &book.rows {
                    if show(&r.month) {
                        let quota = r
                            .installment
                            .as_ref()
                            .map(|i| {
                                format!(
                                    "{}/{} · pendiente USD {}",
                                    i.number,
                                    i.term,
                                    usd(i.remaining)
                                )
                            })
                            .unwrap_or_default();
                        lines.push(format!(
                            "{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{quota}",
                            r.month,
                            r.date,
                            r.name,
                            r.category,
                            usd(r.amount),
                            r.method,
                            r.card,
                            if r.paid { "Sí" } else { "No" },
                            r.notes
                        ))
                    }
                }
            }
            Ok(lines.join("\n"))
        }
        ["diferir", k, term] | ["diferir", k, term, _] => {
            let fee = dollars(args.get(3).copied().unwrap_or("0"))?;
            book.defer(id(k)?, term, fee)?;
            Ok(format!("Gasto diferido en {term} meses"))
        }
        [cmd @ ("pagar" | "pendiente"), k] => {
            book.payment(id(k)?, if *cmd == "pagar" { "1" } else { "0" })?;
            Ok("Estado actualizado".into())
        }
        ["deshacer-diferido", k] => {
            book.undo_plan(id(k)?)?;
            Ok("Gasto original restaurado sin recargo".into())
        }
        ["fijos"] => {
            let mut lines = vec!["ID\tNombre\tUSD\tInicio\tFin\tDía de cobro".to_string()];
            for f in book.fixed_list()? {
                lines.push(format!(
                    "{}\t{}\t{}\t{}\t{}\t{}",
                    f[0],
                    f[1],
                    usd(cents(&f[2])?),
                    f[3],
                    f[4],
                    f[5]
                ));
            }
            Ok(lines.join("\n"))
        }
        ["fijo", "cobro", rule, day] => {
            book.charge_day(rule, day)?;
            Ok("Día de cobro actualizado".into())
        }
        ["fijo", "eliminar", rule, month] => {
            book.stop_fixed(rule, month)?;
            Ok("Repetición eliminada".into())
        }
        ["fijo", key] | ["fijo", key, _] => {
            let rule = book.repeat(id(key)?, args.get(2).copied().unwrap_or(""), "", true)?;
            Ok(format!("Gasto fijo {rule} guardado"))
        }
        ["feriados"] => {
            let mut lines = vec!["ID\tNombre\tDescripción\tInicio\tFin".to_string()];
            for row in book.holidays()? {
                lines.push(row.join("\t"));
            }
            Ok(lines.join("\n"))
        }
        ["feriado", "eliminar", key] => {
            book.delete_holiday(key)?;
            Ok("Feriado eliminado".into())
        }
        ["feriado", key, name, description, start, end] => {
            let key = book.save_holiday(
                if *key == "nuevo" { "" } else { key },
                name,
                description,
                start,
                end,
            )?;
            Ok(format!("Feriado {key} guardado"))
        }
        ["casa"] => book.house_report(),
        ["casa", n, paid] => {
            book.house_paid(n, paid)?;
            book.house_report()
        }
        ["catalogo"] => book.catalog_list(),
        ["real", card, month, value] => {
            let amount = if *value == "borrar" {
                String::new()
            } else {
                dollars(value)?.to_string()
            };
            book.set_statement(card, month, &amount)?;
            Ok("Gasto real actualizado".into())
        }
        ["pago-tarjeta", card, month, paid, date] => {
            book.set_due_paid(card, month, paid, if *date == "-" { "" } else { date })?;
            Ok("Pago de tarjeta actualizado".into())
        }
        ["gastos", card] => {
            id(card)?;
            let mut lines =
                vec!["Mes\tPagado USD\tPendiente USD\tCorte\tReal USD\tDiferencia USD\tVencimiento\tCancelado".to_string()];
            for f in book.expenses(card)? {
                let spent = cents(&f[2])?;
                let (actual, diff) = if f[5].is_empty() {
                    ("-".to_owned(), "-".to_owned())
                } else {
                    let amount = cents(&f[5])?;
                    (usd(amount), usd(amount - spent))
                };
                lines.push(format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    f[1],
                    usd(spent),
                    usd(cents(&f[3])?),
                    f[4],
                    actual,
                    diff,
                    if f[7].is_empty() { &f[8] } else { &f[7] },
                    if f[6] == "1" { "Sí" } else { "No" }
                ));
            }
            Ok(lines.join("\n"))
        }
        ["categoria", key, name, group @ ("casa" | "gasto")] => {
            let key = if matches!(*key, "nueva" | "nuevo") {
                ""
            } else {
                key
            };
            let k = book.catalog_save("category", key, name, "", "", "")?;
            book.category_group(&k, if *group == "casa" { "1" } else { "0" })?;
            Ok(format!("Registro {k} guardado"))
        }
        [cmd @ ("categoria" | "metodo" | "banco" | "cuenta" | "tarjeta"), k, rest @ ..] => {
            let key = match *k {
                "nuevo" | "nueva" => "",
                s => s,
            };
            let (kind, name, bank, limit, cutoff) = match (*cmd, rest) {
                ("categoria", [n]) => ("category", *n, "", String::new(), ""),
                ("metodo", [n]) => ("method", *n, "", String::new(), ""),
                ("banco", [n]) => ("bank", *n, "", String::new(), ""),
                ("cuenta", [b, n] | [b, n, _]) => ("account", *n, *b, String::new(), ""),
                ("tarjeta", [b, n, l, c] | [b, n, l, c, _]) => {
                    ("card", *n, *b, dollars(l)?.to_string(), *c)
                }
                _ => return Err(HELP.into()),
            };
            let k = book.catalog_save(kind, key, name, bank, &limit, cutoff)?;
            if let ("tarjeta", [_, _, _, _, day]) = (*cmd, rest) {
                book.card_due_day(&k, if *day == "-" { "" } else { day })?;
            }
            if let ("cuenta", [_, _, amount]) = (*cmd, rest) {
                book.account_balance(&k, &dollars(amount)?.to_string())?;
            }
            Ok(format!("Registro {k} guardado"))
        }
        ["mes", m, i, b] | ["mes", m, i, b, _, _] => {
            book.month(
                m,
                dollars(i)?,
                dollars(b)?,
                args.get(4).zip(args.get(5)).map(|(&a, &b)| (a, b)),
            )?;
            Ok(format!("Mes {m} actualizado"))
        }
        ["copiar", from, to] => copy(book, from, to),
        ["eliminar", key] => {
            book.delete(id(key)?)?;
            Ok(format!("Movimiento {key} eliminado"))
        }
        ["agregar", ..] | ["editar", _, ..] => {
            let (key, fields) = if args[0] == "editar" {
                (Some(id(args[1])?), &args[2..])
            } else {
                (None, &args[1..])
            };
            let &[m, date, name, category, amount, method, ref rest @ ..] = fields else {
                return Err(HELP.into());
            };
            if rest.len() > 3 {
                return Err(HELP.into());
            }
            let mut row = Row::parse(&[
                m,
                date,
                name,
                category,
                &dollars(amount)?.to_string(),
                method,
                rest.first().unwrap_or(&""),
                rest.get(1).unwrap_or(&"1"),
                rest.get(2).unwrap_or(&""),
            ])?;
            row.vat = key
                .and_then(|id| book.rows.get(&id))
                .filter(|old| old.amount == row.amount)
                .and_then(|old| old.vat);
            Ok(format!("Movimiento {} guardado", book.save(key, row)?))
        }
        _ => Err(HELP.into()),
    })
}
