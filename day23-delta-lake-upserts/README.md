# Day 23: Daily upserts with Delta Lake

## Goal

Every day a file of new and changed customers arrives. This job merges it into a
[Delta Lake](https://delta.io) table called `customers`, with one `MERGE INTO`, and it is safe to run twice: run the
same file again, or an old file late, and the table stays exactly as it was.

## Rust you will learn

- Modules and project layout: `main.rs` only wires things together; `config.rs` knows the paths, `load.rs` reads the
  day's file and `merge.rs` owns the table. `mod config;` in `main.rs` makes a file a module, `pub` decides what
  other modules can use, and `use crate::...` brings it in.
- Cargo features: `krishiv = { version = "0.3.2", features = ["delta"] }` compiles in Delta Lake support.
- An `enum` for the result of a run (`Created`, `Merged`, `NothingToDo`), matched in `main`.
- Making a job idempotent: check what would change before you change it, and update a row only when the new one is
  newer.

## Run it

```sh
cd day23-delta-lake-upserts
cargo run --release -- data/customers_day1.csv   # creates lake/customers (version 0)
cargo run --release -- data/customers_day2.csv   # MERGE: 80 updated, 40 inserted (version 1)
cargo run --release -- data/customers_day2.csv   # again: nothing to do, still version 1
cargo run --release -- data/customers_day3.csv   # MERGE: 45 updated, 15 inserted (version 2)
cargo run --release -- data/customers_day2.csv   # day 2 run late: nothing to do, nothing rolled back
```

What each run prints is in [`expected_output.txt`](expected_output.txt). The day 2 run looks like this:

```text
Day file: data/customers_day2.csv (120 rows)
Table lake/customers: version 0, 1000 customers
Waiting in the file: 40 new, 80 newer
MERGE: 80 updated, 40 inserted
Table now: version 1, 1040 customers, checksum -37066583562
```

The checksum is the sum of Spark's `hash()` over every column of every row, so two runs with the same checksum hold
the same rows. Set `CUSTOMERS_TABLE` to put the table somewhere else. Delete the `lake/` folder to start over.

## The MERGE

```sql
MERGE INTO delta.`/full/path/lake/customers` AS c
USING updates AS u
ON c.customer_id = u.customer_id
WHEN MATCHED AND u.updated_at > c.updated_at THEN UPDATE SET *
WHEN NOT MATCHED THEN INSERT *
```

`updates` is a temp view over the day's CSV file. The `AND u.updated_at > c.updated_at` guard is what makes a late
re-run harmless. Without it, the job overwrites newer rows with older ones. See it happen:

```sh
cargo run --release --example naive_merge
```

It builds `lake/naive` from days 1 to 3 with a plain `UPDATE SET *`, then runs day 2 again: the MERGE reports 120
rows updated, and the five customers that day 3 had changed go back to their day 2 city or tier.

## What the code does

1. `config::Config::from_args` takes the day's file from the command line and the table folder from
   `CUSTOMERS_TABLE` (default `lake/customers`).
2. `load::load_updates` reads the CSV with a fixed schema into the view `updates`, and refuses a file that lists one
   customer twice (MERGE cannot tell which of the two rows wins).
3. `merge::upsert` creates the table with `write().format("delta").save(...)` if there is no `_delta_log` yet.
   Otherwise it counts the rows that are new or newer, skips the MERGE when there are none, and runs it when there
   are.
4. `merge::table_state` reports the version (the newest commit file in `_delta_log`), the row count and the checksum.

Skipping a MERGE that has nothing to do matters: in Krishiv 0.3.2 (as in delta-spark) a MERGE that changes no row
can still rewrite a file and add a version to the table.

## Krishiv 0.3.2 notes

- ``MERGE INTO delta.`path` `` needs a full path; a relative path such as ``delta.`lake/customers` `` works in a
  `SELECT` but fails in `MERGE` with `TABLE_OR_VIEW_NOT_FOUND`. `Config::table_sql` makes the path absolute.
- `DESCRIBE HISTORY` and time travel (`VERSION AS OF`) are not supported yet, so the program reads the version from
  the `_delta_log` folder itself.

## Check the answer other ways

- `cargo test --release` runs day 1 and day 2 into a temporary table, runs day 2 again and checks that nothing
  changed (same version, rows and checksum).
- [`check_with_python.py`](check_with_python.py) applies the same rule in plain Python and compares it with the rows
  in the table's Parquet files, without Krishiv (`pip install pyarrow`). After days 1, 2 and 3:

  ```text
  commits in _delta_log: 3, live files: 1
  expected customers: 1055, in the table: 1055, rows match: True
  ```

## The data

Synthetic customers made by [`tools/gen_customers.py`](tools/gen_customers.py) (fixed seed, `example.com` emails, no
real people): 1,000 customers on day 1, then 80 changed and 40 new on day 2, and 45 changed and 15 new on day 3.

## Try this next

- Add a `deleted` column to the day file and a `WHEN MATCHED AND u.deleted THEN DELETE` clause.
- Make a day 4 file with the generator and run it twice.
- Point `CUSTOMERS_TABLE` at a second folder and rebuild the table from all three files in one go.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
