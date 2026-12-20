//! What goes wrong without the `updated_at` guard: a plain upsert, run late.
//! Builds lake/naive from days 1, 2 and 3, then runs day 2 again.
//!
//! Run: cargo run --release --example naive_merge

use arrow_cast::pretty::pretty_format_batches;
use futures::executor::block_on;
use krishiv::Session;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const TABLE: &str = "lake/naive";
const SCHEMA: &str =
    "customer_id BIGINT, name STRING, email STRING, city STRING, tier STRING, updated_at TIMESTAMP";

fn query(session: &Session, sql: &str) -> Result<String> {
    let batches = block_on(async { session.sql(sql).await?.collect().await })?;
    Ok(pretty_format_batches(&batches)?.to_string())
}

fn load(session: &Session, day: u32) -> Result<()> {
    let path = format!("data/customers_day{day}.csv");
    let df = session
        .read()
        .format("csv")
        .option("header", "true")
        .schema_ddl(SCHEMA)?
        .load([path]);
    block_on(df.create_or_replace_temp_view("updates"))?;
    Ok(())
}

fn main() -> Result<()> {
    let _ = std::fs::remove_dir_all(TABLE);
    let session = Session::builder().build()?;
    let table = format!("delta.`{}`", std::path::absolute(TABLE)?.display());
    // No guard: every matched row is overwritten, whatever its date.
    let naive = format!(
        "MERGE INTO {table} AS c USING updates AS u ON c.customer_id = u.customer_id
         WHEN MATCHED THEN UPDATE SET *
         WHEN NOT MATCHED THEN INSERT *"
    );

    load(&session, 1)?;
    block_on(
        block_on(session.sql("SELECT * FROM updates"))?
            .write()
            .format("delta")
            .save(TABLE),
    )?;
    for day in [2, 3] {
        load(&session, day)?;
        println!("Day {day}:\n{}", query(&session, &naive)?);
    }
    // The customers both day 2 and day 3 changed.
    let both =
        "SELECT customer_id, city, tier, CAST(updated_at AS STRING) AS updated_at FROM {table}
                WHERE customer_id IN (1178, 1285, 1307, 1680, 1765) ORDER BY customer_id";
    println!(
        "After day 3:\n{}",
        query(&session, &both.replace("{table}", &table))?
    );

    load(&session, 2)?;
    println!("Day 2 again, run late:\n{}", query(&session, &naive)?);
    println!(
        "After the late re-run:\n{}",
        query(&session, &both.replace("{table}", &table))?
    );
    Ok(())
}
