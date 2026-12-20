# Day 19: Slow query clinic

## Goal

A report got slow. Find out why with `EXPLAIN ANALYZE`, fix the data layout so the engine reads less, and prove the
answer didn't change.

The report is fourth-quarter revenue per product for the East region, over 5,000,000 made-up orders (a 334 MB CSV
that you generate yourself). The program runs it four ways:

| case | data | filter |
|---|---|---|
| `csv` | the CSV export | `region = 'East'` |
| `parquet` | a plain Parquet copy | `region = 'East'` |
| `by_region` | Parquet with one folder per region | `region = 'East'` |
| `by_region_upper` | Parquet with one folder per region | `upper(region) = 'EAST'` |

## Rust you will learn

- **Release vs debug builds**: why you only time `cargo run --release`, and `cfg!(debug_assertions)`.
- **Timing with `std::time::Instant`**: a warm-up run, five timed runs, and the median (with a unit test).
- **Reading a query profile**: `explain_analyze()` and `collect_with_profile()`, and summing the scan counters from
  `QueryProfile` in your own code.
- **`Option::get_or_insert_with`**: the first answer becomes the expected one, and every other case must match it.

## Run it

This day folder is its own small Cargo project (it has its own `Cargo.lock`), so run it from inside the folder.

```sh
cd day19-slow-query-clinic
python3 tools/gen_orders.py data/orders.csv   # 5,000,000 rows, about 334 MB, takes about 20 s
cargo run --release -- prepare                # writes data/orders_parquet and data/orders_by_region
cargo run --release -- profile csv            # EXPLAIN ANALYZE for one case (csv, parquet, by_region, by_region_upper)
cargo run --release -- compare                # times every case and checks the answers match
python3 check_with_python.py                  # the same report in plain Python, no Krishiv
cargo test --release
```

`compare` prints the median and range of five runs (after one warm-up run), the rows and MiB the scan read, and then
the answer, which must be the same for every case or the program stops with an error. On the machine used for the
video (4 vCPU Xeon @ 2.3 GHz, 15 GiB RAM, cloud VM, release build) it printed
[`sample_output.txt`](sample_output.txt):

```text
case              median ms         range ms  rows read  MiB read
csv                  1679.2    1412.4-1988.6    5000000     334.2
parquet                36.6        32.9-44.6    5000000      13.2
by_region              17.9        16.0-18.4    1250983       3.0
by_region_upper        69.9        64.8-77.9    5000000      12.0
```

Your times will differ. The rows read, the bytes read and the answer should not.

## What to look for

- In `profile csv`, the `FileScan` line: 5,000,000 rows out and most of the compute, while the `Filter` above it keeps
  315,557 rows.
- In `profile by_region`, `scan_units_pruned=12`: the engine skipped the North, South and West folders by name.
- `maxRecordsPerFile` in `prepare()`: without it, East is one file, read by one thread, and the partitioned copy is no
  faster than the plain one.
- In `profile by_region_upper`, `scan_units_pruned=0`: wrapping the partition column in a function turns pruning off
  (Krishiv 0.3.2). Compare the partition column directly.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
