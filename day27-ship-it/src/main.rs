//! Day 27: ship it.
//! The Day 3 cleaner and the Day 5 quality gate as one nightly job:
//! read the CSV export, clean it, check it, write Parquet, and keep a
//! record of every run. Settings come from environment variables, so
//! the same binary runs from cargo, cron or a container.

use std::fs;
use std::process::ExitCode;
use std::time::Instant;

use arrow_cast::display::array_value_to_string;
use arrow_cast::pretty::pretty_format_batches;
use futures::executor::block_on;
use krishiv::arrow::datatypes::ArrowError;
use krishiv::functions::{col, count_star, expr, lit};
use krishiv::{DataFrame, Session, TextOptions};
use tracing::{Level, error, info, warn};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::fmt;
use tracing_subscriber::prelude::*;

/// The types we expect, instead of letting the engine guess (Day 3).
const SCHEMA: &str = "order_id INT, order_date DATE, region STRING, \
                      product STRING, quantity INT, unit_price DOUBLE";

/// Settings for one run, read from the environment.
struct Job {
    input: String,
    output: String,
    runs: String,
}

/// An environment variable, or a default when it is not set.
fn env_or(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}

impl Job {
    fn from_env() -> Job {
        Job {
            input: env_or("INPUT", "data/orders_export.csv"),
            output: env_or("OUTPUT", "out/orders_parquet"),
            runs: env_or("RUNS", "out/runs"),
        }
    }
}

/// Readable lines by default; the engine's JSON records with LOG_FORMAT=json.
/// LOG picks what the readable lines show: our job's steps and the engine's warnings.
fn init_logs() {
    if std::env::var("LOG_FORMAT").as_deref() == Ok("json") {
        // One JSON object per event, at most 50 per second from each place in the code.
        let _ = krishiv_session::logging::install_json_logs(50);
        return;
    }
    let filter: Targets = env_or("LOG", "nightly=info,krishiv=warn")
        .parse()
        .unwrap_or_else(|_| Targets::new().with_default(Level::INFO));
    tracing_subscriber::registry()
        .with(fmt::layer().with_writer(std::io::stderr).with_ansi(false))
        .with(filter)
        .init();
}

/// Counts the rows that break a rule; a key that appears twice counts once.
fn count_bad(rule: &str, orders: &DataFrame) -> krishiv::Result<u64> {
    let bad = match rule {
        "region is never null" => orders.filter(col("region").is_null()),
        "order_id is unique" => orders
            .group_by([col("order_id")])
            .agg([count_star().alias("n")])
            .filter(col("n").gt(lit(1))),
        "quantity >= 1" => orders.filter(col("quantity").lt(lit(1))),
        _ => orders.filter(col("unit_price").lt(lit(0.0))),
    };
    block_on(bad.count())
}

const RULES: [&str; 4] = [
    "region is never null",
    "order_id is unique",
    "quantity >= 1",
    "unit_price >= 0",
];

/// How a run ended when it did not succeed.
enum Stop {
    /// The data broke a rule: nothing was written.
    Gate(usize),
    /// The engine could not run a query (missing file, bad column, ...).
    Engine(krishiv::Error),
    /// A result could not be turned into text.
    Format(ArrowError),
}

impl From<ArrowError> for Stop {
    fn from(e: ArrowError) -> Self {
        Stop::Format(e)
    }
}

impl From<krishiv::Error> for Stop {
    fn from(e: krishiv::Error) -> Self {
        Stop::Engine(e)
    }
}

fn run(job: &Job) -> Result<(), Stop> {
    let session = Session::new()?;

    // The run's name: its start time, from the engine's own clock.
    let now = block_on(session.sql("SELECT date_format(current_timestamp(), 'yyyyMMdd-HHmmss')"))?;
    let batches = block_on(now.collect())?;
    let run_id = array_value_to_string(batches[0].column(0), 0)?;
    info!(run_id, input = job.input, "run started");

    // 1. Read and clean (Day 3).
    let raw = session
        .read()
        .schema_ddl(SCHEMA)?
        .format("csv")
        .option("header", "true")
        .load([&job.input]);
    let clean = raw
        .with_column("region", expr("initcap(trim(region))")?)
        .filter(
            col("order_date")
                .is_not_null()
                .and(col("unit_price").is_not_null())
                .and(col("quantity").gt(lit(0))),
        );
    let rows_in = block_on(raw.count())?;
    let kept = block_on(clean.count())?;
    info!(rows_in, kept, dropped = rows_in - kept, "cleaned");

    // 2. The quality gate (Day 5): stop before anything is written.
    let mut failed = 0;
    for rule in RULES {
        let bad = count_bad(rule, &clean)?;
        if bad == 0 {
            info!(rule, "check passed");
        } else {
            error!(rule, bad, "check failed");
            failed += 1;
        }
    }
    if failed > 0 {
        return Err(Stop::Gate(failed));
    }

    // 3. Write Parquet, one folder per region.
    block_on(
        clean
            .write()
            .mode("overwrite")
            .partition_by(["region"])
            .option("compression", "zstd")
            .parquet(&job.output),
    )?;
    info!(path = job.output, "parquet written");

    // 4. Read it back, and keep the summary and the query profile of this run.
    block_on(
        session
            .read()
            .parquet([&job.output])
            .create_or_replace_temp_view("orders"),
    )?;
    let summary = block_on(session.sql(
        "SELECT region, COUNT(*) AS orders, ROUND(SUM(quantity * unit_price), 2) AS revenue
         FROM orders GROUP BY region ORDER BY region",
    ))?;
    let (rows, profile) = block_on(summary.collect_with_profile())?;
    let table = pretty_format_batches(&rows)?.to_string();
    let dir = format!("{}/{run_id}", job.runs);
    let saved = fs::create_dir_all(&dir)
        .and_then(|()| fs::write(format!("{dir}/summary.txt"), format!("{table}\n")))
        .and_then(|()| {
            fs::write(
                format!("{dir}/profile.txt"),
                profile.to_text(TextOptions::default()),
            )
        });
    match saved {
        Ok(()) => info!(dir, "run record saved"),
        Err(e) => warn!(dir, error = %e, "could not save the run record"),
    }
    println!("{table}");
    Ok(())
}

fn main() -> ExitCode {
    init_logs();
    let job = Job::from_env();
    let started = Instant::now();
    let result = run(&job);
    let ms = started.elapsed().as_millis();
    match result {
        Ok(()) => {
            info!(ms, "run finished");
            ExitCode::SUCCESS
        }
        Err(Stop::Gate(failed)) => {
            error!(failed, ms, "quality gate failed: nothing written");
            ExitCode::from(1)
        }
        Err(Stop::Engine(e)) => {
            error!(
                class = e.error_class().name(),
                reason = e.message(),
                ms,
                "run failed"
            );
            ExitCode::from(2)
        }
        Err(Stop::Format(e)) => {
            error!(error = %e, ms, "run failed");
            ExitCode::from(2)
        }
    }
}
