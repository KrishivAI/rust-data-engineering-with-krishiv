"""Checks Day 15's numbers with plain Python (no Krishiv): plain and revenue-weighted average discount per region."""
import csv
from collections import defaultdict

sums = defaultdict(lambda: [0, 0.0, 0.0, 0.0])  # orders, sum(discount), sum(discount*revenue), sum(revenue)
with open("data/orders.csv", newline="") as f:
    for row in csv.DictReader(f):
        d, r = float(row["discount"]), float(row["revenue"])
        s = sums[row["region"]]
        s[0] += 1; s[1] += d; s[2] += d * r; s[3] += r
for region in sorted(sums, key=lambda k: -sums[k][2] / sums[k][3]):
    n, sd, sxw, sw = sums[region]
    print(f"{region:<6} orders {n}  plain_avg {sd / n:.4f}  weighted {sxw / sw:.4f}")
