# Day 27: Ship it

The Day 3 CSV-to-Parquet cleaner and the Day 5 quality gate, as **one binary that runs every night by itself**:
it reads the night's CSV export, cleans it, checks it, writes Parquet (one folder per region), and leaves logs you
can read plus a record of every run. Then we build a small two-stage Docker image and schedule it with cron or
GitHub Actions.

## Rust you will learn

- Settings from environment variables, and exit codes a scheduler understands
- Logging with [`tracing`](https://docs.rs/tracing): messages with named fields
- The release profile in `Cargo.toml` (`codegen-units`, `lto`, `strip`), and why `panic` stays `unwind` here
- A two-stage Dockerfile: compile with the Rust image, ship only the binary

## Krishiv API used

- `Session`, `read().schema_ddl(..).format("csv")`, `filter`, `group_by`, `write().partition_by(..).parquet(..)` (Days 3 and 5)
- `DataFrame::collect_with_profile()`: the rows **and** the query profile (`EXPLAIN ANALYZE`) from one run,
  saved as `out/runs/<run>/profile.txt`
- The `telemetry-logs` feature: `krishiv_session::logging::install_json_logs`, the engine's JSON log records
  (query ids, the query text with every literal replaced by `?`), used when `LOG_FORMAT=json`

## Run it

```sh
cargo run --release
```

| Variable     | Default                  | What it does                                          |
|--------------|--------------------------|-------------------------------------------------------|
| `INPUT`      | `data/orders_export.csv` | The night's CSV export                                |
| `OUTPUT`     | `out/orders_parquet`     | Parquet output, one folder per region                 |
| `RUNS`       | `out/runs`               | One folder per run: `summary.txt` and `profile.txt`   |
| `LOG`        | `nightly=info,krishiv=warn` | What the readable logs show                        |
| `LOG_FORMAT` | (readable lines)         | `json`: Krishiv's JSON log records instead            |

Exit codes: `0` all checks passed and the Parquet is written; `1` the data broke a rule and nothing was written;
`2` the job itself failed (for example a missing input file).

Try a bad night:

```sh
python3 tools/make_bad_night.py data/orders_export.csv bad/orders_export.csv
INPUT=bad/orders_export.csv cargo run --release; echo "exit code $?"
```

Expected output of a good night is in [`expected_output.txt`](expected_output.txt). `check_with_python.py` applies
the same cleaning rules with the Python standard library only, and prints the same counts and revenue.

## Docker

```sh
docker build -t krishiv-nightly:day27 .
mkdir -p out
docker run --rm --network none --user "$(id -u):$(id -g)" \
  -v "$PWD/data:/data:ro" -v "$PWD/out:/out" krishiv-nightly:day27
```

The image has no Rust toolchain, no shell and no package manager: only the binary on
`gcr.io/distroless/cc-debian12:nonroot`.

## Schedule it

- [`deploy/crontab.example`](deploy/crontab.example): run at 02:30 every night with cron.
- [`deploy/nightly.yml`](deploy/nightly.yml): the same with a GitHub Actions schedule. It is an example: copy it to
  `.github/workflows/` in your own repository to use it.

## Data

`data/orders_export.csv` is synthetic (100,000 orders, no real people), made by `tools/make_messy_orders.py`
(the Day 3 generator, same seed).

## Video

Video link: _coming soon_

[Back to the course](../README.md)
