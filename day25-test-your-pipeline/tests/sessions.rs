//! Integration tests: they use the library the way any other crate would.

use std::sync::Arc;

use day25_test_your_pipeline::sessionize;
use futures::executor::block_on;
use krishiv::arrow::array::{Int64Array, RecordBatch, StringArray};
use krishiv::arrow::datatypes::{DataType, Field, Schema};
use krishiv::{DataFrame, Session};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Builds a clicks table in code: (event_id, user_id, "HH:MM" on one day).
fn clicks(
    session: &Session,
    rows: &[(i64, &str, &str)],
) -> Result<DataFrame, Box<dyn std::error::Error>> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("event_id", DataType::Int64, false),
        Field::new("user_id", DataType::Utf8, false),
        Field::new("clock", DataType::Utf8, false),
    ]));
    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            Arc::new(Int64Array::from_iter_values(rows.iter().map(|r| r.0))),
            Arc::new(StringArray::from_iter_values(rows.iter().map(|r| r.1))),
            Arc::new(StringArray::from_iter_values(rows.iter().map(|r| r.2))),
        ],
    )?;
    session.register_batches("raw_clicks", schema, vec![batch])?;
    let typed = block_on(session.sql(
        "SELECT event_id, user_id,
                CAST(concat('2026-12-20 ', clock, ':00') AS TIMESTAMP) AS event_time
         FROM raw_clicks",
    ))?;
    Ok(typed)
}

/// Runs `query` and returns its single BIGINT value.
fn one_number(session: &Session, query: &str) -> Result<i64, Box<dyn std::error::Error>> {
    let batches = block_on(block_on(session.sql(query))?.collect())?;
    let value = batches[0]
        .column(0)
        .as_any()
        .downcast_ref::<Int64Array>()
        .ok_or("not a BIGINT")?
        .value(0);
    Ok(value)
}

#[test]
fn a_gap_of_exactly_30_minutes_keeps_the_session() -> TestResult {
    let session = Session::new()?;
    let raw = clicks(&session, &[(1, "ana", "09:00"), (2, "ana", "09:30")])?;
    block_on(sessionize(&raw).create_or_replace_temp_view("s"))?;
    assert_eq!(
        one_number(&session, "SELECT CAST(MAX(session_no) AS BIGINT) FROM s")?,
        1
    );
    Ok(())
}

#[test]
fn two_users_have_three_sessions() -> TestResult {
    let session = Session::new()?;
    let raw = clicks(
        &session,
        &[
            (1, "ana", "09:00"),
            (2, "ana", "09:10"),
            (3, "ana", "09:41"), // 31 minutes later: a new session
            (4, "ben", "09:05"),
        ],
    )?;
    block_on(sessionize(&raw).create_or_replace_temp_view("s"))?;
    let sessions = "SELECT CAST(COUNT(DISTINCT user_id, session_no) AS BIGINT) FROM s";
    assert_eq!(one_number(&session, sessions)?, 3);
    Ok(())
}
