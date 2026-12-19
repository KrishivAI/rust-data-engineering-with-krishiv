"""Synthetic 'nightly export' for Day 3: 100,000 orders with planted mess (deterministic, no real people).

Usage: python3 make_messy_orders.py data/orders_export.csv
Planted problems (on separate rows, so the counts add up exactly):
  1,500 rows  region with stray spaces or the wrong case   -> fixed, kept
    150 rows  unit_price empty                             -> dropped
     50 rows  unit_price "N/A"                             -> dropped
    120 rows  quantity 0 or negative                       -> dropped
     80 rows  order_date not a date                        -> dropped
"""
import csv, random, sys
from datetime import date, timedelta

out = sys.argv[1]
ROWS = 100_000
rng = random.Random(3)
regions = ["North", "South", "East", "West"]
products = [("Laptop", 899.0), ("Phone", 499.0), ("Headphones", 79.0), ("Monitor", 229.0), ("Keyboard", 49.0)]
start = date(2026, 1, 1)

idx = rng.sample(range(ROWS), 1500 + 150 + 50 + 120 + 80)
plan = {}
for kind, n in [("region", 1500), ("price_empty", 150), ("price_na", 50), ("qty", 120), ("date", 80)]:
    for _ in range(n):
        plan[idx.pop()] = kind

with open(out, "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["order_id", "order_date", "region", "product", "quantity", "unit_price"])
    for i in range(ROWS):
        p, price = rng.choice(products)
        row = [i + 1, (start + timedelta(days=rng.randrange(365))).isoformat(),
               rng.choice(regions), p, rng.randint(1, 5), price]
        kind = plan.get(i)
        if kind == "region":
            r = row[2]
            row[2] = rng.choice([f"  {r}", f"{r.upper()} ", r.lower(), f" {r.lower()}  "])
        elif kind == "price_empty":
            row[5] = ""
        elif kind == "price_na":
            row[5] = "N/A"
        elif kind == "qty":
            row[4] = rng.choice([0, -1, -2])
        elif kind == "date":
            row[1] = rng.choice(["", "unknown", "2026-13-01"])
        w.writerow(row)
