//! Day 25: test your pipeline.
//! The weekly report from Day 7 and the sessions transform from Day 9, kept in a
//! library so that tests can feed them small tables built in code.

use krishiv::functions::{call_function, col, lit, lit_null, sum};
use krishiv::{Column, DataFrame, Session};
use krishiv_session::WindowSpec;

/// A gap longer than this ends a session.
pub const TIMEOUT_SECS: i64 = 30 * 60;

/// The weekly report from Day 7, over the tables `orders` and `customers`.
pub fn report_sql(week_start: &str, week_end: &str) -> String {
    format!(
        "SELECT c.segment,
                COUNT(o.order_id)       AS orders,
                ROUND(SUM(o.amount), 2) AS revenue
         FROM orders o
         JOIN customers c ON o.customer_id = c.customer_id
         WHERE o.status = 'completed'
           AND o.order_date BETWEEN '{week_start}' AND '{week_end}'
         GROUP BY c.segment
         ORDER BY revenue DESC"
    )
}

/// Runs the weekly report for one week.
pub async fn weekly_report(
    session: &Session,
    week_start: &str,
    week_end: &str,
) -> krishiv::Result<DataFrame> {
    session.sql(&report_sql(week_start, week_end)).await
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
        .rows_between(i64::MIN, 0);
    df.with_column(name, sum(value).over(so_far))
}

/// Raw clicks in, clicks with a `session_no` and a `page_no` out (Day 9).
pub fn sessionize(clicks: &DataFrame) -> DataFrame {
    let secs = call_function("unix_timestamp", [col("event_time")]);
    let by_user = WindowSpec::new()
        .partition_by(["user_id"])
        .order_by([col("event_time"), col("event_id")]);
    let previous = call_function("lag", [secs.clone(), lit(1), lit_null()]).over(by_user);
    let df = clicks.with_column("gap_secs", secs - previous);

    let starts = col("gap_secs")
        .is_null()
        .or(col("gap_secs").gt(TIMEOUT_SECS));
    let df = df.with_column("new_session", call_function("if", [starts, lit(1), lit(0)]));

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

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;
    use krishiv::arrow::array::{
        Array, Float64Array, Int64Array, RecordBatch, StringArray, StringViewArray,
    };
    use krishiv::arrow::datatypes::{DataType, Field, Schema};
    use std::sync::Arc;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// One order: id, customer, date, status, amount.
    type Order = (i64, i64, &'static str, &'static str, f64);

    /// Registers `orders` and two Retail customers as in-memory tables.
    /// `amount_name` lets a test rename the money column, as an upstream change might.
    fn fixture(session: &Session, orders: &[Order], amount_name: &str) -> TestResult {
        let schema = Arc::new(Schema::new(vec![
            Field::new("order_id", DataType::Int64, false),
            Field::new("customer_id", DataType::Int64, false),
            Field::new("order_date", DataType::Utf8, false),
            Field::new("status", DataType::Utf8, false),
            Field::new(amount_name, DataType::Float64, false),
        ]));
        let batch = RecordBatch::try_new(
            schema.clone(),
            vec![
                Arc::new(Int64Array::from_iter_values(orders.iter().map(|o| o.0))),
                Arc::new(Int64Array::from_iter_values(orders.iter().map(|o| o.1))),
                Arc::new(StringArray::from_iter_values(orders.iter().map(|o| o.2))),
                Arc::new(StringArray::from_iter_values(orders.iter().map(|o| o.3))),
                Arc::new(Float64Array::from_iter_values(orders.iter().map(|o| o.4))),
            ],
        )?;
        session.register_batches("orders", schema, vec![batch])?;

        let schema = Arc::new(Schema::new(vec![
            Field::new("customer_id", DataType::Int64, false),
            Field::new("segment", DataType::Utf8, false),
        ]));
        let batch = RecordBatch::try_new(
            schema.clone(),
            vec![
                Arc::new(Int64Array::from(vec![1, 2])),
                Arc::new(StringArray::from(vec!["Retail", "Retail"])),
            ],
        )?;
        session.register_batches("customers", schema, vec![batch])?;
        Ok(())
    }

    /// The report as plain Rust values: (segment, orders, revenue) per row.
    fn rows(batches: &[RecordBatch]) -> Vec<(String, i64, f64)> {
        let mut out = Vec::new();
        for b in batches {
            let segment = b.column(0).as_any().downcast_ref::<StringViewArray>();
            let orders = b.column(1).as_any().downcast_ref::<Int64Array>();
            let revenue = b.column(2).as_any().downcast_ref::<Float64Array>();
            let (Some(s), Some(o), Some(r)) = (segment, orders, revenue) else {
                panic!("unexpected column types: {:?}", b.schema());
            };
            for i in 0..b.num_rows() {
                out.push((s.value(i).to_string(), o.value(i), r.value(i)));
            }
        }
        out
    }

    const WEEK: (&str, &str) = ("2026-12-14", "2026-12-20");

    #[test]
    fn three_orders_give_a_known_total() -> TestResult {
        let session = Session::new()?;
        fixture(
            &session,
            &[
                (1, 1, "2026-12-14", "completed", 100.0), // Monday: counts
                (2, 2, "2026-12-20", "completed", 70.0),  // Sunday: counts
                (3, 1, "2026-12-16", "cancelled", 50.0),  // cancelled: never counts
            ],
            "amount",
        )?;
        let report = block_on(weekly_report(&session, WEEK.0, WEEK.1))?;
        let batches = block_on(report.collect())?;
        assert_eq!(rows(&batches), vec![("Retail".to_string(), 2, 170.0)]);
        Ok(())
    }

    #[test]
    fn a_renamed_column_is_a_clear_error() -> TestResult {
        let session = Session::new()?;
        let order = (1, 1, "2026-12-14", "completed", 100.0);
        fixture(&session, &[order], "order_amount")?;
        let err = block_on(weekly_report(&session, WEEK.0, WEEK.1))
            .expect_err("the report must not run without an amount column");
        assert_eq!(
            err.error_class().name(),
            "UNRESOLVED_COLUMN.WITH_SUGGESTION"
        );
        Ok(())
    }
}
