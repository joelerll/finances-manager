"""Importa el libro de gastos local utilizando los resultados guardados de Excel."""
import argparse
from datetime import date, timedelta
from decimal import Decimal, ROUND_HALF_UP
from pathlib import Path
import posixpath
import re
from xml.etree import ElementTree as ET
from zipfile import ZipFile


def cents(value):
    return int((Decimal(value) * 100).to_integral_value(rounding=ROUND_HALF_UP))


def excel_date(value):
    return (date(1899, 12, 30) + timedelta(days=int(Decimal(value)))).isoformat()


def sheet_rows(xml, strings):
    rows = {}
    for row in xml.findall(".//{*}sheetData/{*}row"):
        fields = {}
        for cell in row.findall("{*}c"):
            kind = cell.get("t")
            value = cell.findtext("{*}v")
            if kind == "inlineStr":
                value = "".join(cell.find("{*}is").itertext())
            elif kind == "s" and value:
                value = strings[int(value)]
            if value:
                col = cell.get("r").rstrip("0123456789")
                fields[col] = re.sub(r"[\t\r\n]+", " ", value).strip()
        if fields:
            rows[int(row.get("r"))] = fields
    return rows


def read_sheets(book):
    with ZipFile(book) as z:
        def xml(path):
            return ET.fromstring(z.read(path))

        strings = []
        if "xl/sharedStrings.xml" in z.namelist():
            strings = ["".join(s.itertext()) for s in xml("xl/sharedStrings.xml")]
        targets = {r.get("Id"): r.get("Target") for r in xml("xl/_rels/workbook.xml.rels")}
        sheets = {}
        for sheet in xml("xl/workbook.xml").find("{*}sheets"):
            name = sheet.get("name").casefold()
            if name not in ("casa","ahorros") and "gasto_m" not in name and "plantilla" not in name:
                continue
            key = sheet.get("{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id")
            path = posixpath.normpath(posixpath.join("/xl", targets[key])).lstrip("/")
            sheets[name] = sheet_rows(xml(path), strings)
        return sheets


def movements(month, rows):
    # La columna A conserva la fecha real, incluso fuera del mes contable G1.
    for number, row in rows.items():
        if number <= 4:
            continue
        if row.get("A", "").casefold() == "total":
            break
        if not row.get("G") or not row.get("C") or row.get("B") not in ("0", "1"):
            continue
        amount = cents(row["G"])
        if amount:
            yield (month, excel_date(row["A"]), row["C"], row.get("D") or "Sin categoría",
                   amount, row.get("H", ""), row.get("I", ""), row["B"], row.get("J", ""))


def write_tsv(path, records):
    with path.open("x", encoding="utf-8") as out:
        for record in records:
            print(*record, sep="\t", file=out)


def export_house(rows, dest):
    # Celdas de hipótesis, abonos y extras de la hoja Casa.
    config = rows[3]
    rate = config["K"].strip()
    percent = Decimal(rate.rstrip("%")) * (1 if rate.endswith("%") else 100)
    write_tsv(dest / "house.tsv", [[
        cents(config["G"]), cents(config["H"]), cents(config["J"]),
        cents(percent), config["L"], cents(rows[7]["H"])
    ]])
    payments, estimates = [], []
    for n, row in sorted(rows.items()):
        if row.get("A") in ("0", "1") and row.get("C") and row.get("D"):
            payments.append([int(Decimal(row["B"])), excel_date(row["C"]), cents(row["D"]),
                             cents(row.get("E", "0")), row["A"], row.get("F", "")])
        elif n > 40 and row.get("C") and row.get("D"):
            estimates.append([row["D"], "", excel_date(row["C"]), "future"])
        if 8 <= n <= 18 and row.get("G"):
            # La fórmula H7 suma I9:I18, dejando I8 fuera del subtotal.
            estimates.append([row["G"], cents(row["I"]) if row.get("I") else "",
                              row.get("H", ""), "extra" if n >= 9 else "outside"])
    write_tsv(dest / "house_payments.tsv", payments)
    write_tsv(dest / "house_estimates.tsv", estimates)


def import_book(book, dest):
    sheets = read_sheets(book)
    house = sheets.pop("casa", None)
    income = {}
    for number, row in sheets.pop("ahorros").items():
        if number >= 4 and row.get("A") and row.get("C"):
            month = excel_date(row["C"])[:7]
            income[month] = cents(Decimal(row["D"]) + Decimal(row.get("E", "0")))

    periods = {}
    for name, rows in sheets.items():
        month = excel_date(rows[1]["G"])[:7]
        if month in periods:
            raise ValueError(f"Período duplicado en {name}: {month}")
        periods[month] = rows
    if not periods:
        raise ValueError("No se encontraron hojas de gastos mensuales")

    months, transactions = [], []
    for month, rows in sorted(periods.items()):
        months.append((month, income[month], cents(rows[1]["B"])))
        for record in movements(month, rows):
            transactions.append((len(transactions) + 1, *record))

    dest.mkdir(parents=True, exist_ok=True)
    for filename in ("months.tsv", "transactions.tsv"):
        if (dest / filename).exists():
            raise FileExistsError(dest / filename)
    if house:
        export_house(house, dest)
    write_tsv(dest / "months.tsv", months)
    write_tsv(dest / "transactions.tsv", transactions)
    return len(months), len(transactions)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("libro", type=Path)
    parser.add_argument("directorio", type=Path)
    parser.add_argument("--solo-casa", action="store_true")
    args = parser.parse_args()
    try:
        if args.solo_casa:
            house = read_sheets(args.libro).get("casa")
            if not house:
                parser.error("No se encontró la hoja Casa.")
            args.directorio.mkdir(parents=True, exist_ok=True)
            export_house(house, args.directorio)
            parser.exit()
        count, total = import_book(args.libro, args.directorio)
    except FileExistsError as error:
        parser.error(f"Ya existe {error}. Elige otro directorio para conservar los cambios.")
    print(f"Se importaron {count} meses y {total} movimientos.")
