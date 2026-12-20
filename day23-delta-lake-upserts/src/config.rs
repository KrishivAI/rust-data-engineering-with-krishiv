//! Where the job reads from and writes to. Nothing else in the program knows a path.

use std::env;
use std::path::PathBuf;

/// The Delta table's folder when `CUSTOMERS_TABLE` is not set.
pub const DEFAULT_TABLE: &str = "lake/customers";

/// One run of the job: one day's file into one table.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// The day's CSV file of new and changed customers.
    pub input: PathBuf,
    /// The folder of the Delta table (its `_delta_log` lives inside).
    pub table: PathBuf,
}

impl Config {
    /// Reads the config: the input file from the first argument, the table from
    /// `CUSTOMERS_TABLE` or the default.
    pub fn from_args(mut args: impl Iterator<Item = String>) -> Result<Config, String> {
        let input = args
            .next()
            .ok_or("usage: cargo run --release -- <day file.csv>")?;
        let table = env::var("CUSTOMERS_TABLE").unwrap_or_else(|_| DEFAULT_TABLE.to_string());
        Ok(Config {
            input: PathBuf::from(input),
            table: PathBuf::from(table),
        })
    }

    /// The table as Spark SQL names a Delta table by path: delta.`/full/path/lake/customers`.
    /// The path is made absolute, because MERGE INTO in krishiv 0.3.2 finds a Delta table
    /// only by its full path.
    pub fn table_sql(&self) -> String {
        let full = std::path::absolute(&self.table).unwrap_or_else(|_| self.table.clone());
        format!("delta.`{}`", full.display())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_an_input_file() {
        assert!(Config::from_args(std::iter::empty()).is_err());
    }

    #[test]
    fn names_the_table_by_path() {
        let c = Config {
            input: "data/customers_day2.csv".into(),
            table: "/data/lake/customers".into(),
        };
        assert_eq!(c.table_sql(), "delta.`/data/lake/customers`");
    }
}
