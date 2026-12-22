//! Day 15: a custom aggregate in Rust.
//!
//! `weighted_avg(x, w)` = SUM(x * w) / SUM(w), per group. Here it answers
//! "what discount did each region really give, weighted by revenue?",
//! which no built-in aggregate gives in one call.

use std::sync::{Arc, OnceLock};

use krishiv::arrow::array::cast::AsArray;
use krishiv::arrow::array::types::Float64Type;
use krishiv::arrow::array::{ArrayRef, Float64Array};
use krishiv::{
    AggregateUdf, ArgField, DataType, GroupsAccumulator, InvokeContext, ReturnField, Signature,
    StateField, UdfArg, UdfError, UdfInputType,
};

/// Step 1, the maths on paper: sum of value times weight, over the sum of weights.
/// `None` when there is nothing to average (no rows, or all weights zero).
#[must_use]
pub fn weighted_avg(rows: &[(f64, f64)]) -> Option<f64> {
    let mut sum_xw = 0.0;
    let mut sum_w = 0.0;
    for &(x, w) in rows {
        sum_xw += x * w;
        sum_w += w;
    }
    (sum_w != 0.0).then(|| sum_xw / sum_w)
}

/// Step 2, the declaration: name, argument types, result type and state layout.
#[derive(Debug)]
pub struct WeightedAvg;

impl AggregateUdf for WeightedAvg {
    fn name(&self) -> &str {
        "weighted_avg"
    }

    fn version(&self) -> u32 {
        1
    }

    fn signature(&self) -> &Signature {
        static SIG: OnceLock<Signature> = OnceLock::new();
        SIG.get_or_init(|| {
            // (value, weight): both cast to DOUBLE by the analyzer.
            Signature::Exact(vec![
                UdfInputType::Exact(DataType::Double),
                UdfInputType::Exact(DataType::Double),
            ])
        })
    }

    fn return_field(&self, _args: &[ArgField]) -> Result<ReturnField, UdfError> {
        // Null when a group's weights add up to zero.
        Ok(ReturnField {
            data_type: DataType::Double,
            nullable: true,
        })
    }

    fn state_fields(&self, _args: &[ArgField]) -> Result<Vec<StateField>, UdfError> {
        // The partial result that travels between workers: two running sums.
        Ok(vec![
            StateField {
                name: "sum_xw".to_owned(),
                data_type: DataType::Double,
                nullable: false,
            },
            StateField {
                name: "sum_w".to_owned(),
                data_type: DataType::Double,
                nullable: false,
            },
        ])
    }

    fn accumulator(
        &self,
        _args: &[ArgField],
        _ctx: &InvokeContext,
    ) -> Result<Box<dyn GroupsAccumulator>, UdfError> {
        Ok(Box::new(WeightedAvgAcc::default()))
    }
}

/// Step 2, the state: one slot per group, indexed by the group number.
#[derive(Debug, Default)]
pub struct WeightedAvgAcc {
    sum_xw: Vec<f64>,
    sum_w: Vec<f64>,
}

/// The values of argument or state column `i` as `f64`s.
fn f64s<'a>(array: &'a ArrayRef, what: &str) -> Result<&'a Float64Array, UdfError> {
    array
        .as_primitive_opt::<Float64Type>()
        .ok_or_else(|| UdfError::new(format!("{what} is not DOUBLE")))
}

impl GroupsAccumulator for WeightedAvgAcc {
    fn resize(&mut self, groups: usize) {
        // New groups start empty: both sums at zero.
        self.sum_xw.resize(groups, 0.0);
        self.sum_w.resize(groups, 0.0);
    }

    fn update(&mut self, args: &[UdfArg<'_>], groups: &[u32]) -> Result<(), UdfError> {
        let x = args[0].array();
        let w = args[1].array();
        let (x, w) = (f64s(&x, "value")?, f64s(&w, "weight")?);
        // A literal argument arrives as a one-row array: reuse its row 0.
        let at = |a: &Float64Array, i: usize| a.value(if a.len() == 1 { 0 } else { i });
        for (i, &g) in groups.iter().enumerate() {
            let (xi, wi) = (at(x, i), at(w, i));
            self.sum_xw[g as usize] += xi * wi;
            self.sum_w[g as usize] += wi;
        }
        Ok(())
    }

    fn merge(&mut self, states: &[ArrayRef], groups: &[u32]) -> Result<(), UdfError> {
        // Partial sums from another accumulator: just add them.
        let (sxw, sw) = (f64s(&states[0], "sum_xw")?, f64s(&states[1], "sum_w")?);
        for (i, &g) in groups.iter().enumerate() {
            self.sum_xw[g as usize] += sxw.value(i);
            self.sum_w[g as usize] += sw.value(i);
        }
        Ok(())
    }

    fn state(&self, groups: &[u32]) -> Result<Vec<ArrayRef>, UdfError> {
        let pick = |v: &[f64]| -> ArrayRef {
            Arc::new(Float64Array::from_iter_values(
                groups.iter().map(|&g| v[g as usize]),
            ))
        };
        Ok(vec![pick(&self.sum_xw), pick(&self.sum_w)])
    }

    fn evaluate(&self, groups: &[u32]) -> Result<ArrayRef, UdfError> {
        let out: Float64Array = groups
            .iter()
            .map(|&g| {
                let (sxw, sw) = (self.sum_xw[g as usize], self.sum_w[g as usize]);
                (sw != 0.0).then(|| sxw / sw)
            })
            .collect();
        Ok(Arc::new(out))
    }

    fn size(&self) -> usize {
        (self.sum_xw.capacity() + self.sum_w.capacity()) * std::mem::size_of::<f64>()
    }
}

/// The columns of `data/orders.csv`, with fixed types.
pub const ORDERS_SCHEMA: &str = concat!(
    "order_id BIGINT, region STRING, product STRING, ",
    "quantity INT, discount DOUBLE, revenue DOUBLE"
);

/// Plain average, weighted average and the SQL check, per region.
pub const REPORT: &str = "
SELECT region,
       COUNT(*)                                AS orders,
       ROUND(AVG(discount), 4)                 AS plain_avg,
       ROUND(weighted_avg(discount, revenue), 4) AS weighted,
       ROUND(SUM(discount * revenue) / SUM(revenue), 4) AS sql_check
FROM orders
GROUP BY region
ORDER BY weighted DESC";

/// The largest gap between the custom aggregate and the plain SQL formula, over all regions.
pub const CHECK: &str = "
SELECT MAX(ABS(weighted - sql_check)) AS largest_gap
FROM (
  SELECT region,
         weighted_avg(discount, revenue)       AS weighted,
         SUM(discount * revenue) / SUM(revenue) AS sql_check
  FROM orders
  GROUP BY region
)";
