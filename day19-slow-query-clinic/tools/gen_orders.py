"""Synthetic order history for Day 19 (deterministic, no real people).

Usage: python3 tools/gen_orders.py data/orders.csv [rows]
Default 5,000,000 rows, one year of orders (2026), four regions, 11 columns.
"""
import csv, random, sys
from datetime import date, timedelta

out = sys.argv[1]
ROWS = int(sys.argv[2]) if len(sys.argv) > 2 else 5_000_000
rng = random.Random(19)
regions = ["North", "South", "East", "West"]
products = [("Laptop", "Computers", 899.0), ("Phone", "Mobile", 499.0), ("Headphones", "Audio", 79.0),
            ("Monitor", "Computers", 229.0), ("Keyboard", "Accessories", 49.0), ("Tablet", "Mobile", 329.0),
            ("Speaker", "Audio", 119.0), ("Mouse", "Accessories", 25.0)]
channels = ["web", "app", "store"]
start = date(2026, 1, 1)
days = [(start + timedelta(days=d)).isoformat() for d in range(365)]

with open(out, "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["order_id", "order_date", "region", "store_id", "customer_id", "product",
                "category", "quantity", "unit_price", "discount", "channel"])
    for i in range(ROWS):
        p, cat, price = products[rng.randrange(8)]
        w.writerow([i + 1, days[rng.randrange(365)], regions[rng.randrange(4)], rng.randrange(1, 41),
                    rng.randrange(1, 50_001), p, cat, rng.randint(1, 5), price,
                    rng.choice((0.0, 0.0, 0.0, 0.05, 0.1)), channels[rng.randrange(3)]])
