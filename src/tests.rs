use super::*;
use std::path::PathBuf;

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let d = std::env::temp_dir().join(format!(
            "finanzas-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap()
        ));
        std::fs::create_dir(&d).unwrap();
        Self(d)
    }
    fn cli(&self, command: &str) -> String {
        run(
            &self.0,
            &command
                .split_whitespace()
                .map(String::from)
                .collect::<Vec<_>>(),
        )
        .unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn totals_follow_sheet_month_and_paid_status() {
    let d = Temp::new();
    d.cli("mes 2025-01 500 300");
    d.cli("agregar 2025-01 2024-02-29 Luz Casa 100.9 Cuenta");
    d.cli("agregar 2025-01 2025-01-02 Pan Comida 0.11 Tarjeta Visa 1");
    d.cli("agregar 2025-01 2025-01-03 Gas Casa 1 Tarjeta Visa 0");
    let json = api(&d.0, None).unwrap();
    assert!(json.contains(r#""income":50000,"budget":30000,"spent":11,"house":10090,"pending":100,"balance":39899"#),"{json}");
    d.cli("copiar 2025-01 2025-02");
    assert!(d.cli("listar 2025-02").contains("2025-02-28"));
    assert!(api(&d.0, None).unwrap().contains(r#""pending":10201"#));
}

const FORM:&str="action=save&id=&month=2026-12&date=2026-12-01&name=Caf%C3%A9+%22A%22%26B&category=Otros&amount=150&method=Efectivo&card=&paid=1&notes=";
#[test]
fn api_and_cli_share_state() {
    let d = Temp::new();
    api(&d.0, Some(FORM)).unwrap();
    assert!(api(&d.0, None).unwrap().contains(r#"Café \"A\"&B"#));
    d.cli("editar 1 2026-12 2026-11-30 Café Otros 2.20 Tarjeta");
    assert!(d.cli("listar").contains("2.20"));
    api(&d.0, Some("action=delete&id=1")).unwrap();
    assert!(api(&d.0, None).unwrap().contains(r#""transactions":[]"#));
}

#[test]
fn rejects_invalid_input() {
    let d = Temp::new();
    for (from, to) in [
        ("12-01", "02-29"),
        ("12-01", "12-32"),
        ("month=2026-12", "month=2026-13"),
        ("150", "1.5"),
        ("150", "99999999999999999999"),
        ("paid=1", "paid=true"),
        ("notes=", "notes=%09"),
        ("notes=", "notes=%FF"),
    ] {
        assert!(api(&d.0, Some(&FORM.replace(from, to))).is_err(), "{to}");
    }
    assert!(run(&d.0, &["mes", "2025-02", "0.001", "123"].map(String::from)).is_err());
    assert!(api(&d.0, None).unwrap().contains(r#""transactions":[]"#));
}

#[test]
fn simultaneous_creates_keep_every_row() {
    let d = Temp::new();
    std::thread::scope(|s| {
        for _ in 0..12 {
            s.spawn(|| api(&d.0, Some(FORM)).unwrap());
        }
    });
    assert_eq!(api(&d.0, None).unwrap().matches("\"id\":").count(), 12);
}

#[test]
fn invalid_edits_and_copy_do_not_overwrite_data() {
    let d = Temp::new();
    api(&d.0, Some("action=month&month=2026-12&income=2&budget=50")).unwrap();
    api(&d.0, Some(FORM)).unwrap();
    let before = api(&d.0, None).unwrap();
    assert!(before.contains(r#""balance":-148"#));
    assert!(d.cli("resumen").contains("-1.48"));
    assert!(api(&d.0, Some(&FORM.replace("id=&", "id=9&"))).is_err());
    assert!(run(&d.0, &["copiar", "2026-12", "2026-12"].map(String::from)).is_err());
    assert_eq!(before, api(&d.0, None).unwrap());
}

#[test]
fn catalog_and_card_history() {
    let d = Temp::new();
    d.cli("banco nuevo Norte");
    d.cli("cuenta nueva 1 Ahorros");
    d.cli("tarjeta nueva 1 Visa 500.00 31");
    d.cli("agregar 2026-02 2026-02-02 Cine Ocio 10 Tarjeta #3");
    d.cli("agregar 2026-02 2026-02-10 Pan Comida 2 Cuenta #2");
    d.cli("agregar 2026-02 2026-02-02 Cine Ocio 5 Tarjeta #3 0");
    assert!(d
        .cli("gastos 3")
        .contains("2026-02\t10.00\t5.00\t2026-02-28"));
    api(&d.0, Some("action=category&id=4&name=Teatro")).unwrap();
    assert!(d.cli("listar").contains("Teatro"));
    assert!(api(
        &d.0,
        Some("action=card&id=3&name=Oro&bank=1&limit=1200&cutoff=32")
    )
    .is_err());
    assert!(api(&d.0, Some("action=account&id=&name=X&bank=3")).is_err());
    d.cli("tarjeta 3 1 Oro 900 15");
    assert!(d.cli("listar").contains("Oro"));
    assert!(d.cli("gastos 3").contains("2026-02-15"));
}

#[test]
fn migrate_once() {
    let d = Temp::new();
    let path = d.0.join("transactions.tsv");
    std::fs::write(&path,"8\t2026-02\t2026-02-12\tA\tCasa\t230\tTransaccion\tBanco\t1\t\n9\t2026-02\t2026-02-12\tB\tCasa\t500\tTarjeta\tBanco\t1\t\n").unwrap();
    assert!(d.cli("resumen").contains("7.30"));
    assert!(d.0.join("finanzas.sqlite3").exists());
    std::fs::remove_file(path).unwrap();
    assert!(d.cli("listar").contains("Banco"));
    d.cli("editar 8 2026-02 2026-02-12 Luz Casa 2.30 Transaccion");
    assert!(d.cli("listar").contains("Transaccion\tBanco"));
    d.cli("copiar 2026-02 2026-03");
    let copy = d.cli("listar 2026-03");
    assert!(copy.contains("Transaccion\t\t"));
    assert!(copy.contains("Tarjeta\tBanco"));
    assert!(api(&d.0, None)
        .unwrap()
        .contains(r#""spent":500,"pending":0"#));
}

#[test]
fn rename_preserves_classification_and_edit_moves_expense() {
    let d = Temp::new();
    d.cli("agregar 2026-02 2026-02-02 Luz Casa 10 Tarjeta Visa");
    d.cli("categoria 1 Hogar");
    assert!(api(&d.0, None)
        .unwrap()
        .contains(r#""spent":0,"house":1000"#));
    api(&d.0, Some("action=category&id=1&name=Hogar&house=0")).unwrap();
    assert!(api(&d.0, None)
        .unwrap()
        .contains(r#""spent":1000,"house":0"#));
    api(&d.0,Some("action=save&id=1&month=2026-03&date=2026-02-02&name=Luz&category=Hogar&amount=1250&method=Tarjeta&card=%234&paid=1&notes=")).unwrap();
    let history = d.cli("gastos 4");
    assert!(history.contains("2026-02\t0.00"));
    assert!(history.contains("2026-03\t12.50"));
}

#[test]
fn catalog_errors_rollback() {
    let d = Temp::new();
    let bank = "action=bank&id=&name=O%27Hara";
    api(&d.0, Some(bank)).unwrap();
    let before = api(&d.0, None).unwrap();
    for invalid in [
        bank,
        "action=bank&id=1&name=%09",
        "action=card&id=&name=Visa&bank=1&limit=0&cutoff=10",
        "action=card&id=&name=Visa&bank=1&limit=600&cutoff=0",
        "action=method&id=1&name=Otro",
    ] {
        assert!(api(&d.0, Some(invalid)).is_err());
    }
    assert_eq!(before, api(&d.0, None).unwrap());
}

#[test]
fn manual_savings_balance_is_optional_and_independent_of_expenses() {
    let d = Temp::new();
    d.cli("banco nuevo Norte");
    d.cli("cuenta nueva 1 Ahorros 123.45");
    assert!(d.cli("catalogo").contains("123.45"));
    d.cli("agregar 2027-01 2027-01-01 Pan Comida 5 Cuenta #2");
    d.cli("cuenta 2 1 Fondo");
    assert!(api(&d.0, None).unwrap().contains(r#""balance":12345"#));
    let form = "action=account&id=2&name=Fondo&bank=1&balance=";
    for invalid in ["-1", "1.2", "abc"] {
        assert!(api(&d.0, Some(&format!("{form}{invalid}"))).is_err());
    }
    assert!(d.cli("catalogo").contains("123.45"));
    api(&d.0, Some(&format!("{form}0"))).unwrap();
    assert!(d.cli("catalogo").contains("0.00"));
    api(&d.0, Some(form)).unwrap();
    assert!(d.cli("catalogo").contains("Sin informar"));
}

#[test]
fn payment_sources_exclude_banks() {
    let d = Temp::new();
    d.cli("banco nuevo Norte");
    d.cli("cuenta nueva 1 Reserva");
    for source in ["%231", "Norte"] {
        assert!(api(
            &d.0,
            Some(&FORM.replace("card=&", &format!("card={source}&")))
        )
        .is_err());
    }
    d.cli("agregar 2026-12 2026-12-01 Pan Comida 1 Cuenta Reserva");
    assert!(api(&d.0, None).unwrap().contains(r#""source":"2""#));
}

#[test]
fn installments_rounding_dates_and_payment() {
    let d = Temp::new();
    d.cli("mes 2028-02 3000 800");
    d.cli("agregar 2027-12 2027-12-31 Viaje Ocio 100 Tarjeta Visa 0");
    d.cli("diferir 1 3 1.01");
    assert!(d.cli("listar 2027-12").contains("33.67"));
    assert!(d.cli("listar 2028-02").contains("2028-02-29"));
    assert!(d.cli("resumen 2028-02").contains("3000.00\t800.00"));
    d.cli("pagar 1");
    assert!(api(&d.0, None).unwrap().contains(r#""remaining":6734"#));
    api(&d.0, Some("action=payment&id=2&paid=1")).unwrap();
    d.cli("pagar 3");
    assert!(api(&d.0, None).unwrap().contains(r#""remaining":0"#));
    assert!(d.cli("listar").contains("3/3"));
    assert!(run(&d.0, &["eliminar", "2"].map(String::from)).is_err());
    assert!(run(&d.0, &["deshacer-diferido", "1"].map(String::from)).is_err());
    d.cli("pendiente 2");
    d.cli("pendiente 3");
    d.cli("deshacer-diferido 1");
    assert!(d.cli("listar").contains("100.00"));
    assert_eq!(d.cli("listar").lines().count(), 2);
}

#[test]
fn create_plans_and_reject_invalid_schedules_atomically() {
    for n in [3, 6, 9, 12] {
        let d = Temp::new();
        let form = FORM.replace("amount=150", "amount=10000");
        api(&d.0, Some(&format!("{form}&term={n}&fee=0"))).unwrap();
        with_book(&d.0, |book| {
            assert_eq!(book.rows.len(), n);
            assert_eq!(book.rows.values().map(|r| r.amount).sum::<i64>(), 10000);
            assert_eq!(book.rows.values().filter(|r| r.paid).count(), 1);
            assert_eq!(book.rows[&1].amount, 10000 / n as i64 + 1);
            Ok(String::new())
        })
        .unwrap();
    }
    let d = Temp::new();
    for bad in [
        "term=4",
        "term=6&fee=-1",
        "term=3&fee=abc",
        "term=0",
        "term=1&fee=10",
    ] {
        assert!(api(&d.0, Some(&format!("{FORM}&{bad}"))).is_err());
    }
    for bad in [
        FORM.replace("amount=150", "amount=2"),
        FORM.replace("2026-12", "9999-12"),
    ] {
        assert!(api(&d.0, Some(&format!("{bad}&term=3"))).is_err());
    }
    assert_eq!(d.cli("listar").lines().count(), 1);
}

#[test]
fn copying_excludes_installments_and_preserves_card_history() {
    let d = Temp::new();
    d.cli("agregar 2027-01 2027-01-31 PC Ocio 300 Tarjeta Visa");
    d.cli("diferir 1 3");
    d.cli("agregar 2027-01 2027-01-01 Renta Casa 30 Cuenta");
    d.cli("copiar 2027-01 2027-02");
    assert_eq!(d.cli("listar 2027-02").lines().count(), 3);
    assert!(d.cli("listar 2027-03").contains("2027-03-31"));
    assert!(d.cli("gastos 4").contains("2027-02\t0.00\t100.00"));
    let before = api(&d.0, None).unwrap();
    assert!(run(&d.0, &["diferir", "2", "3"].map(String::from)).is_err());
    assert!(api(&d.0, Some(&FORM.replace("id=&", "id=1&"))).is_err());
    assert_eq!(before, api(&d.0, None).unwrap());
}

#[test]
fn bank_logos_accept_local_png_and_https() {
    let d = Temp::new();
    let logo="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8%2Fx8AAwMCAO%2BnC7sAAAAASUVORK5CYII%3D";
    api(
        &d.0,
        Some(&format!("action=bank&id=&name=Banco&logo={logo}")),
    )
    .unwrap();
    assert!(api(&d.0, None).unwrap().contains("data:image/png;base64,"));
    let link = "https://example.com/logo.png";
    api(
        &d.0,
        Some(&format!("action=bank&id=1&name=Banco&logo={link}")),
    )
    .unwrap();
    for bad in [
        "http://example.com/logo.png",
        "https:///logo",
        "https://user@example.com/logo",
        "javascript:alert(1)",
    ] {
        assert!(api(
            &d.0,
            Some(&format!("action=bank&id=1&name=Banco&logo={bad}"))
        )
        .is_err());
    }
    assert!(api(&d.0, None).unwrap().contains(link));
    api(&d.0, Some("action=bank&id=1&name=Banco&logo=")).unwrap();
    assert!(!api(&d.0, None).unwrap().contains(link));
}

#[test]
fn home_is_independent_and_cannot_be_imported_twice() {
    let d = Temp::new();
    d.cli("agregar 2027-02 2027-02-01 Casa Casa 50 Cuenta");
    let before = d.cli("resumen");
    let stage = d.0.join("stage");
    std::fs::create_dir(&stage).unwrap();
    std::fs::write(
        stage.join("house.tsv"),
        "100000\t30000\t800\t725\tBanco\t1000\n",
    )
    .unwrap();
    std::fs::write(
        stage.join("house_payments.tsv"),
        "0\t2027-01-01\t10000\t150\t1\t\n1\t2027-02-01\t5000\t0\t0\tRevisar\n",
    )
    .unwrap();
    std::fs::write(stage.join("house_estimates.tsv"), "Cocina\t1000\t\textra\n").unwrap();
    import_house(&d.0, &stage).unwrap();
    assert!(d.cli("casa").contains("Falta para la entrada\tUSD 200.00"));
    let json = api(&d.0, Some("action=house-payment&id=1&paid=1")).unwrap();
    assert!(json.contains(r#""entryDue":15000"#));
    assert!(json.contains(r#""loan":70000"#));
    assert!(json.contains(r#""payments":[{"number":0"#));
    assert!(import_house(&d.0, &stage).is_err());
    assert!(d.cli("casa").contains("Abonado\tUSD 150.00"));
    assert_eq!(before, d.cli("resumen"));
}

#[test]
fn change_transaction_and_installment_labels_without_losing_the_schedule() {
    let d = Temp::new();
    api(&d.0, Some(FORM)).unwrap();
    let form = FORM
        .replace("id=&", "id=1&")
        .replace("Otros", "Salud")
        .replace("Efectivo", "Tarjeta");
    api(&d.0, Some(&form)).unwrap();
    assert!(d.cli("listar").contains("Salud\t1.50\tTarjeta"));
    d.cli("diferir 1 3");
    api(
        &d.0,
        Some("action=payment&id=2&paid=0&category=Casa&method=D%C3%A9bito"),
    )
    .unwrap();
    assert!(d.cli("listar 2027-01").contains("Casa\t0.50\tDébito"));
    assert!(d.cli("listar 2027-02").contains("Salud\t0.50\tTarjeta"));
    d.cli("pagar 2");
    assert!(d.cli("listar 2027-01").contains("Casa\t0.50\tDébito"));
    assert!(d.cli("listar 2027-01").contains("2/3"));
}

#[test]
fn monthly_card_statements() {
    let d = Temp::new();
    d.cli("banco nuevo Norte");
    d.cli("tarjeta nueva 1 Visa 500 31");
    d.cli("tarjeta nueva 1 Oro 300 15");
    d.cli("mes 2027-01 100 50");
    d.cli("agregar 2026-12 2026-12-01 Pan Comida 10 Tarjeta #2");
    d.cli("agregar 2026-12 2026-12-02 Pan Comida 2 Tarjeta #2 0");
    let before = api(&d.0, None).unwrap();
    let update = |card, month, amount| {
        api(
            &d.0,
            Some(&format!(
                "action=statement&card={card}&month={month}&amount={amount}"
            )),
        )
    };
    let after = update(2, "2026-12", "1123").unwrap();
    assert_eq!(after.matches(r#""actual":1123"#).count(), 1);
    assert!(d
        .cli("gastos 2")
        .contains("10.00\t2.00\t2026-12-31\t11.23\t1.23"));
    d.cli("real 2 2026-12 0");
    assert!(d.cli("gastos 2").contains("2026-12-31\t0.00\t-10.00"));
    assert!(update(1, "2026-12", "100").is_err());
    assert!(update(2, "2026-11", "100").is_err());
    assert!(update(2, "2026-12", "-1").is_err());
    assert!(api(&d.0, None).unwrap().contains(r#""actual":0"#));
    assert_eq!(update(2, "2026-12", "").unwrap(), before);
}

#[test]
fn holidays_without_accounting_months() {
    let d = Temp::new();
    d.cli("feriado nuevo Local Ciudad 2028-02-29 2028-02-29");
    let before = api(&d.0, None).unwrap();
    for end in ["2028-02-28", "2028-02-30"] {
        assert!(api(
            &d.0,
            Some(&format!(
                "action=holiday&id=1&name=X&description=Y&start=2028-02-29&end={end}"
            ))
        )
        .is_err());
    }
    assert_eq!(before, api(&d.0, None).unwrap());
    api(
        &d.0,
        Some("action=holiday&id=1&name=Local&description=Ciudad&start=2027-12-31&end=2028-01-02"),
    )
    .unwrap();
    assert!(d
        .cli("feriados")
        .contains("Local\tCiudad\t2027-12-31\t2028-01-02"));
    assert!(api(&d.0, Some("action=delete-holiday&id=1"))
        .unwrap()
        .contains(r#""holidays":[]"#));
}

#[test]
fn fixed_expenses_use_existing_and_new_months_once() {
    let d = Temp::new();
    d.cli("mes 2027-02 500 200");
    let body="action=fixed&id=&month=2027-01&start=2027-01-31&end=2027-04-29&name=Internet&category=Servicios&method=Tarjeta&card=&amount=1500&notes=";
    let json = api(&d.0, Some(body)).unwrap();
    assert!(json.contains("2027-02-28"));
    assert_eq!(json.matches(r#""fixed":1"#).count(), 2);
    d.cli("mes 2027-03 0 0");
    d.cli("mes 2027-03 123 0");
    d.cli("mes 2027-04 0 0");
    assert_eq!(d.cli("listar").matches("Internet").count(), 3);
    assert!(d.cli("listar").contains("2027-03-31"));
    assert!(api(&d.0, Some(&body.replace("2027-04-29", "2027-01-30"))).is_err());
    assert!(api(&d.0, Some("action=repeat&id=1&end=")).is_err());
    d.cli("pagar 2");
    api(&d.0, Some("action=stop-fixed&id=1&month=2027-02")).unwrap();
    let rows = d.cli("listar");
    assert!(rows.contains("2027-01-31"));
    assert!(rows.contains("2027-02-28"));
    assert!(!rows.contains("2027-03-31"));
    assert!(!d.cli("fijos").contains("Internet"));
}

#[test]
fn fixed_and_installments_coexist_without_copying_twice() {
    let d = Temp::new();
    d.cli("agregar 2027-01 2027-01-09 Luz Hogar 10 Cash");
    d.cli("pendiente 1");
    api(&d.0, Some("action=repeat&id=1&end=")).unwrap();
    assert_eq!(d.cli("listar").matches("Luz").count(), 1);
    assert!(run(&d.0, &["diferir", "1", "3"].map(String::from)).is_err());
    d.cli("agregar 2027-01 2027-01-20 Mesa Hogar 30 Cash");
    d.cli("diferir 2 3");
    assert!(api(&d.0, Some("action=repeat&id=2&end=")).is_err());
    assert_eq!(d.cli("listar").matches("Luz").count(), 3);
    d.cli("agregar 2027-01 2027-01-05 Pan Comida 3 Cash");
    d.cli("copiar 2027-01 2027-02");
    assert_eq!(d.cli("listar 2027-02").matches("Luz").count(), 1);
    d.cli("eliminar 1");
    d.cli("mes 2027-01 0 0");
    assert!(!d.cli("listar 2027-01").contains("Luz"));
    d.cli("mes 2027-04 0 0");
    assert!(d.cli("listar 2027-04").contains("Luz"));
    let json=api(&d.0,Some("action=fixed&id=&start=&end=&month=2027-04&name=Agua&category=&method=&card=&amount=100&notes=")).unwrap();
    assert!(json.contains("2027-04-01"));
}

#[test]
fn fixed_charge_day_is_independent_of_start() {
    let d = Temp::new();
    d.cli("mes 2028-02 0 0");
    let body="action=fixed&id=&start=2028-01-20&chargeDay=15&end=2028-04-20&name=Luz&category=&method=&card=&amount=500&notes=";
    api(&d.0, Some(body)).unwrap();
    assert!(!d.cli("listar").contains("2028-01-15"));
    assert!(d.cli("listar").contains("2028-02-15"));
    d.cli("mes 2028-03 0 0");
    d.cli("mes 2028-04 0 0");
    d.cli("fijo cobro 1 31");
    let rows = d.cli("listar");
    assert!(
        rows.contains("2028-01-31") && rows.contains("2028-02-29") && rows.contains("2028-03-31")
    );
    assert!(!rows.contains("2028-04-30"));
    d.cli("pagar 2");
    api(&d.0, Some("action=charge-day&id=1&chargeDay=10")).unwrap();
    let rows = d.cli("listar");
    assert!(
        rows.contains("2028-02-29") && rows.contains("2028-03-10") && rows.contains("2028-04-10")
    );
    assert!(api(&d.0, Some("action=charge-day&id=1&chargeDay=32")).is_err());
    assert!(api(&d.0, Some(&body.replace("2028-04-20", "2028-01-30"))).is_err());
    assert_eq!(rows, d.cli("listar"));
}

#[test]
fn vat_is_rounded_once_and_preserved_when_settings_change() {
    let d = Temp::new();
    assert_eq!(d.cli("iva"), "IVA 15.00 %");
    let form = format!("{FORM}&vatRate=1500");
    let json = api(&d.0, Some(&form)).unwrap();
    assert!(json.contains(r#""spent":173"#));
    assert!(json.contains(r#""vat":{"rate":1500,"base":150}"#));
    api(&d.0, Some("action=settings&vatRate=1250")).unwrap();
    assert_eq!(d.cli("iva"), "IVA 12.50 %");
    d.cli("editar 1 2026-12 2026-12-01 Café Otros 1.73 Efectivo");
    assert!(api(&d.0, None)
        .unwrap()
        .contains(r#""vat":{"rate":1500,"base":150}"#));
    assert!(api(&d.0, Some("action=settings&vatRate=10001")).is_err());
    assert!(api(&d.0, Some(&form)).is_err());
    let edit = form.replace("id=&", "id=1&");
    let json = api(&d.0, Some(&edit)).unwrap();
    assert!(json.contains(r#""spent":173"#));
    let json = api(&d.0, Some(&edit.replace("&vatRate=1500", ""))).unwrap();
    assert!(json.contains(r#""spent":150"#));
    assert!(json.contains(r#""vat":null"#));
    let json = api(&d.0, Some(&form.replace("1500", "1250"))).unwrap();
    assert!(json.contains(r#""spent":319"#));
}

#[test]
fn vat_is_included_before_splitting_or_repeating() {
    let d = Temp::new();
    api(&d.0, Some(&format!("{FORM}&vatRate=1500&term=3"))).unwrap();
    with_book(&d.0, |b| {
        assert_eq!(b.rows.values().map(|r| r.amount).sum::<i64>(), 173);
        Ok(String::new())
    })
    .unwrap();
    d.cli("deshacer-diferido 1");
    let json = api(&d.0, Some("action=repeat&id=1&end=")).unwrap();
    assert_eq!(json.matches(r#""vat":{"rate":1500,"base":150}"#).count(), 3);
    d.cli("iva 12");
    d.cli("mes 2027-03 0 0");
    assert!(d.cli("listar 2027-03").contains("1.73"));
}

#[test]
fn accounting_periods_are_inclusive_and_preserve_assignments() {
    let d = Temp::new();
    d.cli("agregar 2026-11 2026-11-24 Antes Otros 1 Cash");
    d.cli("agregar 2026-11 2026-11-25 Inicio Otros 2 Cash");
    d.cli("agregar 2026-12 2026-12-24 Fin Otros 3 Cash");
    d.cli("agregar 2026-12 2026-12-25 Siguiente Otros 4 Cash");
    let form =
        "action=month&month=2026-12&income=12300&budget=5000&start=2026-11-25&end=2026-12-24";
    let json = api(&d.0, Some(form)).unwrap();
    assert!(json.contains(r#""month":"2026-12","start":"2026-11-25","end":"2026-12-24""#));
    d.cli("mes 2027-01 0 0 2026-12-25 2027-01-24");
    let dec = d.cli("listar 2026-12");
    assert!(
        dec.contains("Inicio")
            && dec.contains("Fin")
            && !dec.contains("Antes")
            && !dec.contains("Siguiente")
    );
    assert!(d.cli("listar 2027-01").contains("Siguiente"));
    d.cli("mes 2026-12 100 0");
    let before = api(&d.0, None).unwrap();
    assert!(before.contains(r#""end":"2026-12-24","income":10000,"budget":0,"spent":500"#));
    for bad in ["2026-12-25", "2026-11-24", "2026-11-31"] {
        assert!(api(&d.0, Some(&form.replace("2026-12-24", bad))).is_err());
        assert_eq!(api(&d.0, None).unwrap(), before);
    }
    api(&d.0, Some(&form.replace("2026-11-25", "2026-11-26"))).unwrap();
    assert!(d.cli("listar 2026-11").contains("Inicio"));
}

#[test]
fn charges_use_the_day_within_the_accounting_range() {
    let d = Temp::new();
    d.cli("mes 2028-02 0 0 2028-01-25 2028-02-24");
    d.cli("mes 2028-03 0 0 2028-02-25 2028-03-24");
    let fixed="action=fixed&id=&month=2028-02&start=&end=&chargeDay=31&name=Agua&category=&method=&card=&amount=100&notes=";
    api(&d.0, Some(fixed)).unwrap();
    assert!(d.cli("listar 2028-02").contains("2028-01-31"));
    assert!(d.cli("listar 2028-03").contains("2028-02-29"));
    d.cli("fijo cobro 1 12");
    assert!(d.cli("listar 2028-02").contains("2028-02-12"));
    assert!(d.cli("listar 2028-03").contains("2028-03-12"));
    let tx = FORM
        .replace("2026-12-01", "2028-01-28")
        .replace("2026-12", "2028-02");
    api(&d.0, Some(&format!("{tx}&term=3"))).unwrap();
    assert!(d.cli("listar 2028-03").contains("2028-02-28"));
    d.cli("mes 2028-04 0 0 2028-03-25 2028-04-24");
    assert!(d.cli("listar 2028-04").contains("2028-03-28"));
}

#[test]
fn future_projects_move_once_and_only_to_a_valid_period() {
    let d = Temp::new();
    let post = |body: &str| api(&d.0, Some(body));
    post("action=project&id=&name=Viaje").unwrap();
    post("action=project&id=1&name=Viaje+a+Canad%C3%A1").unwrap();
    let item="action=projection&project=1&id=&name=Vuelo&amount=30050&category=Viajes&method=Tarjeta&notes=Ida";
    let json = post(item).unwrap();
    assert!(json.contains(r#""months":[],"transactions":[]"#));
    assert!(json.contains(
        r#""projects":[{"id":1,"name":"Viaje a Canadá","items":[{"id":1,"name":"Vuelo""#
    ));
    post("action=projection&project=1&id=1&name=Vuelo&amount=30000&category=Viajes&method=Tarjeta&notes=Ida").unwrap();
    post("action=projection&project=1&id=&name=Hotel&amount=20000").unwrap();
    post("action=projection&project=1&id=&name=Comida&amount=5012").unwrap();
    let one = "action=move-projections&project=1&id=1&month=2027-01&date=2026-12-25";
    assert!(post(one).is_err());
    d.cli("mes 2027-01 1000 500 2026-12-25 2027-01-24");
    d.cli("mes 2027-02 1000 500 2027-01-25 2027-02-24");
    assert!(post(&one.replace("12-25", "12-24")).is_err());
    assert!(post(&one.replace("project=1", "project=2")).is_err());
    let json = post(one).unwrap();
    assert!(json.contains(r#""spent":0,"house":0,"pending":30000"#));
    assert!(json.contains(r#""name":"Vuelo","category":"Viajes","amount":30000,"method":"Tarjeta","card":"","paid":false,"notes":"Viaje a Canadá · Ida""#));
    assert!(post(one).is_err());
    let all = "action=move-projections&project=1&id=&month=2027-02&date=2027-01-25";
    let json = post(all).unwrap();
    assert!(json.contains(r#""pending":25012"#));
    assert!(json.contains(r#""items":[]"#));
    assert!(post(all).is_err());
    post("action=delete-project&id=1").unwrap();
    assert!(d.cli("listar 2027-02").contains("Hotel"));
    assert!(d.cli("listar 2027-01").contains("Vuelo"));
}

#[test]
fn failed_move_preserves_the_whole_project() {
    let d = Temp::new();
    let post = |body: &str| api(&d.0, Some(body));
    post(FORM).unwrap();
    post("action=project&id=&name=Prueba").unwrap();
    post("action=projection&project=1&name=Uno&amount=1").unwrap();
    let before = post("action=projection&project=1&name=Dos&amount=9007199254740990").unwrap();
    let all = "action=move-projections&project=1&id=&month=2026-12&date=2026-12-01";
    assert!(post(all).is_err());
    assert_eq!(before, api(&d.0, None).unwrap());
    post("action=delete-projection&project=1&id=2").unwrap();
    assert!(post(all).unwrap().contains(r#""pending":1"#));
}

#[test]
fn projection_parts_sum_and_keep_optional_links_after_transfer() {
    let d = Temp::new();
    let post = |body: &str| api(&d.0, Some(body));
    post("action=project&id=&name=Viaje").unwrap();
    let details="parts=2&partName0=Vuelo&partAmount0=10025&partLinks0=https://example.org/a%3Fx%3D1%26y%3D2%0Ahttps://example.org/b&partName1=Taxi&partAmount1=500&partLinks1=";
    let form = format!("action=projection&project=1&id=&name=Transporte&amount=1&{details}");
    let saved = post(&form).unwrap();
    assert!(saved.contains(r#""name":"Transporte","amount":10525"#));
    let breakdown = r#""details":[{"name":"Vuelo","amount":10025,"links":["https://example.org/a?x=1&y=2","https://example.org/b"]},{"name":"Taxi","amount":500,"links":[]}]"#;
    assert!(saved.contains(breakdown));
    let edit = form.replace("id=&", "id=1&");
    for invalid in [
        edit.replace("https://example.org/b", "javascript:alert(1)"),
        edit.replace(
            "https://example.org/b",
            concat!("https://me:", "pass@example.org"),
        ),
        edit.replace("Taxi", ""),
        edit.replace("=500&", "=0&"),
    ] {
        assert!(post(&invalid).is_err());
        assert_eq!(api(&d.0, None).unwrap(), saved);
    }
    let edited = post(
        &edit
            .replace("500&", "750&")
            .replace("%0Ahttps://example.org/b", ""),
    )
    .unwrap();
    assert!(edited.contains(r#""name":"Transporte","amount":10775"#));
    assert!(!edited.contains("example.org/b"));
    post(&edit).unwrap();
    d.cli("mes 2027-01 0 0");
    let moved =
        post("action=move-projections&project=1&id=1&month=2027-01&date=2027-01-02").unwrap();
    assert!(moved.contains(breakdown));
    assert!(moved.contains(r#""pending":10525"#));
    assert!(moved.contains(r#""items":[]"#));
}

#[test]
fn projected_dates_are_optional_and_validated() {
    let d = Temp::new();
    let post = |body: &str| api(&d.0, Some(body));
    post("action=project&id=&name=Viaje").unwrap();
    let item = "action=projection&id=&project=1&name=Visa&amount=10000";
    assert!(post(item).unwrap().contains(r#""plannedDate":null"#));
    let edit = item.replace("id=&", "id=1&") + "&plannedDate=";
    assert!(post(&(edit.clone() + "2027-02-29")).is_err());
    post(&(edit.clone() + "2028-02-29")).unwrap();
    let saved = api(&d.0, None).unwrap();
    assert!(saved.contains(r#""plannedDate":"2028-02-29""#));
    assert!(saved.contains(r#""months":[],"transactions":[]"#));
    assert!(post(&edit).unwrap().contains(r#""plannedDate":null"#));
}
