"""Checks the Day 21 numbers with plain Python and pyarrow, no Krishiv.

Downloads the three California Housing Parquet files from Hugging Face into a temporary
folder, then computes the same totals as src/main.rs. Needs: pip install pyarrow
"""

import tempfile
import urllib.request
from pathlib import Path

import pyarrow as pa
import pyarrow.compute as pc
import pyarrow.parquet as pq

BASE = "https://huggingface.co/datasets/gvlassis/california_housing/resolve/main/data/"
FILES = ["train", "validation", "test"]

with tempfile.TemporaryDirectory() as tmp:
    tables = []
    for split in FILES:
        path = Path(tmp) / f"{split}.parquet"
        urllib.request.urlretrieve(f"{BASE}{split}-00000-of-00001.parquet", path)
        tables.append(pq.read_table(path))
    t = pa.concat_tables(tables)

print(
    "blocks", t.num_rows,
    "people", int(pc.sum(t["Population"]).as_py()),
    "avg_income", round(pc.mean(t["MedInc"]).as_py(), 3),
    "avg_value", round(pc.mean(t["MedHouseVal"]).as_py(), 3),
)
north = pc.greater_equal(t["Latitude"], 36)
for name, mask in [("north", north), ("south", pc.invert(north))]:
    half = t.filter(mask)
    print(name, half.num_rows, round(pc.mean(half["MedHouseVal"]).as_py(), 3))
