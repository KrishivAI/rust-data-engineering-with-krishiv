//! Stage 2, silver to gold: orders and revenue per day and region, kept in a Delta table.
//!
//! Usage: `cargo run -p gold`
//! Every run adds up all silver batches and MERGEs the totals into the gold table: new days are
//! inserted, days that got late orders are updated, and a rerun with nothing new changes nothing.

use lakehouse::{Lakehouse, Result, block_on, count, session, show};

const TOTALS: &str = "
    SELECT order_date, region,
           COUNT(*) AS orders,
           CAST(SUM(amount) AS DECIMAL(12,2)) AS revenue
    FROM silver
    GROUP BY order_date, region";

fn main() -> Result<()> {
    let lake = Lakehouse::from_env();
    let gold = lake.gold_daily_sales()?;
    let s = session()?;

    let silver = s.read().parquet([lake.silver_orders()]);
    block_on(silver.create_or_replace_temp_view("silver"))?;
    println!(
        "silver: {} orders in all batches",
        count(&s, "SELECT COUNT(*) FROM silver")?
    );
    block_on(block_on(s.sql(TOTALS))?.create_or_replace_temp_view("totals"))?;

    if !lake.gold_exists()? {
        // First run: the totals become version 0 of the Delta table.
        block_on(
            block_on(s.sql("SELECT * FROM totals"))?
                .write()
                .format("delta")
                .save(&gold),
        )?;
        println!("created the gold Delta table (version 0)");
    } else {
        // Later runs: upsert. Only rows whose numbers changed are rewritten.
        println!("MERGE into the gold table:");
        show(
            &s,
            &format!(
                "MERGE INTO delta.`{gold}` AS g
                 USING totals AS t
                 ON g.order_date = t.order_date AND g.region = t.region
                 WHEN MATCHED AND (g.orders <> t.orders OR g.revenue <> t.revenue)
                   THEN UPDATE SET orders = t.orders, revenue = t.revenue
                 WHEN NOT MATCHED THEN INSERT *"
            ),
        )?;
    }

    println!("gold.daily_sales:");
    show(
        &s,
        &format!("SELECT * FROM delta.`{gold}` ORDER BY order_date, region"),
    )?;
    Ok(())
}
