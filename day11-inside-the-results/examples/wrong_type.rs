//! Downcasting to the wrong array type gives an error you can handle, not a crash.

use day11_inside_the_results::{TOP_PRODUCTS, column};
use futures::executor::block_on;
use krishiv::Session;
use krishiv::arrow::array::StringArray;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let session = Session::new()?;
    let sales = session
        .read()
        .format("csv")
        .option("header", "true")
        .option("inferSchema", "true")
        .load(["data/sales.csv"]);
    block_on(sales.create_or_replace_temp_view("sales"))?;
    let batches = block_on(block_on(session.sql(TOP_PRODUCTS))?.collect())?;

    // product comes back as Utf8View, so asking for a plain StringArray fails.
    let product = column::<StringArray>(&batches[0], "product")?;
    println!("{product:?}");
    Ok(())
}
