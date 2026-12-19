"""Synthetic sales data for the Krishiv Rust series (deterministic, no real people)."""
import csv, random, sys
from datetime import date, timedelta

out = sys.argv[1]
rows = int(sys.argv[2]) if len(sys.argv) > 2 else 10000
rng = random.Random(42)
regions = ["North", "South", "East", "West"]
products = [("Laptop", 899.0), ("Phone", 499.0), ("Headphones", 79.0), ("Monitor", 229.0), ("Keyboard", 49.0)]
start = date(2026, 1, 1)
with open(out, "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["order_id", "order_date", "region", "product", "quantity", "unit_price"])
    for i in range(1, rows + 1):
        p, price = rng.choice(products)
        w.writerow([i, (start + timedelta(days=rng.randrange(365))).isoformat(),
                    rng.choice(regions), p, rng.randint(1, 5), price])
