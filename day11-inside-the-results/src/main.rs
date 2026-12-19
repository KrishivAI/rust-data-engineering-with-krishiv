//! Episode 6: serve a query's results as JSON for a dashboard.

use arrow_cast::pretty::pretty_format_batches;
use day11_inside_the_results::{TOP_PRODUCTS, rows, to_json, total_units};
use futures::executor::block_on;
use krishiv::Session;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let session = Session::new()?;
    let sales = session
        .read()
        .format("csv")
        .option("header", "true")
        .option("inferSchema", "true")
        .load(["data/sales.csv"]);
    block_on(sales.create_or_replace_temp_view("sales"))?;
    let report = block_on(session.sql(TOP_PRODUCTS))?;

    // What comes back: a schema, then a list of Arrow record batches.
    let schema = block_on(report.schema())?;
    for field in schema.fields() {
        println!("{}: {}", field.name(), field.data_type());
    }
    let batches = block_on(report.collect())?;
    let row_count: usize = batches.iter().map(|b| b.num_rows()).sum();
    println!("{} batch(es), {row_count} rows", batches.len());
    println!("{}", pretty_format_batches(&batches)?);

    // Borrow the rows out of the batches, then build the JSON body.
    let mut products = Vec::new();
    for batch in &batches {
        products.extend(rows(batch)?);
    }
    let body = to_json(&products, total_units(&batches)?);
    println!("{}", serde_json::to_string_pretty(&body)?);
    Ok(())
}
