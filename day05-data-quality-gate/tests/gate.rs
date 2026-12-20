//! Locks in the validated behaviour: clean data passes, the planted problems fail.

use std::process::Command;

fn run(file: &str) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_day05-data-quality-gate"))
        .arg(file)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("the gate binary runs");
    let text = |b: Vec<u8>| String::from_utf8(b).expect("utf-8 output");
    (
        out.status.code().unwrap_or(-1),
        text(out.stdout),
        text(out.stderr),
    )
}

#[test]
fn clean_data_passes() {
    let (code, stdout, _) = run("data/sales.csv");
    assert_eq!(code, 0);
    assert!(stdout.contains("All 4 checks passed on 10000 rows"));
}

#[test]
fn planted_problems_stop_the_pipeline() {
    let (code, stdout, stderr) = run("data/sales_bad.csv");
    assert_eq!(code, 1);
    assert!(stdout.contains("FAIL  region is never null: 1 bad row(s)"));
    assert!(stdout.contains("FAIL  order_id is unique: 1 duplicated value(s)"));
    assert!(stdout.contains("FAIL  unit_price >= 0: 1 bad row(s)"));
    assert!(stdout.contains("PASS  quantity >= 1"));
    assert!(stderr.contains("3 checks failed: pipeline stopped"));
}

#[test]
fn a_missing_file_is_an_engine_error() {
    let (code, _, stderr) = run("data/missing.csv");
    assert_eq!(code, 2);
    assert!(stderr.starts_with("query failed [PATH_NOT_FOUND]"));
}

#[test]
fn a_missing_number_fails_its_check() {
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("missing_price.csv");
    std::fs::write(
        &file,
        "order_id,order_date,region,product,quantity,unit_price\n\
         1,2026-01-13,East,Laptop,2,899.0\n\
         2,2026-03-13,North,Phone,5,\n",
    )
    .expect("write the test file");
    let (code, stdout, _) = run(file.to_str().expect("utf-8 path"));
    assert_eq!(code, 1);
    assert!(stdout.contains("FAIL  unit_price >= 0: 1 bad row(s)"));
}
