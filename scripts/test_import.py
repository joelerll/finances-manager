import os
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from zipfile import ZipFile

from import_xlsx import import_book, read_sheets, cents


def records(path):
    return [line.split("\t") for line in path.read_text(encoding="utf-8").splitlines()]


class ImportTests(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.dest = self.root / "data"

    def test_cutoff_bonus_rounding_and_subtotals(self):
        book = self.root / "test.xlsx"
        with ZipFile(book, "w") as z:
            z.writestr("xl/workbook.xml", """
                <workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
                  <sheets>
                    <sheet name="plantilla_gasto_mensual" r:id="x"/>
                    <sheet name="Ahorros" r:id="y"/>
                  </sheets>
                </workbook>""")
            z.writestr("xl/_rels/workbook.xml.rels", """
                <Relationships>
                  <Relationship Id="y" Target="worksheets/income.xml"/>
                  <Relationship Id="x" Target="/xl/worksheets/january.xml"/>
                </Relationships>""")
            z.writestr("xl/worksheets/income.xml", """
                <worksheet><sheetData><row r="4">
                  <c r="A4"><v>1</v></c><c r="C4"><v>46388</v></c>
                  <c r="D4"><v>100</v></c><c r="E4"><v>25.50</v></c>
                </row></sheetData></worksheet>""")
            z.writestr("xl/worksheets/january.xml", """
                <worksheet><sheetData>
                  <row r="1"><c r="B1"><v>20</v></c><c r="G1"><v>46388</v></c></row>
                  <row r="5">
                    <c r="A5"><v>46387</v></c><c r="B5" t="b"><v>0</v></c>
                    <c r="C5" t="inlineStr"><is><t>Café&#9;local</t></is></c>
                    <c r="G5"><f>2*0.5025</f><v>1.005</v></c>
                    <c r="J5" t="inlineStr"><is><t>dos&#10;líneas</t></is></c>
                  </row>
                  <row r="6"><c r="C6" t="str"><v>Sin monto</v></c></row>
                  <row r="7"><c r="A7" t="str"><v>TOTAL</v></c><c r="G7"><v>1.005</v></c></row>
                </sheetData></worksheet>""")
        import_book(book, self.dest)
        self.assertEqual(records(self.dest / "months.tsv"), [["2027-01", "12550", "2000"]])
        self.assertEqual(records(self.dest / "transactions.tsv"), [
            ["1", "2027-01", "2026-12-31", "Café local", "Sin categoría",
             "101", "", "", "0", "dos líneas"]])
        with self.assertRaises(FileExistsError):
            import_book(book, self.dest)

    def test_local_book(self):
        book = os.getenv("FINANZAS_TEST_XLSX")
        if not book:
            self.skipTest("Libro privado no disponible")
        book = Path(book)
        import_book(book, self.dest)
        months = records(self.dest / "months.tsv")
        periods = ("2026-11", "2026-12", "2027-01")
        self.assertEqual([row[0] for row in months], list(periods))
        tx = records(self.dest / "transactions.tsv")
        self.assertEqual(len(tx), 70)
        sheets = read_sheets(book)
        home = sheets.pop("casa")
        payments = records(self.dest / "house_payments.tsv")
        self.assertEqual(sum(int(r[2]) for r in payments), cents(home[38]["D"]))
        self.assertEqual(sum(int(r[2]) for r in payments if r[4]=="1" and r[0]!="0"), cents(home[5]["H"]))
        estimates = records(self.dest / "house_estimates.tsv")
        self.assertEqual(sum(int(r[1] or 0) for r in estimates if r[3]=="extra"), cents(home[7]["H"]))
        income = sheets.pop("ahorros")
        for index, (month, salary, budget) in enumerate(months):
            sheet = next(s for s in sheets.values()
                         if s[1]["G"] == income[17 + index]["C"])
            self.assertEqual(int(salary), cents(income[17 + index]["D"]))
            self.assertEqual(int(budget), cents(sheet[1]["B"]))
            # Comparar con las fórmulas de Excel sin guardar cifras privadas.
            spent = cents(sheet[3]["F"])
            house = cents(sheet[3]["G"]) if month != "2027-01" else 0
            total = next(cents(row["G"]) for row in sheet.values() if row.get("A") == "TOTAL")
            pending = total - spent - house
            totals = [0, 0, 0]
            for row in tx:
                if row[1] == month:
                    group = 2 if row[8] == "0" else int(row[4] == "Casa")
                    totals[group] += int(row[5])
            self.assertEqual(totals, [spent, house, pending])
