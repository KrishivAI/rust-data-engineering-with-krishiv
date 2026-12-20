"""Makes data/customers.csv: fake customers for the Day 13 masking demo.

Every email uses the reserved example.com / example.org / example.net domains and every phone number uses the
fictional 555-0100 to 555-0199 range, so none of them can belong to a real person. A few rows are messy on purpose (extra spaces,
capitals, no @, nothing before the @, missing, an accented name) to test the masking functions.
"""

import csv
import random
import sys

FIRST = ["priya", "rahul", "ananya", "vikram", "ravi", "arjun", "meera", "kabir", "isha", "rohan", "diya", "aarav",
         "nisha", "dev", "kavya", "omar", "lena", "marco", "sofia", "chen", "yuki", "amara", "liam", "zara"]
LAST = ["sharma", "patel", "iyer", "khan", "gupta", "reddy", "nair", "das", "mehta", "singh", "rossi", "kim",
        "lopez", "okafor", "tanaka", "fischer", "silva", "wong"]
CITIES = ["Pune", "Mumbai", "Bengaluru", "Delhi", "Hyderabad", "Chennai", "London", "Berlin", "Singapore", "Toronto"]
DOMAINS = ["example.com", "example.org", "example.net"]
AREAS = ["212", "312", "415", "617", "202", "305"]
PHONE_STYLES = ["+1 {area}-555-01{a}", "({area}) 555-01{a}", "{area}.555.01{a}", "+1 {area} 555 01{a}"]


def phone(rng: random.Random) -> str:
    return rng.choice(PHONE_STYLES).format(area=rng.choice(AREAS), a=f"{rng.randrange(100):02d}")


def main(path: str, n: int = 2000, seed: int = 13) -> None:
    rng = random.Random(seed)
    rows = []
    for i in range(1, n + 1):
        first, last = rng.choice(FIRST), rng.choice(LAST)
        email = f"{first}.{last}{rng.randrange(100)}@{rng.choice(DOMAINS)}"
        rows.append([i, f"{first.title()} {last.title()}", email, phone(rng), rng.choice(CITIES),
                     f"{rng.uniform(20, 5000):.2f}"])
    # The messy ones, at fixed places so the output is easy to check.
    rows[1][1:3] = ["Rahul Patel", "  Rahul.Patel@EXAMPLE.ORG "]  # spaces and capitals
    rows[2][2] = "not-an-email"  # no @
    rows[3][2] = "@example.com"  # nothing before the @
    rows[4][2] = None  # missing (written as an empty field and read as null)
    rows[5][2] = "a@example.net"  # one-letter name
    rows[6][1:3] = ["Élodie Martin", "élodie.martin@example.org"]  # accented first letter
    rows[7][3] = "555"  # too short to be a phone number
    with open(path, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["customer_id", "name", "email", "phone", "city", "lifetime_value"])
        for r in rows:
            w.writerow(["" if v is None else v for v in r])


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "data/customers.csv")
