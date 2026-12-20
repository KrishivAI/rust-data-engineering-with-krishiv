"""Cross-check: the dashboard numbers from the raw landing files, in plain Python (no Krishiv).

Applies the same rules as the silver stage, then adds up per region.
Usage: python3 check_with_python.py
"""

import csv
import json
from collections import defaultdict
from decimal import Decimal, InvalidOperation

region = {}
with open("data/landing/customers.json") as f:
    for line in f:
        c = json.loads(line)
        region[c["customer_id"]] = c["region"]

orders, revenue = defaultdict(int), defaultdict(Decimal)
for day in ["2027-01-19", "2027-01-20"]:
    with open(f"data/landing/{day}/orders.csv") as f:
        rows = {tuple(r.values()) for r in csv.DictReader(f)}  # drop exact duplicates
    for order_id, customer_id, order_ts, amount, status in rows:
        try:
            amount = Decimal(amount)
        except InvalidOperation:
            continue
        if amount <= 0 or status == "cancelled" or int(customer_id) not in region:
            continue
        r = region[int(customer_id)]
        orders[r] += 1
        revenue[r] += amount

for r in sorted(revenue, key=revenue.get, reverse=True):
    print(f"{r:<6} {orders[r]:>5} {revenue[r]:>10}")
print("total", sum(orders.values()), sum(revenue.values()))
