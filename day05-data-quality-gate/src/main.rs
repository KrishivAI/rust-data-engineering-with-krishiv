//! Day 5: a data quality gate.
//! Checks a sales CSV against four rules and stops the pipeline (exit code 1)
//! when any rule finds bad rows, before the data reaches a dashboard.

use std::fmt;
use std::process::ExitCode;

use futures::executor::block_on;
use krishiv::functions::{col, count_star, lit};
use krishiv::{DataFrame, Session};

/// One rule the data must pass.
#[derive(Clone, Copy)]
enum Check {
    NotNull(&'static str),
    Unique(&'static str),
    AtLeast(&'static str, f64),
}

const CHECKS: [Check; 4] = [
    Check::NotNull("region"),
    Check::Unique("order_id"),
    Check::AtLeast("quantity", 1.0),
    Check::AtLeast("unit_price", 0.0),
];

impl fmt::Display for Check {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Check::NotNull(c) => write!(f, "{c} is never null"),
            Check::Unique(c) => write!(f, "{c} is unique"),
            Check::AtLeast(c, min) => write!(f, "{c} >= {min}"),
        }
    }
}

/// A check that found bad rows.
struct Failure {
    check: Check,
    found: u64,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self.check {
            Check::Unique(_) => "duplicated value(s)",
            _ => "bad row(s)",
        };
        write!(f, "{}: {} {what}", self.check, self.found)
    }
}

/// Why the gate stopped the pipeline.
enum GateError {
    /// The data broke one or more rules.
    Failed(Vec<Failure>),
    /// A query could not run at all (missing file, bad column, ...).
    Engine(krishiv::Error),
}

impl From<krishiv::Error> for GateError {
    fn from(e: krishiv::Error) -> Self {
        GateError::Engine(e)
    }
}

impl fmt::Display for GateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GateError::Failed(failures) => {
                write!(f, "{} checks failed: pipeline stopped", failures.len())
            }
            GateError::Engine(e) => {
                let class = e.error_class().name();
                write!(f, "query failed [{class}]: {}", e.message())
            }
        }
    }
}

/// Counts the rows (or values) that break `check`.
fn count_bad(check: Check, sales: &DataFrame) -> Result<u64, krishiv::Error> {
    let bad = match check {
        Check::NotNull(c) => sales.filter(col(c).is_null()),
        Check::Unique(c) => sales
            .group_by([col(c)])
            .agg([count_star().alias("n")])
            .filter(col("n").gt(lit(1))),
        Check::AtLeast(c, min) => sales.filter(col(c).is_null().or(col(c).lt(lit(min)))),
    };
    block_on(bad.count())
}

/// Runs every check; Ok(row count) when all pass.
fn gate(path: &str) -> Result<u64, GateError> {
    let session = Session::new()?;
    let sales = session
        .read()
        .format("csv")
        .option("header", "true")
        .option("inferSchema", "true")
        .load([path]);

    let rows = block_on(sales.count())?;
    println!("Checking {rows} rows in {path}");

    let mut failures = Vec::new();
    for check in CHECKS {
        let found = count_bad(check, &sales)?;
        if found == 0 {
            println!("  PASS  {check}");
        } else {
            let failure = Failure { check, found };
            println!("  FAIL  {failure}");
            failures.push(failure);
        }
    }

    if failures.is_empty() {
        Ok(rows)
    } else {
        Err(GateError::Failed(failures))
    }
}

fn main() -> ExitCode {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "data/sales.csv".to_string());
    match gate(&path) {
        Ok(rows) => {
            println!(
                "All {} checks passed on {rows} rows: safe to load",
                CHECKS.len()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            match e {
                GateError::Failed(_) => ExitCode::from(1),
                GateError::Engine(_) => ExitCode::from(2),
            }
        }
    }
}
