"""Makes the synthetic raw files that "land" in the mini lakehouse (seed 42, no real people).

landing/customers.json          JSON lines: customer_id, name, region
landing/2027-01-19/orders.csv   one day's order export, with the usual mess
landing/2027-01-20/orders.csv   the next day's export, plus late orders from the 19th

Usage: python3 tools/make_landing.py [folder]   (default: data)
"""

import json
import random
import sys
from datetime import datetime, timedelta
from pathlib import Path

random.seed(42)
out = Path(sys.argv[1] if len(sys.argv) > 1 else "data") / "landing"
REGIONS = ["North", "South", "East", "West"]
FIRST = ["Asha", "Ben", "Chen", "Dev", "Ema", "Farah", "Gio", "Hana", "Ivan", "Jaya"]

(out).mkdir(parents=True, exist_ok=True)
with open(out / "customers.json", "w") as f:
    for cid in range(1, 301):
        name = f"{random.choice(FIRST)} {cid:03d}"
        f.write(json.dumps({"customer_id": cid, "name": name, "region": random.choice(REGIONS)}) + "\n")

next_id = 100001


def order_rows(day: str, n: int, late_from: str | None = None, n_late: int = 0):
    """n orders placed on `day`, plus n_late placed on `late_from` that arrive late."""
    global next_id
    rows = []
    for k in range(n + n_late):
        placed = late_from if k >= n else day
        ts = datetime.fromisoformat(placed) + timedelta(seconds=random.randint(0, 86399))
        amount = f"{random.uniform(5, 400):.2f}"
        status = random.choices(["paid", "shipped", "cancelled"], [70, 25, 5])[0]
        cid = random.randint(1, 300) if random.random() > 0.01 else random.randint(900, 999)
        rows.append([str(next_id), str(cid), ts.isoformat(sep=" "), amount, status])
        next_id += 1
    # The usual mess: blank and text amounts, a negative amount, resent rows.
    for r in random.sample(rows, 25):
        r[3] = random.choice(["", "N/A"])
    for r in random.sample(rows, 6):
        r[3] = "-" + r[3] if r[3] not in ("", "N/A") else r[3]
    rows += [list(r) for r in random.sample(rows, 40)]
    random.shuffle(rows)
    return rows


def write(day: str, rows):
    d = out / day
    d.mkdir(parents=True, exist_ok=True)
    with open(d / "orders.csv", "w") as f:
        f.write("order_id,customer_id,order_ts,amount,status\n")
        for r in rows:
            f.write(",".join(r) + "\n")


write("2027-01-19", order_rows("2027-01-19", 6000))
write("2027-01-20", order_rows("2027-01-20", 6500, late_from="2027-01-19", n_late=300))
print("wrote", out)
