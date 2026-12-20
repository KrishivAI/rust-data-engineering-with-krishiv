# Day 1: Your first query from Rust

## Goal

Run Spark-style SQL on a sales CSV file from a single Rust program, with no JVM and no cluster. The program reads
10,000 made-up orders and prints the number of orders, units sold and revenue for each region.

## Rust you will learn

- Creating a Cargo project and adding a crate (`krishiv`) as a dependency.
- `Result` and the `?` operator: how Rust passes errors up instead of crashing.
- Running async code from a normal `main` with `futures::executor::block_on`.

## Run it

```sh
cd day01-first-query
cargo run --release
```

You should see:

```text
+--------+--------+-------+-----------+
| region | orders | units | revenue   |
+--------+--------+-------+-----------+
| South  | 2538   | 7563  | 2751147.0 |
| North  | 2532   | 7664  | 2669106.0 |
| West   | 2510   | 7572  | 2627048.0 |
| East   | 2420   | 7334  | 2599206.0 |
+--------+--------+-------+-----------+
```

The same table is in [`expected_output.txt`](expected_output.txt).

## What the code does

[`src/main.rs`](src/main.rs) has four steps:

1. `Session::new()` starts the engine inside your program.
2. `session.read().format("csv")...load(...)` reads `data/sales.csv`, using the header row and working out the column
   types.
3. `create_or_replace_temp_view("sales")` gives the data a name, so SQL can use it.
4. `session.sql(...)` runs the query and `collect()` returns the result as Arrow record batches, which
   `pretty_format_batches` prints as a table.

## Check the answer another way

[`check_with_python.py`](check_with_python.py) adds up the same totals in plain Python, without Krishiv:

```sh
python3 check_with_python.py
```

## The data

`data/sales.csv` is synthetic: no real customers or orders. It was made with
[`tools/gen_sales.py`](../tools/gen_sales.py), which always produces the same file:

```sh
python3 ../tools/gen_sales.py data/sales.csv 10000
```

## Try this next

- Group by `product` instead of `region`.
- Add `WHERE order_date >= '2026-07-01'` to see only the second half of the year.
- Make a bigger file with `gen_sales.py` (say 1,000,000 rows) and run the query again.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
