//! Day 21: data in the cloud.
//! Queries Parquet files where they live, on Hugging Face or in an S3 bucket, with no download
//! step. The same code reads both: only the paths change, and the settings come from the
//! environment, never from the code.
//!
//! Needs the `cloud` feature: krishiv = { version = "0.3.2", features = ["cloud"] }

use std::env;
use std::process::ExitCode;

use arrow_cast::pretty::pretty_format_batches;
use futures::executor::block_on;
use krishiv::Session;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// A public dataset: California Housing (1990 census, MIT licence), all three splits.
/// hf:// has no folder listing in krishiv 0.3.2, so each file is named.
const HF_FILES: [&str; 3] = [
    "hf://datasets/gvlassis/california_housing/data/train-00000-of-00001.parquet",
    "hf://datasets/gvlassis/california_housing/data/validation-00000-of-00001.parquet",
    "hf://datasets/gvlassis/california_housing/data/test-00000-of-00001.parquet",
];

/// Builds a session from the environment.
/// S3_ENDPOINT points at an S3-compatible server (MinIO, a local test server).
/// The keys (AWS_ACCESS_KEY_ID, AWS_SECRET_ACCESS_KEY) are read by the S3 store itself.
fn session_from_env() -> Result<Session> {
    let mut builder = Session::builder();
    if let Ok(endpoint) = env::var("S3_ENDPOINT") {
        builder = builder.config("fs.s3a.endpoint", endpoint);
    }
    Ok(builder.build()?)
}

/// True when any path is in S3, so the program needs keys.
fn needs_s3_keys(paths: &[String]) -> bool {
    paths
        .iter()
        .any(|p| p.starts_with("s3://") || p.starts_with("s3a://"))
}

/// True when both S3 keys are set in the environment (their values are never printed).
fn has_s3_keys() -> bool {
    env::var_os("AWS_ACCESS_KEY_ID").is_some() && env::var_os("AWS_SECRET_ACCESS_KEY").is_some()
}

/// Runs `query` and prints the result as a table.
fn show(session: &Session, query: &str) -> Result<()> {
    let batches = block_on(block_on(session.sql(query))?.collect())?;
    println!("{}", pretty_format_batches(&batches)?);
    Ok(())
}

fn run(paths: &[String]) -> Result<()> {
    if needs_s3_keys(paths) && !has_s3_keys() {
        return Err("set AWS_ACCESS_KEY_ID and AWS_SECRET_ACCESS_KEY to read from S3".into());
    }
    let session = session_from_env()?;
    for path in paths {
        println!("Reading {path}");
    }
    let housing = session.read().parquet(paths);
    block_on(housing.create_or_replace_temp_view("housing"))?;

    println!("All rows:");
    show(
        &session,
        "SELECT COUNT(*) AS blocks,
                CAST(SUM(Population) AS BIGINT) AS people,
                ROUND(AVG(MedInc), 3) AS avg_income,
                ROUND(AVG(MedHouseVal), 3) AS avg_value
         FROM housing",
    )?;

    println!("North and south of latitude 36:");
    show(
        &session,
        "SELECT IF(Latitude >= 36, 'north', 'south') AS half,
                COUNT(*) AS blocks,
                ROUND(AVG(MedHouseVal), 3) AS avg_value
         FROM housing
         GROUP BY 1
         ORDER BY 1",
    )?;
    Ok(())
}

fn main() -> ExitCode {
    // Paths come from the command line; with none, the public Hugging Face files.
    let mut paths: Vec<String> = env::args().skip(1).collect();
    if paths.is_empty() {
        paths = HF_FILES.iter().map(|p| p.to_string()).collect();
    }
    match run(&paths) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_s3_paths_need_keys() {
        let s3 = vec!["s3://my-bucket/housing/train.parquet".to_string()];
        let hf: Vec<String> = HF_FILES.iter().map(|p| p.to_string()).collect();
        assert!(needs_s3_keys(&s3));
        assert!(!needs_s3_keys(&hf));
    }
}
