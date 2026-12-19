# Day 7: Orders and customers report

## Goal

Build a weekly sales report that needs two files: revenue per customer segment for the week of 14 to 20 December 2026,
counting only completed orders. The amounts are in `orders.csv` and the segments are in `customers.csv`, so the program
joins them. It builds the same report twice, once with the DataFrame API and once with Spark SQL, and checks in code
that both give the same table. It also counts the orders that the join drops because their customer is missing.

## Rust you will learn

- The builder pattern: `session.read().format("csv").option(..).load(..)`.
- Method chaining: `join`, `filter`, `group_by`, `agg` and `order_by`, one step per line.
- Closures: `|c: Column| call_function("round", [c, lit(2)])` and `|b| b.num_rows()`.
- Splitting a program into small functions: `read_csv`, `report_dataframe` and `report_sql`.
- `JoinType`, an enum, so a misspelled join type is a compile error, not a runtime one.

## Run it

```sh
cd day07-orders-customers-report
cargo run --release
```

You should see:

```text
Orders with no matching customer: 203
Week 2026-12-14 to 2026-12-20, DataFrame API:
+------------+--------+-----------+-----------+-----------+
| segment    | orders | customers | revenue   | avg_order |
+------------+--------+-----------+-----------+-----------+
| Enterprise | 241    | 52        | 848580.46 | 3521.08   |
| SMB        | 655    | 151       | 536356.35 | 818.86    |
| Consumer   | 1328   | 288       | 210654.19 | 158.63    |
+------------+--------+-----------+-----------+-----------+
Same week, Spark SQL:
+------------+--------+-----------+-----------+-----------+
| segment    | orders | customers | revenue   | avg_order |
+------------+--------+-----------+-----------+-----------+
| Enterprise | 241    | 52        | 848580.46 | 3521.08   |
| SMB        | 655    | 151       | 536356.35 | 818.86    |
| Consumer   | 1328   | 288       | 210654.19 | 158.63    |
+------------+--------+-----------+-----------+-----------+
Both reports match: 3 rows each.
```

The same output is in [`expected_output.txt`](expected_output.txt). If the two reports ever differ, the program stops
with the error `the DataFrame and SQL reports differ` and exit code 1.

This folder builds on its own (its `Cargo.toml` has an empty `[workspace]` table), so run it from inside the folder.

## What the code does

[`src/main.rs`](src/main.rs):

1. `read_csv` reads a CSV with a header row and lets the engine work out the column types. It is called twice, for
   orders and for customers.
2. A `LeftAnti` join keeps the orders that have no matching customer, and `count()` counts them: 203 orders across
   the whole file. An inner join would drop these rows without any warning.
3. `report_dataframe` joins orders to customers on `customer_id` (`JoinType::Inner`), keeps completed orders in the
   week, groups by `segment` and computes orders, distinct customers, revenue and the average order. The `cents`
   closure rounds both money columns to two decimals.
4. `report_sql` runs the same report as Spark SQL over two temporary views, `orders` and `customers`.
5. `main` prints both tables and returns an error if they are not identical.

## Check the answer another way

[`check_with_python.py`](check_with_python.py) computes the same report with only the Python standard library:

```sh
python3 check_with_python.py
```

```text
Orders with no matching customer: 203
Enterprise 241 52 848580.46 3521.08
SMB 655 151 536356.35 818.86
Consumer 1328 288 210654.19 158.63
```

## The data

Both files are synthetic: no real customers or orders. `customers.csv` has 500 customers in three segments.
`orders.csv` has 20,000 orders from 2 November to 27 December 2026; about 1% of them point to customer ids 501 to 520,
which are not in the customer file (like orders from customers who signed up after the last customer export).
[`gen_orders.py`](gen_orders.py) always makes the same two files:

```sh
python3 gen_orders.py data
```

## Try this next

- Change `JoinType::Inner` to `JoinType::LeftOuter` in `report_dataframe` and run again. Guess first: what appears
  in the report, and why does the program now stop with an error? Then change the SQL so both versions agree again.
- Change `WEEK_START` and `WEEK_END` to another week.
- Add `country` to the report: group by segment and country in both versions.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
