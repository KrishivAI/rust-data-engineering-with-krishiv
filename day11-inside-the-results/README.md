# Day 11: Inside the results

## Goal

A small service behind a sales dashboard needs units and revenue for each product, best seller first, as JSON. We run
the query with Krishiv, then open up the result it returns: Arrow record batches. We read their columns as typed Rust
arrays, borrow the rows out of them without copying, and print the JSON.

## Rust you will learn

- **Borrowing and lifetimes:** `ProductRow<'a>` holds a `&'a str` that points into the record batch instead of a copy.
- **Slices:** `Int64Array::values()` gives a whole column as a plain `&[i64]`, summed with `iter().sum()`.
- **Downcasting:** every column comes back as a general `dyn Array`; `as_any().downcast_ref::<T>()` turns it into the
  concrete type (`StringViewArray`, `Int64Array`, `Float64Array`) or returns `None`.

## Run it

```sh
cd day11-inside-the-results
cargo run --release
```

This folder is its own Cargo project (note the empty `[workspace]` in `Cargo.toml`), so run it from inside the folder.
The first build compiles the engine and takes several minutes.

You should see the schema, the table and then the JSON (shortened here; the full output is in
[`expected_output.txt`](expected_output.txt)):

```text
product: Utf8View
units: Int64
revenue: Float64
1 batch(es), 5 rows
+------------+-------+-----------+
| product    | units | revenue   |
+------------+-------+-----------+
| Laptop     | 6172  | 5548628.0 |
| Phone      | 5957  | 2972543.0 |
| Monitor    | 5921  | 1355909.0 |
| Headphones | 5912  | 467048.0  |
| Keyboard   | 6171  | 302379.0  |
+------------+-------+-----------+
{
  "products": [
    {
      "product": "Laptop",
      "revenue": 5548628.0,
      "units": 6172
    },
    ...
  ],
  "total_units": 30133
}
```

`serde_json` prints object keys in alphabetical order by default, which is why `revenue` comes before `units`.

## What the code does

- [`src/lib.rs`](src/lib.rs): the query (`TOP_PRODUCTS`), the `column` helper that finds a column by name and
  downcasts it, `rows` (borrowed `ProductRow`s), `total_units` (a slice per batch) and `to_json`.
- [`src/main.rs`](src/main.rs): reads `data/sales.csv`, prints the schema and the table, then the JSON.

## The type that tripped us up

Text columns come back as `Utf8View` (`StringViewArray`), not the classic `Utf8` (`StringArray`). Ask for the wrong
type and the downcast returns `None`, which our helper turns into an error instead of a crash. See it yourself:

```sh
cargo run --release --example wrong_type
```

```text
Error: "column product holds Utf8View, not the type asked for"
```

## Check the answer

```sh
cargo test --release           # tests/first_row.rs: Laptop, 6172 units, 5548628.0 revenue; 30133 units in total
python3 check_with_python.py   # the same totals in plain Python, without Krishiv
```

## The data

`data/sales.csv` is the same synthetic file as Day 1 (10,000 made-up orders), made with
[`tools/gen_sales.py`](../tools/gen_sales.py):

```sh
python3 ../tools/gen_sales.py data/sales.csv 10000
```

## Try this next

- Add an average price per unit to each product in the JSON, once in SQL and once in Rust from the slices.
- Add `drop(batches);` just before `to_json` in `main.rs` and read the borrow checker's error (E0505).
- Turn on `serde_json`'s `preserve_order` feature and see the key order change.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
