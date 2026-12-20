# Day 29: Capstone: a mini lakehouse

Raw CSV and JSON files land. One Rust stage cleans them into Parquet (silver). The next stage MERGEs daily
totals into a Delta Lake table (gold). Then `krishiv server` serves the gold table, and a small Node.js
dashboard asks it for the numbers over the network. Every stage is built with the Krishiv Rust API.

```text
landing/  (CSV + JSON)  ──silver──▶  silver/orders/  (Parquet)  ──gold──▶  gold/daily_sales  (Delta)
                                                                                │
                                         node dashboard.mjs  ◀── krishiv server ┘  (port 15002)
```

## Rust you will learn

Structuring a larger project as a **cargo workspace**: one crate per stage, and the code they share in a
library crate.

```text
Cargo.toml          the workspace: members and shared dependency versions
lakehouse/          library crate: where the layers live, one session, printing helpers, the batch-day check
silver/             binary: landing -> silver   (cargo run -p silver -- 2027-01-19)
gold/               binary: silver -> gold      (cargo run -p gold)
report/             binary: the dashboard numbers from Rust   (cargo run -p report)
dashboard/          Node.js: the same numbers through krishiv server
tools/make_landing.py   makes the synthetic landing files (seed 42)
check_with_python.py    plain-Python cross-check from the raw files
```

The stages share one `[workspace.dependencies]` list, so every crate uses the same `krishiv` version, and one
`Cargo.lock`. The library crate re-exports what the stages need (`Session`, `block_on`, `Result`), so a stage's
own `Cargo.toml` has a single dependency: `lakehouse`.

## The data

Synthetic orders from a made-up shop (no real people), made by `tools/make_landing.py`:

- `data/landing/customers.json`: 300 customers as JSON lines, each with a region.
- `data/landing/2027-01-19/orders.csv`: one day's export, 6,040 rows.
- `data/landing/2027-01-20/orders.csv`: the next day's export, 6,840 rows, including 300 late orders placed on the 19th.

Each export has the usual mess: 40 resent (duplicate) rows, blank or `N/A` amounts, a few negative amounts,
cancelled orders and orders from customer ids we don't know.

## Run it

Needs Rust 1.97+ and, for the dashboard, Node.js 22+.

```bash
cargo run --release -p silver -- 2027-01-19   # landing -> silver
cargo run --release -p gold                   # creates the Delta table (version 0)
cargo run --release -p silver -- 2027-01-20   # the next day lands
cargo run --release -p gold                   # MERGE: 4 rows updated, 4 inserted
cargo run --release -p gold                   # again: 0 rows changed
cargo run --release -p report                 # the dashboard numbers, from Rust
```

The rules in the silver stage: drop exact duplicates, amounts that are missing, not a number or not positive,
cancelled orders and unknown customers. Rerunning a day replaces that day's silver folder, and the gold stage
recomputes the totals from all of silver and only rewrites rows whose numbers changed, so every step is safe to run
twice.

### Serve the gold table to JavaScript

`krishiv server` comes with the Krishiv CLI. Build it with the Arrow Flight SQL endpoint and Delta support:

```bash
cargo install krishiv-cli --version 0.3.2 --locked --no-default-features --features flight-sql,delta
krishiv server          # Spark Connect + Arrow Flight SQL on 127.0.0.1:15002
```

It binds to your own machine (loopback) by default. To serve other machines it needs authentication and TLS
(`krishiv.auth.*`, `krishiv.server.tls.*`). In a second terminal, from this folder:

```bash
cd dashboard
npm install
node dashboard.mjs      # set KRISHIV_REMOTE / KRISHIV_TOKEN for another server
```

`@krishivai/krishiv` in remote mode needs no engine binary: the engine runs in the server. The dashboard sends
exactly the query that `report` runs, and the two answers must match.

## Check it

`expected_output.txt` has every stage's output from the run used in the video. Cross-check from the raw files with
plain Python:

```bash
python3 check_with_python.py
```

| region | orders | revenue |
|---|---:|---:|
| South | 3,233 | 652,589.47 |
| North | 3,113 | 626,505.04 |
| West | 3,050 | 624,802.45 |
| East | 2,595 | 525,572.28 |

Rust (`report`), Node.js through `krishiv server`, and plain Python agree on all four rows.

`cargo test` runs the tests of the shared crate (the batch-day check).

## Video

Video link: _coming soon_

[Back to the course](../README.md)
