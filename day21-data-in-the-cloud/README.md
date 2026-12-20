# Day 21: Data in the cloud

## Goal

Query Parquet files where they live, with no download step. The program reads a public
[Hugging Face](https://huggingface.co/datasets/gvlassis/california_housing) dataset straight from `hf://` paths, then
reads the same data from an S3 bucket with the very same code: only the paths change, and the settings come from
the environment.

## Rust you will learn

- Cargo features: `krishiv = { version = "0.3.2", features = ["cloud"] }` compiles in the S3, Google Cloud Storage,
  Azure and Hugging Face clients. Without it, the default build reads local files only.
- Reading settings from the environment with `std::env::var` and `std::env::var_os`, and keeping keys out of code.
- Command-line arguments with `env::args().skip(1)`, and a `main` that returns `ExitCode`, so a failed job exits
  with a non-zero code and a readable message.

## Run it

```sh
cd day21-data-in-the-cloud
cargo run --release
```

The first build takes a few minutes, because the `cloud` feature compiles the cloud clients. With no arguments, the
program reads the three Parquet files of the dataset from Hugging Face (no account or token needed) and you should
see:

```text
Reading hf://datasets/gvlassis/california_housing/data/train-00000-of-00001.parquet
Reading hf://datasets/gvlassis/california_housing/data/validation-00000-of-00001.parquet
Reading hf://datasets/gvlassis/california_housing/data/test-00000-of-00001.parquet
All rows:
+--------+----------+------------+-----------+
| blocks | people   | avg_income | avg_value |
+--------+----------+------------+-----------+
| 20640  | 29421840 | 3.871      | 2.069     |
+--------+----------+------------+-----------+
North and south of latitude 36:
+-------+--------+-----------+
| half  | blocks | avg_value |
+-------+--------+-----------+
| north | 8826   | 1.937     |
| south | 11814  | 2.167     |
+-------+--------+-----------+
```

The same output is in [`expected_output.txt`](expected_output.txt). 20,640 rows is what the dataset card lists
(16,640 train + 2,000 validation + 2,000 test). House values are scaled: scikit-learn's description of this dataset
gives the median house value in hundreds of thousands of dollars, so 2.069 is about $207,000 (1990 census).

The Short's one-liner, which counts the rows of one file, is an example:

```sh
cargo run --release --example one_line
# 16640 rows
```

## Hugging Face paths

`hf://datasets/<owner>/<name>/<path to a file>`. Add `@<revision>` after the name to pin a version, for example
`hf://datasets/gvlassis/california_housing@main/data/train-00000-of-00001.parquet`.

In Krishiv 0.3.2 an `hf://` path must name a file: Hugging Face paths have no folder listing, so a folder or a glob
such as `data/*.parquet` fails with `KRISHIV_UNSUPPORTED_FEATURE`. Name each file, or pass several paths (that is
what `HF_FILES` in [`src/main.rs`](src/main.rs) does). For a private or gated dataset, set `HF_TOKEN`.

## The same code on S3

Pass `s3://` paths instead. The keys come from the standard environment variables, which Krishiv's S3 client reads
itself; the code only checks that they are set and never reads or prints them.

```sh
export AWS_ACCESS_KEY_ID=...        # never put keys in code or in git
export AWS_SECRET_ACCESS_KEY=...
cargo run --release -- s3://your-bucket/housing/
```

On S3 a folder works (the store can list it), and so do several named files. Set `S3_ENDPOINT` to use an
S3-compatible server such as MinIO; the program passes it to the engine as `fs.s3a.endpoint`.

### Try it without AWS

The video runs the S3 part against a local test server, not a real AWS bucket. To do the same:

```sh
pip install "moto[server]" boto3          # or run MinIO instead of moto
moto_server -p 9000 &
export S3_ENDPOINT=http://127.0.0.1:9000
export AWS_ACCESS_KEY_ID=testkey AWS_SECRET_ACCESS_KEY=testsecret   # test values for the local server only
python3 local_s3_bucket.py                # uploads the three files to s3://krishiv-test/housing/
cargo run --release -- s3://krishiv-test/housing/
```

The output is the same as the Hugging Face run above.

## What the code does

1. `main` takes the paths from the command line, or uses the three Hugging Face files.
2. `run` stops early with a clear message if a path is in S3 and the keys are missing.
3. `session_from_env` builds a `Session`, adding `fs.s3a.endpoint` only if `S3_ENDPOINT` is set.
4. `session.read().parquet(paths)` reads the files where they are; a temp view named `housing` makes the rest plain
   Spark SQL.

## Check the answer other ways

- The row counts match the [dataset card](https://huggingface.co/datasets/gvlassis/california_housing): 20,640 in
  total, 16,640 for the train file alone.
- [`check_with_python.py`](check_with_python.py) downloads the same three files and computes the same numbers with
  pyarrow, without Krishiv (`pip install pyarrow`, then `python3 check_with_python.py`):

  ```text
  blocks 20640 people 29421840 avg_income 3.871 avg_value 2.069
  north 8826 1.937
  south 11814 2.167
  ```

- `cargo test --release` checks the rule for when keys are needed (no network needed).

## The data

California Housing, from the 1990 US census: one row per block group, with median income, house age, rooms,
population, location and median house value. Hugging Face copy by
[gvlassis](https://huggingface.co/datasets/gvlassis/california_housing), MIT licence. Original source: Pace and
Barry, "Sparse spatial autoregressions" (1997).

## Try this next

- Pin the dataset to a fixed revision with `@<commit>` after the dataset name.
- Add a query of your own, for example the average house age in each half.
- Read only the train file and compare its averages with the full dataset.

## Video

Video link: _coming soon_

[Back to the course](../README.md)
