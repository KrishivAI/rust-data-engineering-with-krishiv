//! Day 9: clickstream sessions.
//! Turns raw page views into user sessions (30 minutes without a click ends a session)
//! with small, reusable DataFrame transforms built on window functions.

use arrow_cast::pretty::pretty_format_batches;
use futures::executor::block_on;
use krishiv::functions::{call_function, col, lit, lit_null, sum};
use krishiv::{Column, DataFrame, Session};
use krishiv_session::WindowSpec;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// A gap longer than this ends a session.
const TIMEOUT_SECS: i64 = 30 * 60;

/// Reads a clicks CSV with fixed column types.
fn read_clicks(session: &Session, path: &str) -> Result<DataFrame> {
    let reader = session
        .read()
        .format("csv")
        .option("header", "true")
        .schema_ddl("event_id BIGINT, user_id STRING, event_time TIMESTAMP, page STRING")?;
    Ok(reader.load([path]))
}

/// Adds `name`: the running total of `value`, per `partition`, in `order`.
fn running_sum<P, O>(df: &DataFrame, name: &str, value: Column, partition: P, order: O) -> DataFrame
where
    P: IntoIterator<Item: Into<Column>>,
    O: IntoIterator<Item: Into<Column>>,
{
    let so_far = WindowSpec::new()
        .partition_by(partition)
        .order_by(order)
        .rows_between(i64::MIN, 0); // from the first row up to this one
    df.with_column(name, sum(value).over(so_far))
}

/// Adds `gap_secs`: seconds since the same user's previous click (null on their first).
fn gap_since_previous(df: &DataFrame) -> DataFrame {
    let secs = call_function("unix_timestamp", [col("event_time")]);
    let by_user = WindowSpec::new()
        .partition_by(["user_id"])
        .order_by([col("event_time"), col("event_id")]);
    let previous = call_function("lag", [secs.clone(), lit(1), lit_null()]).over(by_user);
    df.with_column("gap_secs", secs - previous)
}

/// Adds `new_session`: 1 when a click starts a session, 0 when it continues one.
fn flag_new_sessions(df: &DataFrame, timeout_secs: i64) -> DataFrame {
    let starts = col("gap_secs")
        .is_null()
        .or(col("gap_secs").gt(timeout_secs));
    df.with_column("new_session", call_function("if", [starts, lit(1), lit(0)]))
}

/// Raw clicks in, clicks with a session number and a page count out.
fn sessionize(clicks: &DataFrame) -> DataFrame {
    let df = gap_since_previous(clicks);
    let df = flag_new_sessions(&df, TIMEOUT_SECS);
    let order = [col("event_time"), col("event_id")];
    let df = running_sum(
        &df,
        "session_no",
        col("new_session"),
        ["user_id"],
        order.clone(),
    );
    running_sum(&df, "page_no", lit(1), ["user_id", "session_no"], order)
}

/// Runs `query` and prints the result as a table.
fn show(session: &Session, query: &str) -> Result<()> {
    let batches = block_on(block_on(session.sql(query))?.collect())?;
    println!("{}", pretty_format_batches(&batches)?);
    Ok(())
}

fn main() -> Result<()> {
    let session = Session::new()?;

    // 1. The tiny hand-made file: two users, a known answer of five sessions.
    let tiny = sessionize(&read_clicks(&session, "data/tiny_clicks.csv")?);
    block_on(tiny.create_or_replace_temp_view("tiny"))?;
    println!("Tiny file, every click:");
    show(
        &session,
        "SELECT user_id, date_format(event_time, 'HH:mm') AS time, page,
                gap_secs DIV 60 AS gap_min, new_session, session_no, page_no
         FROM tiny ORDER BY user_id, event_time",
    )?;

    // 2. The full synthetic file: the same transforms, reused as they are.
    let clicks = sessionize(&read_clicks(&session, "data/clicks.csv")?);
    block_on(clicks.create_or_replace_temp_view("clicks"))?;
    println!("Full file, one row per session, summed up:");
    show(
        &session,
        "WITH s AS (
           SELECT user_id, session_no, MAX(page_no) AS pages,
                  (unix_timestamp(MAX(event_time)) - unix_timestamp(MIN(event_time))) / 60 AS minutes
           FROM clicks GROUP BY user_id, session_no)
         SELECT COUNT(DISTINCT user_id) AS users, SUM(pages) AS clicks, COUNT(*) AS sessions,
                ROUND(AVG(pages), 2) AS avg_pages, ROUND(AVG(minutes), 1) AS avg_minutes
         FROM s",
    )?;

    // 3. Cross-check: count the session starts again in plain Spark SQL.
    block_on(read_clicks(&session, "data/clicks.csv")?.create_or_replace_temp_view("raw_clicks"))?;
    println!("Cross-check, session starts counted both ways:");
    show(
        &session,
        "WITH g AS (
           SELECT unix_timestamp(event_time)
                  - unix_timestamp(LAG(event_time) OVER (PARTITION BY user_id ORDER BY event_time, event_id))
                  AS gap_secs
           FROM raw_clicks)
         SELECT (SELECT SUM(new_session) FROM clicks) AS dataframe_api,
                COUNT(*) AS plain_sql
         FROM g WHERE gap_secs IS NULL OR gap_secs > 1800",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use krishiv::arrow::array::{Array, Int64Array};

    /// The tiny file has a known answer: alice has 3 sessions, bob has 2.
    #[test]
    fn tiny_file_has_five_sessions() -> Result<()> {
        let session = Session::new()?;
        let tiny = sessionize(&read_clicks(&session, "data/tiny_clicks.csv")?);
        block_on(tiny.create_or_replace_temp_view("tiny"))?;
        let query = "SELECT CAST(COUNT(DISTINCT user_id, session_no) AS BIGINT) FROM tiny";
        let batches = block_on(block_on(session.sql(query))?.collect())?;
        let column = batches[0].column(0);
        let sessions = column
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("not a BIGINT")?;
        assert_eq!(sessions.value(0), 5);
        Ok(())
    }
}
