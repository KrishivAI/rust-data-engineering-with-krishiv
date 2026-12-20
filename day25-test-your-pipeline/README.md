# Day 25: Test your pipeline

## Goal

Stop a change to the report SQL from silently breaking the numbers. The weekly report from Day 7 and the sessions
code from Day 9 move into a library, and small tests feed them tables built in code, each with an answer worked out
by hand. A GitHub Actions workflow runs the tests on every pull request.

## Rust you will learn

- `#[test]` and `cargo test`, and tests that return a `Result` so they can use `?`.
- A unit test module, `#[cfg(test)] mod tests`, next to the code (it can see private items), and an integration
  test in the `tests/` folder (it uses only the public API, like any other crate would).
- `assert_eq!` and `expect_err`.
- Fixtures built in code: Arrow `RecordBatch`es registered as tables with `Session::register_batches`, so there are
  no fixture files to keep in sync.

## Run it

```sh
cd day25-test-your-pipeline
cargo test
```

You should see four passing tests (the hashes in file names and the timings differ on your machine):

```text
running 2 tests
test tests::a_renamed_column_is_a_clear_error ... ok
test tests::three_orders_give_a_known_total ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/sessions.rs (target/debug/deps/sessions-c35c904ea6b0c999)

running 2 tests
test a_gap_of_exactly_30_minutes_keeps_the_session ... ok
test two_users_have_three_sessions ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
```

The whole run is in [`expected_output.txt`](expected_output.txt). There is no `cargo run` today: this folder is a
library, and the tests are the program.

## What the code does

[`src/lib.rs`](src/lib.rs) holds the pipeline code:

- `report_sql` and `weekly_report`: the Day 7 report (completed orders in one week, by customer segment) as one
  Spark SQL query. `weekly_report` runs it on whatever tables are called `orders` and `customers` in the session, so
  production can load CSV files and a test can register small tables in memory.
- `sessionize`: the Day 9 sessions code, unchanged. A gap of more than 30 minutes starts a new session.

Its test module has two tests:

1. `three_orders_give_a_known_total`: three orders, each chosen to test one rule. A completed order on Monday the
   14th (the first day of the week) counts, a completed order on Sunday the 20th (the last day) counts, and a
   cancelled order never counts. Expected: one row, `("Retail", 2, 170.0)`.
2. `a_renamed_column_is_a_clear_error`: the same table with `amount` renamed to `order_amount`, as an upstream export
   might do. The report must fail with the Spark error class `UNRESOLVED_COLUMN.WITH_SUGGESTION`. The test checks
   the class, not the message, because the class is the stable part. The full message even suggests the new name:

   ```text
   [UNRESOLVED_COLUMN.WITH_SUGGESTION] A column, variable, or function parameter with name `o`.`amount` cannot be resolved. Did you mean one of the following? [`o`.`status`, `c`.`segment`, `o`.`order_amount`, `o`.`order_id`, `o`.`order_date`]. SQLSTATE: 42703
   ```

[`tests/sessions.rs`](tests/sessions.rs) is an integration test for `sessionize`. A helper builds clicks from
`(event_id, user_id, "HH:MM")` tuples and casts the clock time to a timestamp with a little SQL. Two tests:

1. `a_gap_of_exactly_30_minutes_keeps_the_session`: clicks at 09:00 and 09:30 are one session.
2. `two_users_have_three_sessions`: Ana at 09:00, 09:10 and 09:41 (a 31-minute gap) has two sessions, Ben has one.

## Break it on purpose

A test you have never seen fail is hard to trust. Try these two changes, one at a time, and run `cargo test` again.

Change the date filter in `report_sql` to a half-open range:

```diff
-           AND o.order_date BETWEEN '{week_start}' AND '{week_end}'
+           AND o.order_date >= '{week_start}' AND o.order_date < '{week_end}'
```

Sunday's order drops out, and the known-answer test fails:

```text
assertion `left == right` failed
  left: [("Retail", 1, 100.0)]
 right: [("Retail", 2, 170.0)]
```

Or change "more than 30 minutes" to "30 minutes or more" in `sessionize`:

```diff
-        .or(col("gap_secs").gt(TIMEOUT_SECS));
+        .or(col("gap_secs").gt_eq(TIMEOUT_SECS));
```

Now only the exactly-30-minutes test fails (`left: 2`, `right: 1`). Run `cargo test --no-fail-fast` to see every
failing test target at once; by default cargo stops after the first target that fails.

## Run the tests in CI

[`ci/tests.yml`](ci/tests.yml) is an example GitHub Actions workflow. To use it in your own repository, copy it to
`.github/workflows/tests.yml` (change `working-directory` and `workspaces` if your crate is somewhere else). It runs
`cargo test --locked --no-fail-fast` on every push to `main` and every pull request. In the repository settings, make
the `test` check required with branch protection, and a pull request with a red test can't be merged.

This course repository does not run the workflow itself; it is an example to copy. It was checked with
[actionlint](https://github.com/rhysd/actionlint), and its test command is the one shown above.

## Krishiv notes (0.3.2)

- String columns in query results come back as Arrow `Utf8View`, so the test reads them with `StringViewArray`.
- `WindowSpec` is not re-exported by `krishiv` 0.3.2 yet, so `Cargo.toml` adds `krishiv-session` at the same
  version, as on Day 9.
- The comparison is `Column::gt_eq` (there is no `ge`).

## Try it yourself

Add a fourth order, completed, on Sunday the 13th (the day before the week starts). The expected answer should not
change. Then find a change to the date filter that only your new row catches.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
