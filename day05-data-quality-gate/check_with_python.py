"""Independent cross-check of the Day 5 gate: the same four rules in plain Python, no Krishiv."""
import collections, csv, sys

rows = list(csv.DictReader(open(sys.argv[1] if len(sys.argv) > 1 else "data/sales.csv", newline="")))
ids = collections.Counter(r["order_id"] for r in rows)
print("rows", len(rows))
print("region is never null:", sum(r["region"] == "" for r in rows))
print("order_id is unique:", sum(n > 1 for n in ids.values()))
print("quantity >= 1:", sum(r["quantity"] == "" or int(r["quantity"]) < 1 for r in rows))
print("unit_price >= 0:", sum(r["unit_price"] == "" or float(r["unit_price"]) < 0 for r in rows))
