"""Makes a bad night's export from the good one, to see the quality gate stop the job.

Usage: python3 tools/make_bad_night.py data/orders_export.csv bad/orders_export.csv
Planted: 3 orders sent twice (same order_id), 2 orders with a negative price.
"""
import csv, os, sys

src, dst = sys.argv[1], sys.argv[2]
rows = list(csv.reader(open(src)))
header, body = rows[0], rows[1:]
body[100][5] = "-49.0"
body[200][5] = "-499.0"
body += [body[10], body[11], body[12]]
os.makedirs(os.path.dirname(dst) or ".", exist_ok=True)
with open(dst, "w", newline="") as f:
    csv.writer(f).writerows([header] + body)
print(f"wrote {dst}: {len(body)} rows")
