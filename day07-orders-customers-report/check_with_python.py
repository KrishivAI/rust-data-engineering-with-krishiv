# Recomputes the weekly segment report without Krishiv, using only the Python standard library.
import csv
from collections import defaultdict

seg = {r["customer_id"]: r["segment"] for r in csv.DictReader(open("data/customers.csv"))}
agg = defaultdict(lambda: [0, set(), 0.0])
orphans = 0
for o in csv.DictReader(open("data/orders.csv")):
    if o["customer_id"] not in seg:
        orphans += 1
        continue
    if o["status"] == "completed" and "2026-12-14" <= o["order_date"] <= "2026-12-20":
        a = agg[seg[o["customer_id"]]]
        a[0] += 1; a[1].add(o["customer_id"]); a[2] += float(o["amount"])
print("Orders with no matching customer:", orphans)
for s, (n, c, rev) in sorted(agg.items(), key=lambda kv: -kv[1][2]):
    print(s, n, len(c), round(rev, 2), round(rev / n, 2))
