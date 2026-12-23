import contextlib
import io
import os
import tempfile
import unittest

import reports

HEADER = "date,region,product,customer,quantity,price,status\n"
ORDERS = HEADER + (
    "2024-01-03,North,Desk lamp,anna@alder.example,2,24.90,sold\n"
    "2024-01-19,South,Office chair,boris@birch.example,1,139.00,sold\n"
    "2024-02-07,North,Marker set,anna@alder.example,4,7.25,sold\n"
    "2024-02-21,East,Desk lamp,carla@cedar.example,3,24.90,sold\n"
)


class RegionReport(unittest.TestCase):
    def test_text(self):
        self.assertEqual(
            reports.region_report(ORDERS),
            "Sales by region\n"
            "===============\n"
            "Region  Orders  Quantity  Amount   Share\n"
            "South        1         1  139.00   47.5%\n"
            "North        2         6   78.80   26.9%\n"
            "East         1         3   74.70   25.5%\n"
            "Total        4        10  292.50  100.0%\n",
        )

    def test_csv(self):
        self.assertEqual(
            reports.region_report(ORDERS, style="csv").splitlines()[:2],
            ["region,orders,quantity,amount,share", "South,1,1,139.00,47.5%"],
        )

    def test_bad_quantity(self):
        with self.assertRaises(reports.ReportError) as caught:
            reports.region_report(HEADER + "2024-01-03,North,Lamp,a@b.example,two,1.00,sold\n")
        self.assertEqual(str(caught.exception), "line 2: bad quantity 'two'")

    def test_wrong_header(self):
        with self.assertRaises(reports.ReportError):
            reports.region_report("date,region\n")


class ProductReport(unittest.TestCase):
    def test_best_seller_first(self):
        lines = reports.product_report(ORDERS).splitlines()
        self.assertEqual(lines[0], "Sales by product")
        self.assertTrue(lines[3].startswith("Desk lamp"))

    def test_limit(self):
        lines = reports.product_report(ORDERS, limit=1).splitlines()
        self.assertEqual(lines[-1], "(2 more)")


class CustomerReport(unittest.TestCase):
    def test_in_order_of_the_alphabet(self):
        lines = reports.customer_report(ORDERS, style="csv").splitlines()
        self.assertEqual(lines[0], "customer,orders,items,spent,share")
        self.assertEqual(
            [line.split(",")[0] for line in lines[1:]],
            ["anna@alder.example", "boris@birch.example", "carla@cedar.example"],
        )


class MonthReport(unittest.TestCase):
    def test_csv(self):
        self.assertEqual(
            reports.month_report(ORDERS, style="csv"),
            "month,orders,quantity,amount,share\n"
            "2024-01,2,3,188.80,64.5%\n"
            "2024-02,2,7,103.70,35.5%\n"
            "Total,4,10,292.50,100.0%\n",
        )


class CommandLine(unittest.TestCase):
    def test_report_to_the_screen(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "orders.csv")
            with open(path, "w", encoding="utf-8") as target:
                target.write(ORDERS)
            screen = io.StringIO()
            with contextlib.redirect_stdout(screen):
                code = reports.main(["region", path])
        self.assertEqual(code, 0)
        self.assertEqual(screen.getvalue(), reports.region_report(ORDERS))

    def test_missing_file(self):
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(reports.main(["region", "/nowhere/orders.csv"]), 2)


if __name__ == "__main__":
    unittest.main()
