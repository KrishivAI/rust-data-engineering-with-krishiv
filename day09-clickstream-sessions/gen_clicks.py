"""Synthetic clickstream for the Krishiv Rust series, day 9 (deterministic, no real people).

Writes page-view events: event_id, user_id, event_time, page. Each user has a few visits on
one day; inside a visit the clicks are seconds to minutes apart, and visits are hours apart.
Usage: python3 gen_clicks.py data/clicks.csv 500
"""
import csv, random, sys
from datetime import datetime, timedelta

out = sys.argv[1]
users = int(sys.argv[2]) if len(sys.argv) > 2 else 500
rng = random.Random(42)
pages = ["/home", "/search", "/product", "/cart", "/checkout", "/blog", "/pricing", "/docs"]
day = datetime(2026, 12, 1)
rows = []
for u in range(1, users + 1):
    t = day + timedelta(seconds=rng.randrange(6 * 3600, 12 * 3600))
    for visit in range(rng.randint(1, 5)):
        if visit:
            t += timedelta(minutes=rng.randint(31, 240))  # a long break: a new visit
        for _ in range(rng.randint(2, 15)):
            rows.append((f"u{u:04d}", t, rng.choice(pages)))
            # mostly quick clicks, sometimes a longer read, always under 30 minutes apart
            gap = rng.randint(5, 180) if rng.random() < 0.85 else rng.randint(180, 25 * 60)
            t += timedelta(seconds=gap)
rows.sort(key=lambda r: r[1])  # events arrive in time order, users mixed together
with open(out, "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["event_id", "user_id", "event_time", "page"])
    for i, (user, t, page) in enumerate(rows, 1):
        w.writerow([i, user, t.strftime("%Y-%m-%d %H:%M:%S"), page])
