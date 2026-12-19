//! Episode 6: inside the results.
//! Read the Arrow record batches a Krishiv query returns, without copying them.

use krishiv::arrow::array::{Array, Float64Array, Int64Array, RecordBatch, StringViewArray};
use serde_json::{Value, json};

/// The dashboard query: units and revenue per product, best seller first.
pub const TOP_PRODUCTS: &str = "SELECT product,
        SUM(quantity)                        AS units,
        ROUND(SUM(quantity * unit_price), 2) AS revenue
 FROM sales
 GROUP BY product
 ORDER BY revenue DESC";

/// One result row. `product` is borrowed from the batch, not copied.
#[derive(Debug, PartialEq)]
pub struct ProductRow<'a> {
    pub product: &'a str,
    pub units: i64,
    pub revenue: f64,
}

/// Finds a column by name and downcasts it to the concrete array type `T`.
///
/// # Errors
/// When the column is missing or holds another type.
pub fn column<'a, T: Array + 'static>(batch: &'a RecordBatch, name: &str) -> Result<&'a T, String> {
    let array = batch
        .column_by_name(name)
        .ok_or_else(|| format!("no column named {name}"))?;
    array.as_any().downcast_ref::<T>().ok_or_else(|| {
        format!(
            "column {name} holds {}, not the type asked for",
            array.data_type()
        )
    })
}

/// Borrows every row of one batch as a `ProductRow`.
///
/// # Errors
/// When a column is missing or has an unexpected type.
pub fn rows(batch: &RecordBatch) -> Result<Vec<ProductRow<'_>>, String> {
    let product = column::<StringViewArray>(batch, "product")?;
    let units = column::<Int64Array>(batch, "units")?;
    let revenue = column::<Float64Array>(batch, "revenue")?;
    Ok((0..batch.num_rows())
        .map(|i| ProductRow {
            product: product.value(i),
            units: units.value(i),
            revenue: revenue.value(i),
        })
        .collect())
}

/// Adds up a whole column, reading Arrow's buffer as a plain `&[i64]` slice.
///
/// # Errors
/// When the column is missing or has nulls.
pub fn total_units(batches: &[RecordBatch]) -> Result<i64, String> {
    let mut total = 0;
    for batch in batches {
        let array = column::<Int64Array>(batch, "units")?;
        if array.null_count() > 0 {
            return Err("units has nulls".to_string());
        }
        let units: &[i64] = array.values();
        total += units.iter().sum::<i64>();
    }
    Ok(total)
}

/// Builds the JSON body the dashboard asks for.
#[must_use]
pub fn to_json(rows: &[ProductRow<'_>], total_units: i64) -> Value {
    let products: Vec<Value> = rows
        .iter()
        .map(|r| json!({ "product": r.product, "units": r.units, "revenue": r.revenue }))
        .collect();
    json!({ "total_units": total_units, "products": products })
}
