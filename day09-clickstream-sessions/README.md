# Day 9: Clickstream sessions

## Goal

Turn raw page-view events into user sessions with window functions. A session ends when a user is quiet for more
than 30 minutes. Every click gets a session number and its position inside that session, and the program sums up
12,815 made-up clicks from 500 users.

## Rust you will learn

- Generic functions: `running_sum<P, O>` takes any list of names or columns, thanks to the bound
  `IntoIterator<Item: Into<Column>>`, so one function serves two different window calls.
- Small transforms that take a `DataFrame` and return a `DataFrame`, so a pipeline reads top to bottom and each step
  can be reused and tested.
- A `const` for a business rule, and a `#[test]` that locks in a known answer.

## Run it

```sh
cd day09-clickstream-sessions
cargo run --release
```

You should see:

```text
Tiny file, every click:
+---------+-------+-----------+---------+-------------+------------+---------+
| user_id | time  | page      | gap_min | new_session | session_no | page_no |
+---------+-------+-----------+---------+-------------+------------+---------+
| alice   | 09:00 | /home     |         | 1           | 1          | 1       |
| alice   | 09:05 | /search   | 5       | 0           | 1          | 2       |
| alice   | 09:20 | /product  | 15      | 0           | 1          | 3       |
| alice   | 10:30 | /home     | 70      | 1           | 2          | 1       |
| alice   | 10:31 | /cart     | 1       | 0           | 2          | 2       |
| alice   | 14:00 | /home     | 209     | 1           | 3          | 1       |
| alice   | 14:02 | /pricing  | 2       | 0           | 3          | 2       |
| bob     | 09:10 | /home     |         | 1           | 1          | 1       |
| bob     | 09:12 | /pricing  | 2       | 0           | 1          | 2       |
| bob     | 09:42 | /docs     | 30      | 0           | 1          | 3       |
| bob     | 10:13 | /home     | 31      | 1           | 2          | 1       |
| bob     | 10:15 | /checkout | 2       | 0           | 2          | 2       |
+---------+-------+-----------+---------+-------------+------------+---------+
Full file, one row per session, summed up:
+-------+--------+----------+-----------+-------------+
| users | clicks | sessions | avg_pages | avg_minutes |
+-------+--------+----------+-----------+-------------+
| 500   | 12815  | 1542     | 8.31      | 24.6        |
+-------+--------+----------+-----------+-------------+
Cross-check, session starts counted both ways:
+---------------+-----------+
| dataframe_api | plain_sql |
+---------------+-----------+
| 1542          | 1542      |
+---------------+-----------+
```

The same output is in [`expected_output.txt`](expected_output.txt). Bob's 09:42 click comes exactly 30 minutes after
the one before, so it stays in session 1: the rule is "more than 30 minutes".

## What the code does

[`src/main.rs`](src/main.rs) builds the pipeline from small functions:

1. `read_clicks` reads a CSV with a fixed schema (`event_time TIMESTAMP`) instead of guessing types.
2. `gap_since_previous` uses `lag` over a window (per user, in time order) to add `gap_secs`, the seconds since
   the same user's previous click.
3. `flag_new_sessions` adds `new_session`: 1 when the gap is null (first click) or over the timeout, else 0.
4. `running_sum` is the generic helper: a `WindowSpec` with `rows_between(i64::MIN, 0)` (first row up to this one)
   and `sum(value).over(window)`. `sessionize` calls it twice: the running sum of `new_session` per user is the
   session number, and the running sum of `1` per user and session is the page number.

`WindowSpec` comes from the `krishiv-session` crate, which `krishiv` is built on. In Krishiv 0.3.2 the `krishiv`
crate does not re-export it yet, so `Cargo.toml` adds `krishiv-session` at the same version. Also in 0.3.2,
`lag` from the DataFrame API needs its offset and default spelled out: `lag(x, 1, NULL)`.

## Check the answer other ways

- The program itself counts session starts again with plain Spark SQL (`LAG(...) OVER (PARTITION BY ... ORDER BY ...)`)
  and prints both counts side by side.
- [`check_with_python.py`](check_with_python.py) cuts the sessions in plain Python, without Krishiv:

  ```sh
  python3 check_with_python.py
  ```

  It prints `users 500 clicks 12815 sessions 1542 avg_pages 8.31 avg_minutes 24.6`.
- `cargo test --release` checks that the tiny file gives exactly 5 sessions.

## The data

Both files are synthetic: no real users or visits.

- `data/tiny_clicks.csv`: 12 clicks from two users, written by hand, with a known answer of 5 sessions.
- `data/clicks.csv`: made with [`gen_clicks.py`](gen_clicks.py), which always produces the same file:

  ```sh
  python3 gen_clicks.py data/clicks.csv 500
  ```

## Try this next

- Add each session's landing page (its first page). Hint: one more window function.
- Change the timeout to 10 minutes and see how the session count moves.
- Find the busiest hour of the day for session starts.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
