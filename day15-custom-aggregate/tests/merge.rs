//! The accumulator on its own: folding all rows at once must equal
//! folding two halves separately and merging their partial states.

use std::sync::Arc;

use day15_custom_aggregate::{WeightedAvgAcc, weighted_avg};
use krishiv::arrow::array::cast::AsArray;
use krishiv::arrow::array::types::Float64Type;
use krishiv::arrow::array::{ArrayRef, Float64Array};
use krishiv::{GroupsAccumulator, UdfArg};

const ROWS: [(f64, f64); 4] = [(0.30, 100.0), (0.02, 4000.0), (0.25, 50.0), (0.05, 2000.0)];

fn fold(acc: &mut WeightedAvgAcc, rows: &[(f64, f64)]) {
    let x: ArrayRef = Arc::new(Float64Array::from_iter_values(rows.iter().map(|r| r.0)));
    let w: ArrayRef = Arc::new(Float64Array::from_iter_values(rows.iter().map(|r| r.1)));
    acc.resize(1);
    acc.update(
        &[UdfArg::Column(&x), UdfArg::Column(&w)],
        &vec![0; rows.len()],
    )
    .unwrap();
}

fn result(acc: &WeightedAvgAcc) -> f64 {
    acc.evaluate(&[0])
        .unwrap()
        .as_primitive::<Float64Type>()
        .value(0)
}

#[test]
fn plain_function_matches_the_paper_maths() {
    // (0.30*100 + 0.02*4000 + 0.25*50 + 0.05*2000) / 6150
    let expected = (30.0 + 80.0 + 12.5 + 100.0) / 6150.0;
    assert!((weighted_avg(&ROWS).unwrap() - expected).abs() < 1e-12);
    assert_eq!(weighted_avg(&[]), None);
}

#[test]
fn two_halves_merged_equal_one_pass() {
    let mut whole = WeightedAvgAcc::default();
    fold(&mut whole, &ROWS);

    let (mut left, mut right) = (WeightedAvgAcc::default(), WeightedAvgAcc::default());
    fold(&mut left, &ROWS[..2]);
    fold(&mut right, &ROWS[2..]);
    let partial = right.state(&[0]).unwrap();
    left.merge(&partial, &[0]).unwrap();

    assert!((result(&left) - result(&whole)).abs() < 1e-12);
    assert!((result(&whole) - weighted_avg(&ROWS).unwrap()).abs() < 1e-12);
}

#[test]
fn an_empty_group_is_null() {
    let mut acc = WeightedAvgAcc::default();
    acc.resize(1);
    assert!(acc.evaluate(&[0]).unwrap().is_null(0));
}
