//! Day 13: analysts see customers with emails and phone numbers masked.
//! Registers two Rust SQL functions, then uses them from SQL and from the DataFrame API.

use arrow_cast::pretty::pretty_format_batches;
use day13_mask_pii_udf::register_masks;
use futures::executor::block_on;
use krishiv::functions::{call_udf, col};
use krishiv::{DataFrame, Session};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// The view analysts query: every column they need, contact details masked.
const ANALYST_VIEW: &str = "
    CREATE OR REPLACE TEMP VIEW customers_for_analysts AS
    SELECT customer_id, mask_email(email) AS email, mask_phone(phone) AS phone,
           city, lifetime_value
    FROM customers";

/// Runs `query` and returns the result as a printed table.
fn table(session: &Session, query: &str) -> Result<String> {
    let batches = block_on(block_on(session.sql(query))?.collect())?;
    Ok(pretty_format_batches(&batches)?.to_string())
}

/// The same masking with the DataFrame API.
fn masked_with_dataframe(customers: &DataFrame) -> DataFrame {
    customers.select([
        col("customer_id"),
        call_udf("mask_email", [col("email")]).alias("email"),
        call_udf("mask_phone", [col("phone")]).alias("phone"),
        col("city"),
        col("lifetime_value"),
    ])
}

fn main() -> Result<()> {
    let session = Session::new()?;
    register_masks(&session)?;

    let customers = session
        .read()
        .format("csv")
        .option("header", "true")
        .schema_ddl(
            "customer_id BIGINT, name STRING, email STRING, phone STRING, city STRING, \
             lifetime_value DOUBLE",
        )?
        .load(["data/customers.csv"]);
    block_on(customers.create_or_replace_temp_view("customers"))?;
    block_on(session.sql(ANALYST_VIEW))?;

    println!("What analysts see (first 8 customers):");
    let sql = table(
        &session,
        "SELECT * FROM customers_for_analysts ORDER BY customer_id LIMIT 8",
    )?;
    println!("{sql}");

    // The DataFrame API must give exactly the same rows as SQL.
    let df = masked_with_dataframe(&customers);
    block_on(df.create_or_replace_temp_view("masked_df"))?;
    let all_sql = table(
        &session,
        "SELECT * FROM customers_for_analysts ORDER BY customer_id",
    )?;
    let all_df = table(&session, "SELECT * FROM masked_df ORDER BY customer_id")?;
    assert_eq!(all_sql, all_df, "SQL and DataFrame results differ");
    println!("SQL and DataFrame API agree on every row.");

    // No raw email or phone number may survive the masking.
    let check = "
        SELECT count(*) AS customers,
               count(a.email) AS emails,
               count_if(a.email = '***') AS not_an_email,
               count_if(a.email = lower(trim(c.email))) AS raw_emails_left,
               count_if(a.phone = c.phone) AS raw_phones_left
        FROM customers c JOIN customers_for_analysts a USING (customer_id)";
    println!("{}", table(&session, check)?);

    // Masked data is still useful: revenue per email domain.
    let domains = "
        SELECT substring_index(email, '@', -1) AS domain,
               count(*) AS customers,
               round(sum(lifetime_value), 2) AS lifetime_value
        FROM customers_for_analysts
        WHERE email LIKE '%@%'
        GROUP BY domain
        ORDER BY domain";
    println!("{}", table(&session, domains)?);
    Ok(())
}
