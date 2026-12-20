//! The Delta table: create it from the first file, then MERGE each later file into it.
//! Running the same file twice changes nothing: the second run finds no new or newer rows.

use std::fs;

use futures::executor::block_on;
use krishiv::Session;

use crate::config::Config;
use crate::{Result, scalar};

/// Upsert: update a customer only when the file's row is newer, insert customers we have not seen.
const MERGE_SQL: &str = "
    MERGE INTO {table} AS c
    USING updates AS u
    ON c.customer_id = u.customer_id
    WHEN MATCHED AND u.updated_at > c.updated_at THEN UPDATE SET *
    WHEN NOT MATCHED THEN INSERT *";

/// What one run did to the table.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// The table did not exist; the file became version 0.
    Created { rows: i64 },
    /// The file had new or newer rows; MERGE wrote them.
    Merged { updated: i64, inserted: i64 },
    /// Every row in the file is already in the table; no MERGE, no new version.
    NothingToDo,
}

/// The table as it is now.
#[derive(Debug, PartialEq)]
pub struct TableState {
    pub version: i64,
    pub rows: i64,
    pub checksum: i64,
}

/// True when the folder holds a Delta table (it has a `_delta_log`).
pub fn table_exists(config: &Config) -> bool {
    config.table.join("_delta_log").is_dir()
}

/// The table's newest version: the number of the last commit file in `_delta_log`.
pub fn latest_version(config: &Config) -> Result<i64> {
    let mut latest = -1;
    for entry in fs::read_dir(config.table.join("_delta_log"))? {
        let name = entry?.file_name();
        let name = name.to_string_lossy();
        if let Some(number) = name.strip_suffix(".json") {
            latest = latest.max(number.parse::<i64>()?);
        }
    }
    Ok(latest)
}

/// Row count, plus a checksum over every column, so two runs can be compared exactly.
pub fn table_state(session: &Session, config: &Config) -> Result<TableState> {
    let t = config.table_sql();
    Ok(TableState {
        version: latest_version(config)?,
        rows: scalar(session, &format!("SELECT COUNT(*) FROM {t}"))?,
        checksum: scalar(
            session,
            &format!(
                "SELECT SUM(CAST(hash(customer_id, name, email, city, tier, updated_at) AS BIGINT)) FROM {t}"
            ),
        )?,
    })
}

/// How many rows of `updates` are new customers, and how many are newer than the table's.
pub fn pending_changes(session: &Session, config: &Config) -> Result<(i64, i64)> {
    let t = config.table_sql();
    let new = scalar(
        session,
        &format!(
            "SELECT COUNT(*) FROM updates u LEFT ANTI JOIN {t} c ON c.customer_id = u.customer_id"
        ),
    )?;
    let newer = scalar(
        session,
        &format!(
            "SELECT COUNT(*) FROM updates u JOIN {t} c
             ON c.customer_id = u.customer_id WHERE u.updated_at > c.updated_at"
        ),
    )?;
    Ok((new, newer))
}

/// Brings the table up to date with `updates`, safely re-runnable.
pub fn upsert(session: &Session, config: &Config) -> Result<Outcome> {
    if !table_exists(config) {
        let path = config.table.to_str().ok_or("the table path is not UTF-8")?;
        let first = block_on(session.sql("SELECT * FROM updates"))?;
        block_on(first.write().format("delta").save(path))?;
        let rows = scalar(
            session,
            &format!("SELECT COUNT(*) FROM {}", config.table_sql()),
        )?;
        return Ok(Outcome::Created { rows });
    }
    let (new, newer) = pending_changes(session, config)?;
    println!("Waiting in the file: {new} new, {newer} newer");
    if new == 0 && newer == 0 {
        return Ok(Outcome::NothingToDo);
    }
    let sql = MERGE_SQL.replace("{table}", &config.table_sql());
    let counts = block_on(async { session.sql(&sql).await?.collect().await })?;
    let batch = counts.first().ok_or("MERGE returned no counts")?;
    let column = |name: &str| -> Result<i64> {
        let col = batch.column_by_name(name).ok_or("missing MERGE count")?;
        Ok(arrow_cast::display::array_value_to_string(col, 0)?.parse()?)
    };
    Ok(Outcome::Merged {
        updated: column("num_updated_rows")?,
        inserted: column("num_inserted_rows")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::load::load_updates;

    fn config(input: &str, table: &std::path::Path) -> Config {
        Config {
            input: input.into(),
            table: table.to_path_buf(),
        }
    }

    #[test]
    fn running_a_day_twice_changes_nothing() -> Result<()> {
        let table = std::env::temp_dir().join(format!("day23-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&table);
        let session = Session::builder().build()?;

        let day1 = config("data/customers_day1.csv", &table);
        load_updates(&session, &day1)?;
        assert_eq!(upsert(&session, &day1)?, Outcome::Created { rows: 1000 });

        let day2 = config("data/customers_day2.csv", &table);
        load_updates(&session, &day2)?;
        assert_eq!(
            upsert(&session, &day2)?,
            Outcome::Merged {
                updated: 80,
                inserted: 40
            }
        );
        let first = table_state(&session, &day2)?;

        assert_eq!(upsert(&session, &day2)?, Outcome::NothingToDo);
        assert_eq!(table_state(&session, &day2)?, first);
        assert_eq!(first.rows, 1040);
        fs::remove_dir_all(&table)?;
        Ok(())
    }
}
