//! Day 7: orders and customers report.
//! Joins orders to customers and builds one weekly report twice, with the
//! DataFrame API and with Spark SQL, then checks that both agree row for row.

use arrow_cast::pretty::pretty_format_batches;
use futures::executor::block_on;
use krishiv::arrow::array::RecordBatch;
use krishiv::functions::{avg, call_function, col, count, count_distinct, lit, sum};
use krishiv::{Column, DataFrame, JoinType, Session};

const WEEK_START: &str = "2026-12-14";
const WEEK_END: &str = "2026-12-20";

/// Reads a CSV with a header row and lets the engine infer the column types.
fn read_csv(session: &Session, path: &str) -> DataFrame {
    session
        .read()
        .format("csv")
        .option("header", "true")
        .option("inferSchema", "true")
        .load([path])
}

/// The weekly report, built with the DataFrame API.
fn report_dataframe(orders: &DataFrame, customers: &DataFrame) -> DataFrame {
    // A closure: rounds any money column to cents.
    let cents = |c: Column| call_function("round", [c, lit(2)]);

    let on_id = orders.col("customer_id").eq(customers.col("customer_id"));
    let completed = col("status").eq(lit("completed"));
    let this_week = col("order_date").between(lit(WEEK_START), lit(WEEK_END));

    orders
        .join(customers, on_id, JoinType::Inner)
        .filter(completed.and(this_week))
        .group_by([col("segment")])
        .agg([
            count(col("order_id")).alias("orders"),
            count_distinct([orders.col("customer_id")]).alias("customers"),
            cents(sum(col("amount"))).alias("revenue"),
            cents(avg(col("amount"))).alias("avg_order"),
        ])
        .order_by([col("revenue").desc()])
}

/// The same report in Spark SQL.
async fn report_sql(session: &Session) -> Result<DataFrame, krishiv::Error> {
    let query = format!(
        "SELECT c.segment,
                COUNT(o.order_id)              AS orders,
                COUNT(DISTINCT o.customer_id)  AS customers,
                ROUND(SUM(o.amount), 2)        AS revenue,
                ROUND(AVG(o.amount), 2)        AS avg_order
         FROM orders o
         JOIN customers c ON o.customer_id = c.customer_id
         WHERE o.status = 'completed'
           AND o.order_date BETWEEN '{WEEK_START}' AND '{WEEK_END}'
         GROUP BY c.segment
         ORDER BY revenue DESC"
    );
    session.sql(&query).await
}

/// Counts the rows across Arrow batches.
fn rows(batches: &[RecordBatch]) -> usize {
    // Another closure: the row count of each batch, added up.
    batches.iter().map(|b| b.num_rows()).sum()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let session = Session::new()?;
    let orders = read_csv(&session, "data/orders.csv");
    let customers = read_csv(&session, "data/customers.csv");

    // Orders whose customer is not in the customer file: an inner join drops them.
    let orphans = orders.join(
        &customers,
        orders.col("customer_id").eq(customers.col("customer_id")),
        JoinType::LeftAnti,
    );
    println!(
        "Orders with no matching customer: {}",
        block_on(orphans.count())?
    );

    // 1. The report with the DataFrame API.
    let by_api = block_on(report_dataframe(&orders, &customers).collect())?;

    // 2. The same report in Spark SQL, over the same two tables.
    block_on(orders.create_or_replace_temp_view("orders"))?;
    block_on(customers.create_or_replace_temp_view("customers"))?;
    let sql_report = block_on(report_sql(&session))?;
    let by_sql = block_on(sql_report.collect())?;

    let api_table = pretty_format_batches(&by_api)?.to_string();
    let sql_table = pretty_format_batches(&by_sql)?.to_string();
    println!("Week {WEEK_START} to {WEEK_END}, DataFrame API:\n{api_table}");
    println!("Same week, Spark SQL:\n{sql_table}");

    // 3. The check: both reports must agree row for row.
    if api_table != sql_table {
        return Err("the DataFrame and SQL reports differ".into());
    }
    println!("Both reports match: {} rows each.", rows(&by_api));
    Ok(())
}
