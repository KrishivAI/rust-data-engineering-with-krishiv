//! Day 15: register a custom aggregate and use it per region, in SQL and in a DataFrame.

use arrow_cast::pretty::pretty_format_batches;
use day15_custom_aggregate::{CHECK, REPORT, WeightedAvg};
use futures::executor::block_on;
use krishiv::Session;
use krishiv::arrow::array::cast::AsArray;
use krishiv::arrow::array::types::Float64Type;
use krishiv::functions::{call_udf, col};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let session = Session::new()?;
    let orders = session
        .read()
        .format("csv")
        .option("header", "true")
        .schema_ddl("order_id BIGINT, region STRING, product STRING, quantity INT, discount DOUBLE, revenue DOUBLE")?
        .load(["data/orders.csv"]);
    block_on(orders.create_or_replace_temp_view("orders"))?;

    // Step 3: one line makes weighted_avg a function in this session.
    session.register_udaf(WeightedAvg)?;

    let report = block_on(block_on(session.sql(REPORT))?.collect())?;
    println!("{}", pretty_format_batches(&report)?);

    // Validate: the custom aggregate must equal SUM(x * w) / SUM(w) for every region.
    let gaps = block_on(block_on(session.sql(CHECK))?.collect())?;
    println!("{}", pretty_format_batches(&gaps)?);
    let gap = gaps[0].column(0).as_primitive::<Float64Type>().value(0);
    if gap > 1e-9 {
        return Err(format!("weighted_avg is off by {gap}").into());
    }
    println!("check passed: weighted_avg = SUM(x * w) / SUM(w) in every region\n");

    // The same aggregate from the DataFrame API.
    let by_region = orders
        .group_by([col("region")])
        .agg([call_udf("weighted_avg", [col("discount"), col("revenue")]).alias("weighted")])
        .order_by([col("region")]);
    println!(
        "{}",
        pretty_format_batches(&block_on(by_region.collect())?)?
    );
    Ok(())
}
