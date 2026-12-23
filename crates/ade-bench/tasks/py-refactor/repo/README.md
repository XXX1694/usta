# reports

`reports.py` turns an order file into one of four reports.

```
python3 reports.py region data/orders.csv
python3 reports.py product data/orders.csv --limit 5
python3 reports.py customer data/orders.csv --style csv --output customers.csv
python3 reports.py month - < data/orders.csv
```

An order file is a CSV file with exactly this header:

```
date,region,product,customer,quantity,price,status
```

`status` is `sold`, `returned` or `cancelled`. Prices are in one currency.

The same reports can be made from Python: `region_report`, `product_report`,
`customer_report` and `month_report` take the text of an order file, an optional
`limit` and a `style` (`"text"` or `"csv"`) and return the report as a string. They
raise `ReportError` when the file or an option is wrong.

The accounting department reads the output of all four reports with its own scripts,
so the output is an interface: spaces, order and digits matter.

Tests: `python3 -m unittest`
