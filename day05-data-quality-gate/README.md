# Day 5: A data quality gate

## Goal

Stop a pipeline before bad data reaches a dashboard. The program checks a sales CSV against four rules and exits
with an error code when any rule finds bad rows:

| Rule | What it catches |
| --- | --- |
| `region` is never null | a missing key value |
| `order_id` is unique | the same order sent twice |
| `quantity >= 1` | an impossible or missing quantity |
| `unit_price >= 0` | a negative or missing price |

## Rust you will learn

- **Enums**: `Check` is one type with three kinds of rule, and each kind carries its own data.
- **`match`**: handles every kind of `Check`. Add a new kind and forget a case, and the program won't compile.
- **Your own error type**: `GateError` says *why* the gate stopped (bad data, or a run that broke), with
  `Display` for the message and `From<krishiv::Error>` so `?` converts engine errors for you.
- **Exit codes** with `std::process::ExitCode`: `0` all checks passed, `1` bad data, `2` the run itself failed.
  cron, Airflow and CI jobs all read the exit code.

## Run it

```sh
cd day05-data-quality-gate
cargo run --release                          # the clean file: exit code 0
cargo run --release -- data/sales_bad.csv    # three planted problems: exit code 1
echo $?
```

On the clean file:

```text
Checking 10000 rows in data/sales.csv
  PASS  region is never null
  PASS  order_id is unique
  PASS  quantity >= 1
  PASS  unit_price >= 0
All 4 checks passed on 10000 rows: safe to load
```

On the file with problems:

```text
Checking 10001 rows in data/sales_bad.csv
  FAIL  region is never null: 1 bad row(s)
  FAIL  order_id is unique: 1 duplicated value(s)
  PASS  quantity >= 1
  FAIL  unit_price >= 0: 1 bad row(s)
3 checks failed: pipeline stopped
```

A file that isn't there is a different kind of failure. Krishiv reports Spark's error class and the program exits
with `2`:

```text
query failed [PATH_NOT_FOUND]: Path does not exist: file:.../data/missing.csv.
```

All three runs are in [`expected_output.txt`](expected_output.txt).

## What the code does

[`src/main.rs`](src/main.rs):

1. `enum Check` and the `CHECKS` array are the rule book.
2. `count_bad` turns each rule into a Krishiv DataFrame query with `match`:
   - `NotNull`: `filter(col(c).is_null())`
   - `Unique`: `group_by([col(c)]).agg([count_star().alias("n")]).filter(col("n").gt(lit(1)))`
   - `AtLeast`: `filter(col(c).is_null().or(col(c).lt(lit(min))))`, so a missing number fails too

   then `count()` runs the query. Until that action, a DataFrame is only a plan.
3. `gate` reads the CSV, runs every check, prints `PASS` or `FAIL`, and returns `Err(GateError::Failed(..))` when
   any check failed.
4. `main` turns the result into an exit code.

## Tests

[`tests/gate.rs`](tests/gate.rs) runs the real program on the clean file, the bad file, a missing file and a row with
no price, and checks the output and the exit codes:

```sh
cargo test --release
```

## Check the answer another way

[`check_with_python.py`](check_with_python.py) applies the same four rules in plain Python, without Krishiv:

```sh
python3 check_with_python.py data/sales_bad.csv
```

## The data

`data/sales.csv` is the same synthetic file as Day 1 (made with [`tools/gen_sales.py`](../tools/gen_sales.py)).
[`make_bad_data.py`](make_bad_data.py) copies it to `data/sales_bad.csv` with three planted problems: order 4210 has
no region, order 7301 appears twice, and order 9120 has a price of -79.0.

```sh
python3 make_bad_data.py
```

## Try this next

- Add a fifth kind of check, `OneOf(&'static str, &'static [&'static str])`, that fails when `product` isn't in an
  allowed list. The compiler shows you every `match` that needs a new arm.
- Make `Failure` print a few example `order_id`s for each failed rule.
- Run the gate before the Day 3 Parquet converter, and only convert when it exits with `0`.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
