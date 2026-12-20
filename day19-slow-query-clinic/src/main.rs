//! Day 19: Slow query clinic.
//! A report got slow. Profile it with EXPLAIN ANALYZE, fix the data layout,
//! and prove the answer didn't change.
//!
//!   cargo run --release -- prepare          write the Parquet copies (once)
//!   cargo run --release -- profile <case>   print EXPLAIN ANALYZE for one case
//!   cargo run --release -- compare          time every case and check the answers match

use std::time::{Duration, Instant};

use arrow_cast::pretty::pretty_format_batches;
use futures::executor::block_on;
use krishiv::{DataFrame, QueryProfile, Session, TextOptions};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "usage: slow-query-clinic prepare | profile <case> | compare";
const CSV: &str = "data/orders.csv";
const FLAT: &str = "data/orders_parquet";
const BY_REGION: &str = "data/orders_by_region";

/// The column types of the CSV export.
const SCHEMA: &str = "order_id BIGINT, order_date DATE, region STRING, store_id INT, \
                      customer_id INT, product STRING, category STRING, quantity INT, \
                      unit_price DOUBLE, discount DOUBLE, channel STRING";

/// The report: fourth-quarter revenue per product in the East region.
const REPORT: &str = "SELECT product, COUNT(*) AS orders,
       ROUND(SUM(quantity * unit_price * (1 - discount)), 2) AS revenue
FROM orders
WHERE region = 'East' AND order_date >= DATE '2026-10-01'
GROUP BY product
ORDER BY revenue DESC";

/// Where the orders live.
enum Layout {
    Csv,
    Parquet,
    ParquetByRegion,
}

/// One way to run the report: a layout and the SQL we run on it.
struct Case {
    name: &'static str,
    layout: Layout,
    sql: String,
}

fn cases() -> Vec<Case> {
    // The same report, with the region filter wrapped in a function.
    let wrapped = REPORT.replace("region = 'East'", "upper(region) = 'EAST'");
    vec![
        Case {
            name: "csv",
            layout: Layout::Csv,
            sql: REPORT.to_string(),
        },
        Case {
            name: "parquet",
            layout: Layout::Parquet,
            sql: REPORT.to_string(),
        },
        Case {
            name: "by_region",
            layout: Layout::ParquetByRegion,
            sql: REPORT.to_string(),
        },
        Case {
            name: "by_region_upper",
            layout: Layout::ParquetByRegion,
            sql: wrapped,
        },
    ]
}

fn read_csv(session: &Session) -> Result<DataFrame> {
    Ok(session
        .read()
        .schema_ddl(SCHEMA)?
        .format("csv")
        .option("header", "true")
        .load([CSV]))
}

fn orders(session: &Session, layout: &Layout) -> Result<DataFrame> {
    Ok(match layout {
        Layout::Csv => read_csv(session)?,
        Layout::Parquet => session.read().parquet([FLAT]),
        Layout::ParquetByRegion => session.read().parquet([BY_REGION]),
    })
}

/// The report as a lazy DataFrame: nothing runs until we collect it.
fn report(session: &Session, case: &Case) -> Result<DataFrame> {
    block_on(orders(session, &case.layout)?.create_or_replace_temp_view("orders"))?;
    Ok(block_on(session.sql(&case.sql))?)
}

/// Writes the CSV export twice as Parquet: one plain copy, one with a folder per region.
fn prepare(session: &Session) -> Result<()> {
    let start = Instant::now();
    let raw = read_csv(session)?;
    block_on(raw.write().mode("overwrite").parquet(FLAT))?;
    block_on(
        raw.write()
            .mode("overwrite")
            .partition_by(["region"])
            .option("maxRecordsPerFile", "320000")
            .parquet(BY_REGION),
    )?;
    println!(
        "wrote {FLAT} and {BY_REGION} in {:.1} s",
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

/// Prints EXPLAIN ANALYZE: the plan, with what each operator really did.
fn profile(session: &Session, name: &str) -> Result<()> {
    let case = cases()
        .into_iter()
        .find(|c| c.name == name)
        .ok_or("case must be csv, parquet, by_region or by_region_upper")?;
    let profile = block_on(report(session, &case)?.explain_analyze())?;
    println!("{}", profile.to_text(TextOptions::default()));
    Ok(())
}

/// Rows and bytes the scans read, summed from the profile's operator counters.
fn scanned(profile: &QueryProfile) -> (u64, u64) {
    let count = |name: &str| -> u64 {
        profile
            .metrics
            .operators
            .values()
            .filter_map(|op| op.extra(name).and_then(|m| m.value()))
            .sum()
    };
    (count("scan_rows_decoded"), count("scan_bytes"))
}

/// The middle value, so one unusually slow or fast run can't move it.
fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

/// One profiled warm-up run (the answer and the counters), then `runs` timed runs.
fn measure(df: &DataFrame, runs: usize) -> Result<(String, QueryProfile, Vec<Duration>)> {
    let (batches, profile) = block_on(df.collect_with_profile())?;
    let answer = pretty_format_batches(&batches)?.to_string();
    let mut times = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        block_on(df.collect())?;
        times.push(start.elapsed());
    }
    Ok((answer, profile, times))
}

fn compare(session: &Session) -> Result<()> {
    const RUNS: usize = 5;
    let ms = |d: &Duration| d.as_secs_f64() * 1000.0;
    println!(
        "{:<16} {:>10} {:>16} {:>10} {:>9}",
        "case", "median ms", "range ms", "rows read", "MiB read"
    );
    let mut expected: Option<String> = None;
    for case in cases() {
        let (answer, profile, times) = measure(&report(session, &case)?, RUNS)?;
        let (rows, bytes) = scanned(&profile);
        let range = format!(
            "{:.1}-{:.1}",
            times.iter().map(ms).fold(f64::MAX, f64::min),
            times.iter().map(ms).fold(0.0, f64::max)
        );
        println!(
            "{:<16} {:>10.1} {:>16} {:>10} {:>9.1}",
            case.name,
            ms(&median(times)),
            range,
            rows,
            bytes as f64 / (1024.0 * 1024.0)
        );
        // Faster only counts if the answer is the same.
        let expected = expected.get_or_insert_with(|| answer.clone());
        if *expected != answer {
            return Err(format!("{} gave a different answer:\n{answer}", case.name).into());
        }
    }
    println!("every case gave the same answer:");
    println!("{}", expected.unwrap_or_default());
    Ok(())
}

fn main() -> Result<()> {
    if cfg!(debug_assertions) {
        eprintln!("note: this is a debug build; time it with --release");
    }
    let args: Vec<String> = std::env::args().collect();
    let session = Session::new()?;
    match args.get(1).map(String::as_str) {
        Some("prepare") => prepare(&session),
        Some("profile") => profile(&session, args.get(2).ok_or(USAGE)?),
        Some("compare") => compare(&session),
        _ => Err(USAGE.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median_ignores_one_outlier() {
        let ms = Duration::from_millis;
        assert_eq!(
            median(vec![ms(30), ms(31), ms(900), ms(29), ms(30)]),
            ms(30)
        );
    }
}
