# Rust data engineering with Krishiv

Study material for the video series **Rust data engineering with Krishiv**: 15 practical episodes, one every other
day for 30 days. Each episode solves a real data engineering task in Rust with
[Krishiv Engine](https://krishiv.ai/engine), and each day has its own folder here with code you can run and change.

Krishiv runs Spark-style SQL and DataFrames inside your own Rust program, on Apache Arrow, with no JVM and no cluster.

## Who this is for

- You want to learn data engineering in Rust, or Rust through data engineering.
- You know some SQL. You don't need to know Rust already: each day explains the Rust it uses.
- You have a laptop with macOS or Linux. Windows users can follow along in WSL.

## Set up your computer

1. Install Rust with [rustup](https://rustup.rs). On macOS or Linux:

   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Make sure you have Rust 1.97 or newer (the `krishiv` crate needs it):

   ```sh
   rustup update
   rustc --version
   ```

3. Get the code:

   ```sh
   git clone https://github.com/KrishivAI/rust-data-engineering-with-krishiv.git
   cd rust-data-engineering-with-krishiv
   ```

## Run a day

Every day with code is a package in one Cargo workspace. Go into the day's folder and run it there, so the program
finds its `data/` folder:

```sh
cd day01-first-query
cargo run --release
```

The first build downloads and compiles the dependencies, so it can take 10 minutes or more. Later builds are much faster.
Each day's README says what the program does, what output to expect and what to try next.

## Schedule

| Day | Episode | Video | Code |
| --- | --- | --- | --- |
| 1 | [Your first query from Rust](day01-first-query/) | _coming soon_ | Ready |
| 3 | [A CSV to Parquet tool](day03-csv-to-parquet/) | _coming soon_ | Coming soon |
| 5 | [A data quality gate](day05-data-quality-gate/) | _coming soon_ | Coming soon |
| 7 | [Orders and customers report](day07-orders-customers-report/) | _coming soon_ | Coming soon |
| 9 | [Clickstream sessions](day09-clickstream-sessions/) | _coming soon_ | Coming soon |
| 11 | [Inside the results](day11-inside-the-results/) | _coming soon_ | Coming soon |
| 13 | [Mask PII with a Rust SQL function](day13-mask-pii-udf/) | _coming soon_ | Coming soon |
| 15 | [A custom aggregate](day15-custom-aggregate/) | _coming soon_ | Coming soon |
| 17 | [Big files on a laptop](day17-big-files-on-a-laptop/) | _coming soon_ | Coming soon |
| 19 | [Slow query clinic](day19-slow-query-clinic/) | _coming soon_ | Coming soon |
| 21 | [Data in the cloud](day21-data-in-the-cloud/) | _coming soon_ | Coming soon |
| 23 | [Daily upserts with Delta Lake](day23-delta-lake-upserts/) | _coming soon_ | Coming soon |
| 25 | [Test your pipeline](day25-test-your-pipeline/) | _coming soon_ | Coming soon |
| 27 | [Ship it](day27-ship-it/) | _coming soon_ | Coming soon |
| 29 | [Capstone: a mini lakehouse](day29-capstone-mini-lakehouse/) | _coming soon_ | Coming soon |

Code is added on the day its episode comes out. The plan for later days may still change.

## How each day is laid out

```text
dayNN-topic/
├── README.md      the goal, the Rust you learn, how to run it, things to try
├── Cargo.toml     the day's package
├── data/          small, made-up sample data
└── src/main.rs    the program from the video
```

All sample data is synthetic and small enough to keep in Git. No real people or companies are in it. The scripts
that make it are in [`tools/`](tools/), so you can make bigger files to experiment with.

## Questions and fixes

If something doesn't build or run as the README says, open an issue with the day, your operating system and the
output of `rustc --version`.

## Licence

The code and material in this repository are MIT licensed. See [LICENSE](LICENSE). The `krishiv` crate itself is
Apache-2.0.

Krishiv is a trademark of Krishiv AI. Other names are trademarks of their owners; see [krishiv.ai/legal](https://krishiv.ai/legal#trademarks).
