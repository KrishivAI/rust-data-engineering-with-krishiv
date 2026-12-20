//! The masking functions, called through the engine from SQL.

use day13_mask_pii_udf::register_masks;
use futures::executor::block_on;
use krishiv::Session;
use krishiv::arrow::array::cast::AsArray;
use krishiv::arrow::array::{Array, RecordBatch};

/// Runs `query` and returns its first column as text, with `None` for nulls.
fn first_column(session: &Session, query: &str) -> Vec<Option<String>> {
    let batches: Vec<RecordBatch> =
        block_on(block_on(session.sql(query)).unwrap().collect()).unwrap();
    let mut out = Vec::new();
    for batch in &batches {
        let column =
            arrow_cast::cast(batch.column(0), &krishiv::arrow::datatypes::DataType::Utf8).unwrap();
        let column = column.as_string::<i32>();
        out.extend(
            (0..column.len()).map(|i| column.is_valid(i).then(|| column.value(i).to_owned())),
        );
    }
    out
}

#[test]
fn sql_masks_tricky_values_and_keeps_nulls() {
    let session = Session::new().unwrap();
    register_masks(&session).unwrap();
    let got = first_column(
        &session,
        "SELECT mask_email(e) FROM VALUES ('Priya.Sharma@example.com'), (NULL), ('not-an-email'), \
         ('a@example.net') AS t(e)",
    );
    let want = [
        Some("p***@example.com"),
        None,
        Some("***"),
        Some("*@example.net"),
    ];
    assert_eq!(got, want.map(|w| w.map(str::to_owned)));
}

#[test]
fn sql_masks_a_literal() {
    let session = Session::new().unwrap();
    register_masks(&session).unwrap();
    let got = first_column(&session, "SELECT mask_phone('(212) 555-0123')");
    assert_eq!(got, [Some("(***) ***-0123".to_owned())]);
}
