"""Cross-check Day 27 with plain Python (standard library only): the same cleaning rules by hand, no Krishiv."""
import csv
from datetime import date

def as_date(s):
    try: return date.fromisoformat(s)
    except ValueError: return None

def as_number(s, kind):
    try: return kind(s)
    except ValueError: return None

kept, rev, total = {}, {}, 0
with open("data/orders_export.csv") as f:
    for row in csv.DictReader(f):
        total += 1
        qty, price = as_number(row["quantity"], int), as_number(row["unit_price"], float)
        if as_date(row["order_date"]) is None or price is None or qty is None or qty <= 0:
            continue
        region = row["region"].strip().capitalize()
        kept[region] = kept.get(region, 0) + 1
        rev[region] = rev.get(region, 0.0) + qty * price
print(f"read {total} rows, kept {sum(kept.values())}, dropped {total - sum(kept.values())}")
for region in sorted(kept): print(region, kept[region], round(rev[region], 2))
