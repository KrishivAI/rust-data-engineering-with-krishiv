"""Makes data/sales_bad.csv: the clean sales file with three planted problems."""
import csv

rows = list(csv.reader(open("data/sales.csv", newline="")))
header, body = rows[0], rows[1:]
by_id = {r[0]: r for r in body}
by_id["4210"][2] = ""                      # 1. order 4210 loses its region (a null key)
by_id["9120"][5] = "-" + by_id["9120"][5]  # 2. order 9120 gets a negative price
i = body.index(by_id["7301"])
body.insert(i + 1, list(by_id["7301"]))    # 3. order 7301 arrives twice
with open("data/sales_bad.csv", "w", newline="") as f:
    csv.writer(f).writerows([header] + body)
print(f"wrote data/sales_bad.csv: {len(body)} rows, 3 planted problems")
