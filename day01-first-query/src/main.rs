//! Day 1: your first Krishiv query from Rust.
//! Reads a sales CSV and reports orders and revenue per region with Spark SQL.

use arrow_cast::pretty::pretty_format_batches;
use futures::executor::block_on;
use krishiv::Session;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // One in-process engine: no JVM, no cluster.
    let session = Session::new()?;

    // Read the CSV with a header row and let the engine infer column types.
    let sales = session
        .read()
        .format("csv")
        .option("header", "true")
        .option("inferSchema", "true")
        .load(["data/sales.csv"]);

    // Give it a name so SQL can see it.
    block_on(sales.create_or_replace_temp_view("sales"))?;

    let report = block_on(session.sql(
        "SELECT region,
                COUNT(*)                              AS orders,
                SUM(quantity)                         AS units,
                ROUND(SUM(quantity * unit_price), 2)  AS revenue
         FROM sales
         GROUP BY region
         ORDER BY revenue DESC",
    ))?;

    // Actions return Arrow record batches.
    let batches = block_on(report.collect())?;
    println!("{}", pretty_format_batches(&batches)?);
    Ok(())
}
