"""Cross-check Day 23 without Krishiv: apply the same upsert rule in plain Python and compare
with the rows in the Delta table's current files. Needs pyarrow (pip install pyarrow).
Run after: cargo run --release -- data/customers_day1.csv, then day 2, then day 3."""
import csv, json, os
import pyarrow.parquet as pq

table = "lake/customers"
expected = {}
for day in (1, 2, 3):
    for r in csv.DictReader(open(f"data/customers_day{day}.csv")):
        cid = int(r["customer_id"])
        old = expected.get(cid)
        if old is None or r["updated_at"] > old["updated_at"]:  # the same rule as the MERGE
            expected[cid] = r

# The table's live files: every "add" not later "remove"d in _delta_log.
live = set()
log = sorted(os.listdir(f"{table}/_delta_log"))
for name in log:
    if name.endswith(".json"):
        for line in open(f"{table}/_delta_log/{name}"):
            action = json.loads(line)
            if "add" in action:
                live.add(action["add"]["path"])
            if "remove" in action:
                live.discard(action["remove"]["path"])

actual = {}
for f in live:
    for r in pq.read_table(f"{table}/{f}").to_pylist():
        actual[r["customer_id"]] = r

same = all(
    actual[c]["city"] == e["city"] and actual[c]["tier"] == e["tier"]
    and actual[c]["updated_at"].strftime("%Y-%m-%d %H:%M:%S") == e["updated_at"]
    for c, e in expected.items() if c in actual
)
print(f"commits in _delta_log: {len([n for n in log if n.endswith('.json')])}, live files: {len(live)}")
print(f"expected customers: {len(expected)}, in the table: {len(actual)}, rows match: {same and set(actual) == set(expected)}")
