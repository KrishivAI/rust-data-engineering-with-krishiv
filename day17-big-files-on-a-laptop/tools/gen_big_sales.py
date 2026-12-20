"""Big synthetic sales file for Day 17 (deterministic, no real people).

Same columns as the Day 1 sales file, just many more rows:
    python3 tools/gen_big_sales.py data/big_sales.csv 20000000
"""
import random
import sys
from datetime import date, timedelta

out = sys.argv[1]
rows = int(sys.argv[2]) if len(sys.argv) > 2 else 20_000_000
rng = random.Random(42)
regions = ["North", "South", "East", "West"]
products = [("Laptop", "899.0"), ("Phone", "499.0"), ("Headphones", "79.0"),
            ("Monitor", "229.0"), ("Keyboard", "49.0")]
start = date(2026, 1, 1)
days = [(start + timedelta(days=d)).isoformat() for d in range(365)]

with open(out, "w") as f:
    f.write("order_id,order_date,region,product,quantity,unit_price\n")
    chunk = []
    for i in range(1, rows + 1):
        p, price = products[rng.randrange(5)]
        chunk.append(f"{i},{days[rng.randrange(365)]},{regions[rng.randrange(4)]},{p},{rng.randint(1, 5)},{price}\n")
        if len(chunk) == 100_000:
            f.write("".join(chunk))
            chunk.clear()
    f.write("".join(chunk))
