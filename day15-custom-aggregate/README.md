# Day 15: A custom aggregate

Write your own aggregate function in Rust and use it in `GROUP BY` queries.

## The job

Which region gives away the most discount? A plain `AVG(discount)` counts a $50
coupon order the same as a $7,000 laptop deal. What finance wants is the
**revenue-weighted** average: `SUM(discount * revenue) / SUM(revenue)`.
There is no built-in aggregate for that, so we write one: `weighted_avg(x, w)`.

## Rust you will learn

- A struct that holds mutable state in `Vec<f64>`s, one slot per group, changed through `&mut self`.
- Implementing two traits from Krishiv: `AggregateUdf` (the declaration: name, argument
  types, result type, state layout) and `GroupsAccumulator` (`resize`, `update`, `merge`,
  `state`, `evaluate`, `size`).
- Why an aggregate needs a **partial state** (`sum_xw`, `sum_w`) that can be merged:
  the engine folds rows in a `PartialHashAggregate`, moves the partial states through an
  `Exchange`, and merges them in the final `HashAggregate` (see `examples/explain.rs`).

## Files

- `src/lib.rs`: the plain function `weighted_avg`, the `WeightedAvg` UDF and its accumulator.
- `src/main.rs`: registers it with `session.register_udaf(WeightedAvg)`, runs the report in SQL
  and with the DataFrame API, and checks it against `SUM(x * w) / SUM(w)`.
- `tests/merge.rs`: two halves merged give the same answer as one pass.
- `examples/explain.rs`: prints the query plan.
- `data/orders.csv`: 20,000 synthetic orders made by `tools/gen_orders.py` (seed 15).
- `check_with_python.py`: the same numbers with plain Python, no Krishiv.

## Run it

```bash
cd day15-custom-aggregate
cargo run --release
cargo test --release
cargo run --release --example explain
python3 check_with_python.py
```

The output should match `expected_output.txt`.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
