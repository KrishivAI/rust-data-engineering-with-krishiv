# Day 3: A CSV to Parquet tool

## Goal

A nightly export lands as a messy CSV. Build a small command-line tool, `csv2parquet`, that reads it with a fixed
schema, cleans it, and writes partitioned, compressed Parquet that analysts can query fast.

The sample file has 100,000 made-up orders with problems planted on purpose: empty prices, prices that say `N/A`,
zero or negative quantities, dates that aren't dates, and region names with stray spaces or the wrong case.

## Rust you will learn

- **Structs**: a `Config` struct that groups the tool's settings.
- **Command-line arguments**: filling `Config` from `std::env::args()`, with a usage message when one is missing.
- **Ownership and borrowing**: why `String`s *move* into the struct, and why the rest of the code *borrows* them
  with `&`.

## Run it

```sh
cd day03-csv-to-parquet
cargo run --release -- data/orders_export.csv out/orders_parquet
```

The third argument, the compression codec, is optional (default `zstd`):

```sh
cargo run --release -- data/orders_export.csv out/orders_snappy snappy
```

You should see:

```text
data/orders_export.csv -> out/orders_parquet (zstd)
read 100000 rows, kept 99600, dropped 400
wrote out/orders_parquet with zstd compression, read back:
+--------+--------+------------+
| region | orders | revenue    |
+--------+--------+------------+
| East   | 24967  | 26259339.0 |
| North  | 24842  | 25964400.0 |
| South  | 24730  | 25835328.0 |
| West   | 25061  | 26700049.0 |
+--------+--------+------------+
```

The same output is in [`expected_output.txt`](expected_output.txt). The output folder has one sub-folder per region
(`region=East/`, `region=North/`, ...), each holding a `.zstd.parquet` file.

This day folder is its own small Cargo project (it has its own `Cargo.lock`), so run it from inside the folder.

## What the code does

[`src/main.rs`](src/main.rs):

1. `Config::from_args(std::env::args())` takes the input path, output path and codec. The `String`s move into the
   struct, which now owns them. `describe(&config)` only borrows it.
2. `session.read().schema_ddl(SCHEMA)?` reads the CSV with fixed column types instead of guessing. A value that
   doesn't fit its type (`N/A` in a `DOUBLE` column, month 13 in a `DATE`) is read as null.
3. `with_column("region", expr("initcap(trim(region))")?)` tidies region names, and `filter(...)` keeps only rows with
   a date, a price and a quantity above zero.
4. `write().mode("overwrite").partition_by(["region"]).option("compression", ...).parquet(...)` writes the Parquet.
5. The tool reads the Parquet back and prints orders and revenue per region. The `region` column is not inside the
   files: it comes back from the folder names.

## Measured on this data

Sizes are the bytes of the Parquet data files for the same 99,600 rows (krishiv 0.3.2):

| File | Bytes |
| --- | ---: |
| CSV export | 3,919,522 |
| Parquet, no compression | 826,573 |
| Parquet, snappy | 826,825 |
| Parquet, gzip | 653,445 |
| Parquet, zstd (default) | 675,861 |

Your own data will give different numbers.

## Break it on purpose

Change `fn describe(config: &Config)` to `fn describe(config: Config)` and call it as `describe(config)`. The build
fails with `error[E0382]: borrow of moved value: config`: `describe` took ownership, so `main` can't use `config`
afterwards. Put the `&` back to fix it.

## Check the answer another way

[`check_with_python.py`](check_with_python.py) applies the same cleaning rules in plain Python (standard library
only) and prints the same counts and revenue per region:

```sh
python3 check_with_python.py
```

## The data

`data/orders_export.csv` is synthetic: no real customers or orders. It was made with
[`tools/make_messy_orders.py`](tools/make_messy_orders.py), which always produces the same file:

```sh
python3 tools/make_messy_orders.py data/orders_export.csv
```

## Try this next

- Add a fourth argument for the partition column, so the tool can split by `product` instead of `region`.
- Ask for a codec that doesn't exist, like `lzma`, and read the error class Krishiv returns.
- Print how many rows each rule dropped, not just the total.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
