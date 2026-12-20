//! Reads one day's file into a view called `updates`, with a fixed schema.

use futures::executor::block_on;
use krishiv::Session;

use crate::config::Config;
use crate::{Result, scalar};

/// The columns every day's file has, in order.
pub const SCHEMA: &str =
    "customer_id BIGINT, name STRING, email STRING, city STRING, tier STRING, updated_at TIMESTAMP";

/// Loads the day's file as the view `updates` and returns how many rows it has.
/// Refuses a file that lists one customer twice, because MERGE could not tell which row wins.
pub fn load_updates(session: &Session, config: &Config) -> Result<i64> {
    let path = config.input.to_str().ok_or("the input path is not UTF-8")?;
    if !config.input.exists() {
        return Err(format!("no such file: {path}").into());
    }
    let df = session
        .read()
        .format("csv")
        .option("header", "true")
        .schema_ddl(SCHEMA)?
        .load([path]);
    block_on(df.create_or_replace_temp_view("updates"))?;

    let rows = scalar(session, "SELECT COUNT(*) FROM updates")?;
    let ids = scalar(session, "SELECT COUNT(DISTINCT customer_id) FROM updates")?;
    if rows != ids {
        return Err(format!("{path} lists {} customers more than once", rows - ids).into());
    }
    Ok(rows)
}
