//! The code every stage of the mini lakehouse shares.
//!
//! Layers, all under one folder (`LAKEHOUSE_DIR`, default `data`):
//! - `landing/`  raw files as they arrive: `customers.json`, `<day>/orders.csv`
//! - `silver/orders/batch_date=<day>/`  cleaned, typed orders as Parquet, one folder per batch
//! - `gold/daily_sales/`  a Delta table: orders and revenue per day and region

use std::env;
use std::path::{Path, PathBuf};

use arrow_array::RecordBatch;
use arrow_cast::pretty::pretty_format_batches;
pub use futures::executor::block_on;
pub use krishiv::Session;

/// One error type for every stage: the krishiv errors and our own messages.
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Where the lakehouse lives on disk.
pub struct Lakehouse {
    root: PathBuf,
}

impl Lakehouse {
    /// The lakehouse at `LAKEHOUSE_DIR`, or `data` when that is not set.
    pub fn from_env() -> Self {
        let root =
            env::var_os("LAKEHOUSE_DIR").map_or_else(|| PathBuf::from("data"), PathBuf::from);
        Self { root }
    }

    /// The customers file that lands as JSON lines.
    pub fn customers(&self) -> String {
        path(&self.root.join("landing").join("customers.json"))
    }

    /// One day's raw order export.
    pub fn landed_orders(&self, day: &BatchDay) -> String {
        path(&self.root.join("landing").join(&day.0).join("orders.csv"))
    }

    /// All silver orders (every batch folder).
    pub fn silver_orders(&self) -> String {
        path(&self.root.join("silver").join("orders"))
    }

    /// The silver folder of one batch.
    pub fn silver_batch(&self, day: &BatchDay) -> String {
        path(
            &self
                .root
                .join("silver")
                .join("orders")
                .join(format!("batch_date={}", day.0)),
        )
    }

    /// The gold Delta table, as an absolute path so a server can read it too.
    pub fn gold_daily_sales(&self) -> Result<String> {
        let dir = self.root.join("gold").join("daily_sales");
        let abs = if dir.is_absolute() {
            dir
        } else {
            env::current_dir()?.join(dir)
        };
        Ok(path(&abs))
    }

    /// True once the gold table has a Delta log.
    pub fn gold_exists(&self) -> Result<bool> {
        Ok(Path::new(&self.gold_daily_sales()?)
            .join("_delta_log")
            .is_dir())
    }
}

fn path(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// A batch name: the day the export landed, as YYYY-MM-DD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchDay(String);

impl BatchDay {
    /// Accepts only `YYYY-MM-DD`, so a batch name can never point outside the lakehouse.
    pub fn parse(s: &str) -> Result<Self> {
        let b = s.as_bytes();
        let ok = b.len() == 10
            && b[4] == b'-'
            && b[7] == b'-'
            && b.iter()
                .enumerate()
                .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
        if ok {
            Ok(Self(s.to_owned()))
        } else {
            Err(format!("batch day must be YYYY-MM-DD, got {s:?}").into())
        }
    }

    /// The day as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One way to open a session, used by every stage.
pub fn session() -> Result<Session> {
    Ok(Session::builder().build()?)
}

/// Runs a query and returns its batches.
pub fn query(session: &Session, sql: &str) -> Result<Vec<RecordBatch>> {
    Ok(block_on(block_on(session.sql(sql))?.collect())?)
}

/// Runs a query and prints the result as a table.
pub fn show(session: &Session, sql: &str) -> Result<()> {
    println!("{}", pretty_format_batches(&query(session, sql)?)?);
    Ok(())
}

/// Runs a `SELECT COUNT(*) ...` and returns the number.
pub fn count(session: &Session, sql: &str) -> Result<i64> {
    let batches = query(session, sql)?;
    let col = batches
        .first()
        .and_then(|b| {
            b.column(0)
                .as_any()
                .downcast_ref::<arrow_array::Int64Array>()
                .map(|a| a.value(0))
        })
        .ok_or("expected one BIGINT count")?;
    Ok(col)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_day_accepts_a_date() {
        assert_eq!(
            BatchDay::parse("2027-01-19").unwrap().as_str(),
            "2027-01-19"
        );
    }

    #[test]
    fn batch_day_refuses_anything_else() {
        for bad in ["", "2027-1-19", "../../etc", "2027-01-19/..", "2027x01x19"] {
            assert!(BatchDay::parse(bad).is_err(), "{bad}");
        }
    }
}
