"""Checks the Day 19 report without Krishiv: plain Python over the CSV export."""
import csv
from collections import defaultdict

orders, revenue = defaultdict(int), defaultdict(float)
with open("data/orders.csv", newline="") as f:
    for r in csv.DictReader(f):
        if r["region"] == "East" and r["order_date"] >= "2026-10-01":
            p = r["product"]
            orders[p] += 1
            revenue[p] += int(r["quantity"]) * float(r["unit_price"]) * (1 - float(r["discount"]))
for p in sorted(revenue, key=revenue.get, reverse=True):
    print(f"{p:<10} {orders[p]:>6} {revenue[p]:>14.2f}")
