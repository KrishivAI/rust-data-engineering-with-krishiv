//! Stage 3, the dashboard numbers, straight from the gold Delta table.
//!
//! Usage: `cargo run -p report`
//! The Node dashboard (dashboard/dashboard.mjs) asks krishiv server the same question; the two
//! answers must match.

use lakehouse::{Lakehouse, Result, session, show};

/// The dashboard query. dashboard/dashboard.mjs sends exactly this text.
pub const DASHBOARD_SQL: &str = "
    SELECT region,
           SUM(orders)  AS orders,
           SUM(revenue) AS revenue
    FROM delta.`{gold}`
    GROUP BY region
    ORDER BY revenue DESC";

fn main() -> Result<()> {
    let gold = Lakehouse::from_env().gold_daily_sales()?;
    let s = session()?;
    show(&s, &DASHBOARD_SQL.replace("{gold}", &gold))?;
    Ok(())
}
