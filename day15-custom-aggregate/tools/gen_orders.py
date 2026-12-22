"""Synthetic order lines for Day 15 (deterministic, no real people or companies).

Each row is one order: its region, product, net revenue and the discount it got.
Discount habits differ by region on purpose, so the plain average and the
revenue-weighted average tell different stories.
"""
import csv, random, sys

out = sys.argv[1]
rows = int(sys.argv[2]) if len(sys.argv) > 2 else 20000
rng = random.Random(15)
products = [("Laptop", 899.0), ("Phone", 499.0), ("Monitor", 229.0), ("Headphones", 79.0), ("Keyboard", 49.0)]
# (big-order discount range, small-order discount range) per region
habits = {
    "North": ((0.10, 0.16), (0.00, 0.06)),   # volume deals on big orders
    "South": ((0.04, 0.08), (0.04, 0.10)),   # steady
    "East":  ((0.06, 0.10), (0.02, 0.08)),
    "West":  ((0.00, 0.04), (0.20, 0.35)),   # coupons on small orders
}
regions = list(habits)
with open(out, "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["order_id", "region", "product", "quantity", "discount", "revenue"])
    for i in range(1, rows + 1):
        region = rng.choice(regions)
        product, price = rng.choice(products)
        qty = rng.randint(1, 10)
        big = price * qty >= 1500
        lo, hi = habits[region][0 if big else 1]
        disc = round(rng.uniform(lo, hi), 2)
        revenue = round(price * qty * (1 - disc), 2)
        w.writerow([i, region, product, qty, disc, revenue])
