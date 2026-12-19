"""Independent cross-check of the Day 9 sessions: plain Python, no Krishiv."""
import collections, csv, sys
from datetime import datetime

TIMEOUT = 30 * 60
clicks = collections.defaultdict(list)
for row in csv.DictReader(open(sys.argv[1] if len(sys.argv) > 1 else "data/clicks.csv")):
    t = datetime.strptime(row["event_time"], "%Y-%m-%d %H:%M:%S")
    clicks[row["user_id"]].append((t, int(row["event_id"])))
sessions = []  # (pages, minutes) per session
for user, events in clicks.items():
    events.sort()
    start = prev = None
    for t, _ in events:
        if prev is None or (t - prev).total_seconds() > TIMEOUT:
            if prev is not None:
                sessions.append((pages, (prev - start).total_seconds() / 60))
            start, pages = t, 0
        pages += 1
        prev = t
    sessions.append((pages, (prev - start).total_seconds() / 60))
n = len(sessions)
print("users", len(clicks), "clicks", sum(p for p, _ in sessions), "sessions", n,
      "avg_pages", round(sum(p for p, _ in sessions) / n, 2),
      "avg_minutes", round(sum(m for _, m in sessions) / n, 1))
