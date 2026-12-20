//! Stage 1, landing to silver: one day's raw export becomes clean, typed Parquet.
//!
//! Usage: `cargo run -p silver -- 2027-01-19`
//! Rules: drop exact duplicate rows, rows whose amount is missing, not a number or not positive,
//! cancelled orders, and orders from customers we don't know. Running a day again replaces
//! that day's silver folder, so a rerun never doubles anything.

use lakehouse::{BatchDay, Lakehouse, Result, block_on, count, session, show};

/// Typed and de-duplicated raw orders. TRY_CAST turns "N/A" into NULL instead of failing.
const TYPED: &str = "
    SELECT DISTINCT
           CAST(order_id AS BIGINT)        AS order_id,
           CAST(customer_id AS INT)        AS customer_id,
           CAST(order_ts AS TIMESTAMP)     AS order_ts,
           TRY_CAST(amount AS DECIMAL(10,2)) AS amount,
           status
    FROM raw_orders";

fn main() -> Result<()> {
    let day = BatchDay::parse(
        &std::env::args()
            .nth(1)
            .ok_or("usage: silver <YYYY-MM-DD>")?,
    )?;
    let lake = Lakehouse::from_env();
    let s = session()?;

    // Everything lands as text; we choose the types ourselves.
    let raw = s
        .read()
        .format("csv")
        .option("header", "true")
        .load([lake.landed_orders(&day)]);
    block_on(raw.create_or_replace_temp_view("raw_orders"))?;
    let customers = s.read().format("json").load([lake.customers()]);
    block_on(customers.create_or_replace_temp_view("customers"))?;
    block_on(block_on(s.sql(TYPED))?.create_or_replace_temp_view("typed"))?;

    let landed = count(&s, "SELECT COUNT(*) FROM raw_orders")?;
    let distinct = count(&s, "SELECT COUNT(*) FROM typed")?;
    println!(
        "batch {}: {landed} rows landed, {} exact duplicates",
        day.as_str(),
        landed - distinct
    );

    println!("What happens to each row:");
    show(
        &s,
        "SELECT CASE WHEN t.amount IS NULL         THEN 'drop: amount missing or not a number'
                     WHEN t.amount <= 0            THEN 'drop: amount not positive'
                     WHEN t.status = 'cancelled'   THEN 'drop: cancelled'
                     WHEN c.customer_id IS NULL    THEN 'drop: unknown customer'
                     ELSE 'keep' END AS outcome,
                COUNT(*) AS orders
         FROM typed t LEFT JOIN customers c ON t.customer_id = c.customer_id
         GROUP BY 1 ORDER BY 1",
    )?;

    let silver = block_on(s.sql(
        "SELECT t.order_id, t.customer_id, CAST(t.order_ts AS DATE) AS order_date, c.region, t.amount
         FROM typed t JOIN customers c ON t.customer_id = c.customer_id
         WHERE t.amount > 0 AND t.status <> 'cancelled'",
    ))?;
    let out = lake.silver_batch(&day);
    block_on(silver.write().mode("overwrite").parquet(&out))?;

    let kept = count(&s, &format!("SELECT COUNT(*) FROM parquet.`{out}`"))?;
    println!("wrote {kept} silver rows to {out}");
    Ok(())
}
