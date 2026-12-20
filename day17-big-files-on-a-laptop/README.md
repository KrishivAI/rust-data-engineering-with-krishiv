# Day 17: Big files on a laptop

## Goal

Export a large filtered result to a file without holding it all in memory, and stop cleanly when someone presses
Ctrl+C. The program reads a 20-million-row sales CSV (778 MB), keeps the West region (4,997,731 rows) and writes
them to `out/west_orders.csv` one record batch at a time.

## Rust you will learn

- `async`/`.await`: an async call gives you a future, and nothing runs until you await it.
- The `Stream` trait: an async iterator. `stream.next().await` gives `Some(item)` until it gives `None`.
- Cancelling by dropping: Krishiv's `execute_stream` docs say "Dropping the stream cancels the query".
- `tokio::select!` to wait on the next batch and on Ctrl+C at the same time.
- An `enum Outcome { Finished, Cancelled }` so the caller has to handle both endings.

## Run it

Make the input first. It is synthetic (no real people or orders) and the script always makes the same file. It
needs about 800 MB of disk; pass a smaller row count if you are short of space.

```sh
cd day17-big-files-on-a-laptop
python3 tools/gen_big_sales.py data/big_sales.csv 20000000
cargo run --release
```

You should see:

```text
Exporting West orders from data/big_sales.csv ...
     1000235 rows written
     2001001 rows written
     3000923 rows written
     4000243 rows written
Done: 4997731 rows in out/west_orders.csv (5.0 s)
Checked: count() also says 4997731 rows
```

The time will differ on your machine. The same output, and a Ctrl+C run, are in
[`expected_output.txt`](expected_output.txt).

Press Ctrl+C while it runs and it stops, removes the half-written `.partial` file, and exits with code 1:

```text
^CStopped by Ctrl+C after 3000923 rows; partial file removed.
Error: "export cancelled"
```

## What the code does

[`src/main.rs`](src/main.rs):

1. `west_orders` reads the CSV with a fixed schema and filters `region = 'West'`. Nothing runs yet: a `DataFrame`
   is a plan.
2. `export_streaming` calls `df.execute_stream().await?` to get a `RecordBatchStream`, then loops with
   `tokio::select!`: when a batch arrives it goes straight to an `arrow_csv::Writer`; when Ctrl+C arrives it
   drops the stream, which cancels the query.
3. `main` writes to `out/west_orders.csv.partial` and renames it to `out/west_orders.csv` only when every row is in,
   so a stopped run never leaves a file that looks complete. A cancelled run returns an error, so a scheduler sees
   exit code 1, not 0.
4. At the end the program asks the engine for `count()` on the same `DataFrame` and fails if it differs from the
   rows written.

`cargo run --release -- collect` does the same export the easy way: `collect()` every batch into memory first, then
write. Use it to compare memory.

`writer.write` is ordinary blocking file I/O inside an async function. That is fine for a command-line tool; in a
busy async server, move it to `tokio::task::spawn_blocking`.

## Check the answer other ways

- [`check_with_python.py`](check_with_python.py) counts the West rows in the input and the lines in the export with
  plain Python: `West rows in input: 4997731  rows in export: 4997731`.
- [`tools/ctrl_c_demo.py`](tools/ctrl_c_demo.py) starts the export, sends Ctrl+C (SIGINT) after a few seconds and
  prints how long the program took to stop.

## Memory, measured

Measured on a 4-core cloud machine (Intel Xeon 2.3 GHz, 15 GB RAM, Linux) with `/usr/bin/time -v` (maximum resident
set size), one run each. Your numbers will differ.

| Input rows | West rows out | Streamed peak | `collect()` peak |
|-----------:|--------------:|--------------:|-----------------:|
| 5,000,000  | 1,248,237     | 78 MB         | 123 MB           |
| 10,000,000 | 2,498,525     | 89 MB         | 199 MB           |
| 20,000,000 | 4,997,731     | 133 MB        | 336 MB           |
| 40,000,000 | 9,995,462     | 167 MB        | 615 MB           |

Repeat runs vary by about 10 MB (another 20-million-row run gave 144 MB streamed and 336 MB collected). The streamed peak grows a little (the engine's threads and buffers warm up during the first seconds), while the
collected peak grows with every result row. To see memory over time, run
[`tools/sample_rss.py`](tools/sample_rss.py) (Linux), which samples the process every 20 ms:

```sh
python3 tools/sample_rss.py rss.csv -- ./target/release/day17-big-files-on-a-laptop
```

## Try this next

- Split the export into files of 1 million rows each (`west_orders_part1.csv`, ...), each with its own `.partial`
  and rename.
- Write Parquet instead of CSV with `parquet::arrow::ArrowWriter` (it also writes one batch at a time).
- Print a progress line every 5 seconds instead of every million rows.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
