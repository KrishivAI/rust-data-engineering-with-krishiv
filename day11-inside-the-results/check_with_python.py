"""Cross-check for Day 11: units and revenue per product, computed without Krishiv."""
import csv
from collections import defaultdict

units, revenue = defaultdict(int), defaultdict(float)
with open("data/sales.csv", newline="") as f:
    for row in csv.DictReader(f):
        q = int(row["quantity"])
        units[row["product"]] += q
        revenue[row["product"]] += q * float(row["unit_price"])
for product in sorted(revenue, key=revenue.get, reverse=True):
    print(product, units[product], round(revenue[product], 2))
print("total_units", sum(units.values()))
