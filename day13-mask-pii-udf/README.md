# Day 13: Mask PII with a Rust SQL function

## Goal

Analysts may look at customer data, but only with emails and phone numbers masked. We write the masking as two plain
Rust functions, wrap them in Krishiv's `ScalarUdf` trait, register them on the session, and then call `mask_email` and
`mask_phone` from SQL and from the DataFrame API.

## Rust you will learn

- **Traits:** `impl ScalarUdf for StringMask` gives the engine the five methods it calls: `name`, `version`,
  `signature`, `return_field` and `invoke`.
- **Function pointers:** `StringMask` holds a plain `fn(&str) -> String`, so one struct serves both masks.
- **`Arc` and trait objects:** `invoke` returns an `ArrayRef`, which is `Arc<dyn Array>`; `register_udf` keeps your
  function as an `Arc<dyn ScalarUdf>`.
- **Strings are UTF-8:** `name.chars().next()` takes the first letter; `&name[..1]` takes the first byte, and panics
  on a name like `élodie`.

## Run it

```sh
cd day13-mask-pii-udf
cargo run --release
```

This folder is its own Cargo project (note the empty `[workspace]` in `Cargo.toml`), so run it from inside the folder.
The first build compiles the engine and takes several minutes.

You should see (the full output is in [`expected_output.txt`](expected_output.txt)):

```text
What analysts see (first 8 customers):
+-------------+------------------+-----------------+-----------+----------------+
| customer_id | email            | phone           | city      | lifetime_value |
+-------------+------------------+-----------------+-----------+----------------+
| 1           | i***@example.net | (***) ***-0129  | Bengaluru | 4348.77        |
| 2           | r***@example.org | (***) ***-0137  | Pune      | 2169.27        |
| 3           | ***              | +* ***-***-0157 | London    | 4747.63        |
| 4           | ***              | +* *** *** 0146 | London    | 3200.45        |
| 5           |                  | ***.***.0157    | Singapore | 3063.72        |
| 6           | *@example.net    | +* *** *** 0122 | Hyderabad | 1029.08        |
| 7           | é***@example.org | +* *** *** 0177 | Hyderabad | 1990.87        |
| 8           | r***@example.com | ***             | Chennai   | 672.88         |
+-------------+------------------+-----------------+-----------+----------------+
SQL and DataFrame API agree on every row.
```

Rows 2 to 8 are messy on purpose: spaces and capitals, no `@`, nothing before the `@`, a missing email (it stays
null), a one-letter name, an accented first letter and a phone number that is too short.

## What the code does

- [`src/lib.rs`](src/lib.rs): `mask_email` and `mask_phone` (plain functions with unit tests), `StringMask` (the
  `ScalarUdf` implementation) and `register_masks`.
- [`src/main.rs`](src/main.rs): reads `data/customers.csv`, creates the view `customers_for_analysts` with
  `mask_email(email)` and `mask_phone(phone)`, does the same with `call_udf` in the DataFrame API and checks both agree,
  checks that no raw email or phone number is left, and sums lifetime value per email domain.

## The bug we left in on purpose

[`examples/first_letter_bug.rs`](examples/first_letter_bug.rs) takes the first letter with `&name[..1]`. That is the
first byte, and `é` takes two bytes. The engine catches the panic and fails the query with Spark's error class:

```sh
cargo run --release --example first_letter_bug
```

```text
query failed: [FAILED_EXECUTE_UDF] User defined function (mask_email: ("STRING") => STRING) failed due to: UDF mask_email.invoke panicked: end byte index 1 is not a char boundary; it is inside 'é' (bytes 0..2 of string). SQLSTATE: 39000
```

## Check the answer

```sh
cargo test --release           # 3 unit tests on tricky inputs + 2 SQL tests (nulls, a literal)
python3 check_with_python.py   # the same masking and totals in plain Python, without Krishiv
```

## The data

`data/customers.csv` holds 2,000 made-up customers. Every email uses the reserved `example.com`, `example.org` or
`example.net` domains, and every phone number uses the fictional 555-0100 to 555-0199 range, so none can belong to a
real person. Make it again with:

```sh
python3 tools/gen_customers.py data/customers.csv
```

## Try this next

- Add `mask_card` that keeps only the last four digits of a card number, and register it with one more line.
- Change the email rule to keep the first two letters, bump `version` to 2 and update the tests.
- Use `mask_email` inside a `GROUP BY` to count customers per masked address.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
