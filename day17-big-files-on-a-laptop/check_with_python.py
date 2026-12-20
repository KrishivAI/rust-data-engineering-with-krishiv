"""Independent check: count West-region rows with plain Python (no Krishiv)."""
import csv

with open("data/big_sales.csv", newline="") as f:
    west = sum(1 for row in csv.DictReader(f) if row["region"] == "West")
with open("out/west_orders.csv", newline="") as f:
    written = sum(1 for _ in f) - 1  # minus the header line
print(f"West rows in input: {west}  rows in export: {written}")
