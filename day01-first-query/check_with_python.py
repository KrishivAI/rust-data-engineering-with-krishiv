"""Independent cross-check of the Day 1 result: plain Python, no Krishiv."""
import collections, csv, sys
totals = collections.defaultdict(lambda: [0, 0, 0.0])
for row in csv.DictReader(open(sys.argv[1] if len(sys.argv) > 1 else "data/sales.csv")):
    t = totals[row["region"]]
    t[0] += 1
    t[1] += int(row["quantity"])
    t[2] += int(row["quantity"]) * float(row["unit_price"])
for region, (orders, units, revenue) in sorted(totals.items(), key=lambda kv: -kv[1][2]):
    print(region, orders, units, round(revenue, 2))
