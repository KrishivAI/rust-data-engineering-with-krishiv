//! Prints the physical plan of the per-region query, to see where the
//! aggregate's partial state (sum_xw, sum_w) is built and merged.

use arrow_cast::pretty::pretty_format_batches;
use day15_custom_aggregate::WeightedAvg;
use futures::executor::block_on;
use krishiv::Session;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let session = Session::new()?;
    let orders = session
        .read()
        .format("csv")
        .option("header", "true")
        .schema_ddl("order_id BIGINT, region STRING, product STRING, quantity INT, discount DOUBLE, revenue DOUBLE")?
        .load(["data/orders.csv"]);
    block_on(orders.create_or_replace_temp_view("orders"))?;
    session.register_udaf(WeightedAvg)?;
    let plan = block_on(session.sql(
        "EXPLAIN SELECT region, weighted_avg(discount, revenue) AS weighted FROM orders GROUP BY region",
    ))?;
    println!("{}", pretty_format_batches(&block_on(plan.collect())?)?);
    Ok(())
}
