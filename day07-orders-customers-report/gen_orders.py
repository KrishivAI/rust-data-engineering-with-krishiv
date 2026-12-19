# Makes the synthetic orders.csv and customers.csv for Day 7 (always the same files: seed 42).
# Usage: python3 gen_orders.py data
import csv, random, sys, datetime as dt
out = sys.argv[1]; r = random.Random(42)
import os; os.makedirs(out, exist_ok=True)
SEG = [("Enterprise", 0.1, (1500, 6000)), ("SMB", 0.3, (200, 1500)), ("Consumer", 0.6, (20, 300))]
COUNTRIES = ["India", "USA", "UK", "Germany", "Singapore", "Brazil"]
seg_of = {}
with open(f"{out}/customers.csv", "w", newline="") as f:
    w = csv.writer(f); w.writerow(["customer_id", "name", "segment", "country", "signup_date"])
    for cid in range(1, 501):
        s = r.choices(SEG, weights=[x[1] for x in SEG])[0]; seg_of[cid] = s
        d = dt.date(2024, 1, 1) + dt.timedelta(days=r.randrange(0, 1000))
        w.writerow([cid, f"Customer {cid:03d}", s[0], r.choice(COUNTRIES), d.isoformat()])
start = dt.date(2026, 11, 2)  # Monday; 8 weeks to Sun 27 Dec
with open(f"{out}/orders.csv", "w", newline="") as f:
    w = csv.writer(f); w.writerow(["order_id", "customer_id", "order_date", "status", "amount"])
    for oid in range(1, 20001):
        if r.random() < 0.01:
            cid = r.randrange(501, 521)  # customer not synced yet
            lo, hi = 20, 300
        else:
            cid = r.randrange(1, 501); lo, hi = seg_of[cid][2]
        d = start + dt.timedelta(days=r.randrange(0, 56))
        st = r.choices(["completed", "cancelled", "refunded"], weights=[90, 7, 3])[0]
        w.writerow([oid, cid, d.isoformat(), st, f"{r.uniform(lo, hi):.2f}"])
