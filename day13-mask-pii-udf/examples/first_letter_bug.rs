//! A first try at mask_email with a hidden bug: `&name[..1]` takes the first *byte*, not the
//! first letter. It works for "priya" and breaks on "élodie", whose first letter takes two bytes.
//! Run it with `cargo run --release --example first_letter_bug` to see what the engine does.

use day13_mask_pii_udf::StringMask;
use futures::executor::block_on;
use krishiv::Session;

fn mask_email_v0(email: &str) -> String {
    match email.trim().to_lowercase().rsplit_once('@') {
        Some((name, domain)) if !name.is_empty() => format!("{}***@{domain}", &name[..1]),
        _ => "***".to_owned(),
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let session = Session::new()?;
    session.register_udf(StringMask::new("mask_email", mask_email_v0))?;
    let query = "SELECT mask_email(e) FROM VALUES ('priya.sharma@example.com'), \
                 ('élodie.martin@example.org') AS t(e)";
    let rows = block_on(block_on(session.sql(query))?.collect())?;
    println!("{rows:?}");
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("query failed: {e}");
        std::process::exit(1);
    }
}
