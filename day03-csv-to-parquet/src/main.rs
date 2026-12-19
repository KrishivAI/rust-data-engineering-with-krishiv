//! Day 3: a CSV to Parquet tool.
//! Cleans a messy CSV export and writes it as partitioned, compressed Parquet.

use arrow_cast::pretty::pretty_format_batches;
use futures::executor::block_on;
use krishiv::Session;
use krishiv::functions::{col, expr, lit};

/// The types we expect, instead of letting the engine guess.
const SCHEMA: &str = "order_id INT, order_date DATE, region STRING, \
                      product STRING, quantity INT, unit_price DOUBLE";

/// Settings for one run, filled from the command line.
struct Config {
    input: String,
    output: String,
    compression: String,
}

impl Config {
    /// Takes ownership of the arguments: each String moves into the struct.
    fn from_args(mut args: impl Iterator<Item = String>) -> Result<Config, String> {
        let usage = "usage: csv2parquet <input.csv> <output_dir> [compression]";
        args.next(); // skip the program name
        let input = args.next().ok_or(usage)?;
        let output = args.next().ok_or(usage)?;
        let compression = args.next().unwrap_or_else(|| "zstd".to_string());
        Ok(Config {
            input,
            output,
            compression,
        })
    }
}

/// Borrows the settings (&Config): it reads them, it doesn't take them.
fn describe(config: &Config) {
    println!(
        "{} -> {} ({})",
        config.input, config.output, config.compression
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_args(std::env::args())?;
    describe(&config);
    let session = Session::new()?;

    // 1. Read with an explicit schema: a value that doesn't fit its type becomes null.
    let raw = session
        .read()
        .schema_ddl(SCHEMA)?
        .format("csv")
        .option("header", "true")
        .load([&config.input]);

    // 2. Clean: tidy the region names, drop rows we can't trust.
    let clean = raw
        .with_column("region", expr("initcap(trim(region))")?)
        .filter(
            col("order_date")
                .is_not_null()
                .and(col("unit_price").is_not_null())
                .and(col("quantity").gt(lit(0))),
        );

    let rows_in = block_on(raw.count())?;
    let rows_out = block_on(clean.count())?;
    println!(
        "read {rows_in} rows, kept {rows_out}, dropped {}",
        rows_in - rows_out
    );

    // 3. Write Parquet, one folder per region, compressed.
    block_on(
        clean
            .write()
            .mode("overwrite")
            .partition_by(["region"])
            .option("compression", &config.compression)
            .parquet(&config.output),
    )?;

    // 4. Verify: read the Parquet back. The region column comes from the folder names.
    let back = session.read().parquet([&config.output]);
    block_on(back.create_or_replace_temp_view("orders"))?;
    let check = block_on(session.sql(
        "SELECT region, COUNT(*) AS orders, ROUND(SUM(quantity * unit_price), 2) AS revenue
         FROM orders GROUP BY region ORDER BY region",
    ))?;
    println!(
        "wrote {} with {} compression, read back:",
        config.output, config.compression
    );
    println!("{}", pretty_format_batches(&block_on(check.collect())?)?);
    Ok(())
}
