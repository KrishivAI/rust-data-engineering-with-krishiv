//! The Short's one-liner: count the rows of a Hugging Face Parquet file from Rust.
//! Run: cargo run --release --example one_line

use futures::executor::block_on;
use krishiv::Session;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let session = Session::new()?;
    let file = "hf://datasets/gvlassis/california_housing/\
                data/train-00000-of-00001.parquet";
    let rows = block_on(session.read().parquet([file]).count())?;
    println!("{rows} rows");
    Ok(())
}
