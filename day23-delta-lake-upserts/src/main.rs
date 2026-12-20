//! Day 23: daily upserts with Delta Lake.
//! Each day a file of new and changed customers is merged into a Delta table.
//! The job is safe to run twice: a file that is already in the table changes nothing.
//!
//! Run: cargo run --release -- data/customers_day2.csv

mod config;
mod load;
mod merge;

use std::process::ExitCode;

use futures::executor::block_on;
use krishiv::Session;

use crate::config::Config;
use crate::merge::Outcome;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Runs a query that returns one number and gives back that number.
pub fn scalar(session: &Session, query: &str) -> Result<i64> {
    let batches = block_on(async { session.sql(query).await?.collect().await })?;
    let batch = batches.first().ok_or("query returned no rows")?;
    let text = arrow_cast::display::array_value_to_string(batch.column(0), 0)?;
    Ok(text.parse().unwrap_or(0))
}

fn run(config: &Config) -> Result<()> {
    let session = Session::builder().build()?;
    let rows = load::load_updates(&session, config)?;
    println!("Day file: {} ({rows} rows)", config.input.display());

    if merge::table_exists(config) {
        let before = merge::table_state(&session, config)?;
        println!(
            "Table {}: version {}, {} customers",
            config.table.display(),
            before.version,
            before.rows
        );
    } else {
        println!("Table {}: not there yet", config.table.display());
    }

    match merge::upsert(&session, config)? {
        Outcome::Created { rows } => println!("Created the table with {rows} customers"),
        Outcome::Merged { updated, inserted } => {
            println!("MERGE: {updated} updated, {inserted} inserted")
        }
        Outcome::NothingToDo => println!("Nothing to do: this file is already in the table"),
    }

    let after = merge::table_state(&session, config)?;
    println!(
        "Table now: version {}, {} customers, checksum {}",
        after.version, after.rows, after.checksum
    );
    Ok(())
}

fn main() -> ExitCode {
    let config = match Config::from_args(std::env::args().skip(1)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    match run(&config) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}
