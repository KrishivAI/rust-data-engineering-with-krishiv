//! Locks in the answer: if a later engine release changes it, this test fails.

use day11_inside_the_results::{ProductRow, TOP_PRODUCTS, rows, total_units};
use futures::executor::block_on;
use krishiv::Session;

#[test]
fn laptop_is_the_top_product() -> Result<(), Box<dyn std::error::Error>> {
    let session = Session::new()?;
    let sales = session
        .read()
        .format("csv")
        .option("header", "true")
        .option("inferSchema", "true")
        .load(["data/sales.csv"]);
    block_on(sales.create_or_replace_temp_view("sales"))?;
    let batches = block_on(block_on(session.sql(TOP_PRODUCTS))?.collect())?;

    let first = rows(&batches[0])?;
    let expected = ProductRow {
        product: "Laptop",
        units: 6172,
        revenue: 5_548_628.0,
    };
    assert_eq!(first[0], expected);
    assert_eq!(total_units(&batches)?, 30_133);
    Ok(())
}
