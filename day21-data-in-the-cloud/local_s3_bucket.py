"""Fills a local S3 test bucket with the Day 21 dataset, for trying the s3:// part without AWS.

Start a local S3-compatible server first (for example MinIO, or moto: pip install "moto[server]",
then `moto_server -p 9000`). This script downloads the three California Housing Parquet files from
Hugging Face and uploads them to s3://krishiv-test/housing/ on that server.

    export S3_ENDPOINT=http://127.0.0.1:9000
    export AWS_ACCESS_KEY_ID=testkey AWS_SECRET_ACCESS_KEY=testsecret   # test values only
    python3 local_s3_bucket.py

Needs: pip install boto3
"""

import os
import tempfile
import urllib.request
from pathlib import Path

import boto3

BASE = "https://huggingface.co/datasets/gvlassis/california_housing/resolve/main/data/"
BUCKET = "krishiv-test"

s3 = boto3.client("s3", endpoint_url=os.environ["S3_ENDPOINT"], region_name="us-east-1")
existing = [b["Name"] for b in s3.list_buckets().get("Buckets", [])]
if BUCKET not in existing:
    s3.create_bucket(Bucket=BUCKET)

with tempfile.TemporaryDirectory() as tmp:
    for split in ["train", "validation", "test"]:
        path = Path(tmp) / f"{split}.parquet"
        urllib.request.urlretrieve(f"{BASE}{split}-00000-of-00001.parquet", path)
        s3.upload_file(str(path), BUCKET, f"housing/{split}.parquet")
        print(f"uploaded s3://{BUCKET}/housing/{split}.parquet")
