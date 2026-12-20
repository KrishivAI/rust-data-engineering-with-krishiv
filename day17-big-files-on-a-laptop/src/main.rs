//! Day 17: big files on a laptop.
//! Exports every West-region order from a big sales CSV to a new CSV, one record
//! batch at a time, so the whole result is never held in memory at once.
//! Ctrl+C stops the export cleanly: dropping the stream cancels the query.
//!
//!     cargo run --release            # stream the rows to out/west_orders.csv
//!     cargo run --release -- collect # same export, but collect() everything first

use std::fs::{self, File};
use std::io::BufWriter;
use std::time::Instant;

use futures::StreamExt;
use krishiv::functions::{col, lit};
use krishiv::{DataFrame, Session};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const INPUT: &str = "data/big_sales.csv";
const OUTPUT: &str = "out/west_orders.csv";
const PARTIAL: &str = "out/west_orders.csv.partial";

/// Every West-region order. Nothing runs yet: a DataFrame is only a plan.
fn west_orders(session: &Session) -> Result<DataFrame> {
    let sales = session
        .read()
        .format("csv")
        .option("header", "true")
        .schema_ddl(
            "order_id BIGINT, order_date DATE, region STRING, \
             product STRING, quantity INT, unit_price DOUBLE",
        )?
        .load([INPUT]);
    Ok(sales.filter(col("region").eq(lit("West"))))
}

/// How the export ended.
enum Outcome {
    Finished(u64),
    Cancelled(u64),
}

/// Streams the result batch by batch into a CSV file.
/// This code holds only the batch in hand, never the whole result.
async fn export_streaming(
    df: &DataFrame,
    writer: &mut arrow_csv::Writer<BufWriter<File>>,
) -> Result<Outcome> {
    let mut stream = df.execute_stream().await?;
    let mut rows: u64 = 0;
    let mut next_report: u64 = 1_000_000;

    // Ctrl+C is a future too: it completes when the user presses the keys.
    let ctrl_c = tokio::signal::ctrl_c();
    tokio::pin!(ctrl_c);

    loop {
        tokio::select! {
            batch = stream.next() => match batch {
                Some(batch) => {
                    let batch = batch?;
                    writer.write(&batch)?;
                    rows += batch.num_rows() as u64;
                    if rows >= next_report {
                        println!("  {rows:>10} rows written");
                        next_report += 1_000_000;
                    }
                }
                None => return Ok(Outcome::Finished(rows)),
            },
            _ = &mut ctrl_c => {
                // Dropping the stream cancels the query.
                drop(stream);
                return Ok(Outcome::Cancelled(rows));
            }
        }
    }
}

/// The same export the easy way: collect() holds every result row in memory first.
async fn export_collected(
    df: &DataFrame,
    writer: &mut arrow_csv::Writer<BufWriter<File>>,
) -> Result<Outcome> {
    let batches = df.collect().await?;
    let mut rows: u64 = 0;
    for batch in &batches {
        writer.write(batch)?;
        rows += batch.num_rows() as u64;
    }
    Ok(Outcome::Finished(rows))
}

#[tokio::main]
async fn main() -> Result<()> {
    let collect_first = std::env::args().nth(1).as_deref() == Some("collect");
    let started = Instant::now();

    let session = Session::new()?;
    let west = west_orders(&session)?;

    // Write to a .partial file and rename it only when every row is in,
    // so a stopped run never leaves a file that looks complete.
    fs::create_dir_all("out")?;
    let mut writer = arrow_csv::Writer::new(BufWriter::new(File::create(PARTIAL)?));
    println!("Exporting West orders from {INPUT} ...");

    let outcome = if collect_first {
        export_collected(&west, &mut writer).await?
    } else {
        export_streaming(&west, &mut writer).await?
    };
    drop(writer); // flushes and closes the file

    match outcome {
        Outcome::Finished(rows) => {
            fs::rename(PARTIAL, OUTPUT)?;
            println!(
                "Done: {rows} rows in {OUTPUT} ({:.1} s)",
                started.elapsed().as_secs_f64()
            );

            // Check: the rows we wrote must equal what the engine counts.
            let expected = west.count().await?;
            if expected != rows {
                return Err(format!("wrote {rows} rows but count() says {expected}").into());
            }
            println!("Checked: count() also says {expected} rows");
        }
        Outcome::Cancelled(rows) => {
            fs::remove_file(PARTIAL)?;
            println!("Stopped by Ctrl+C after {rows} rows; partial file removed.");
            // A stopped export is not a success: exit non-zero so a scheduler can tell.
            return Err("export cancelled".into());
        }
    }
    Ok(())
}
