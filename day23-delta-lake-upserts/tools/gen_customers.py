"""Synthetic customer files for Day 23 (no real people). Run from the day folder:
    python3 tools/gen_customers.py
Writes data/customers_day1.csv (the first full export) and data/customers_day2.csv,
data/customers_day3.csv (each day's new and changed customers)."""
import csv, random

random.seed(23)
FIRST = ["Asha", "Ravi", "Meera", "Arjun", "Priya", "Kabir", "Isha", "Rohan", "Anaya", "Vikram",
         "Sara", "Leo", "Mia", "Noah", "Zara", "Omar", "Lina", "Dev", "Nina", "Kiran"]
LAST = ["Patel", "Rao", "Shah", "Iyer", "Das", "Khan", "Singh", "Mehta", "Nair", "Gupta",
        "Lee", "Brown", "Garcia", "Kim", "Silva", "Novak", "Ahmed", "Costa", "Reddy", "Joshi"]
CITIES = ["Pune", "Mumbai", "Bengaluru", "Delhi", "Hyderabad", "Chennai", "Kolkata", "Jaipur"]
TIERS = ["bronze", "silver", "gold"]
COLS = ["customer_id", "name", "email", "city", "tier", "updated_at"]


def person(cid, day):
    f, l = random.choice(FIRST), random.choice(LAST)
    return {"customer_id": cid, "name": f"{f} {l}",
            "email": f"{f.lower()}.{l.lower()}{cid}@example.com",
            "city": random.choice(CITIES), "tier": random.choice(TIERS),
            "updated_at": f"2027-01-{day:02d} 0{random.randint(1, 9)}:{random.randint(0, 59):02d}:00"}


def changed(row, day):
    new = dict(row)
    if random.random() < 0.6:
        new["city"] = random.choice([c for c in CITIES if c != row["city"]])
    else:
        new["tier"] = random.choice([t for t in TIERS if t != row["tier"]])
    new["updated_at"] = f"2027-01-{day:02d} 1{random.randint(0, 9)}:{random.randint(0, 59):02d}:00"
    return new


def write(path, rows):
    with open(path, "w", newline="") as fh:
        w = csv.DictWriter(fh, COLS)
        w.writeheader()
        w.writerows(rows)


state = {cid: person(cid, 11) for cid in range(1001, 2001)}  # day 1: 1,000 customers
write("data/customers_day1.csv", list(state.values()))
next_id = 2001
for day, n_changed, n_new in [(2, 80, 40), (3, 45, 15)]:
    ids = random.sample(sorted(state), n_changed)
    rows = [changed(state[i], 10 + day) for i in ids]
    for r in rows:
        state[r["customer_id"]] = r
    for _ in range(n_new):
        state[next_id] = person(next_id, 10 + day)
        rows.append(state[next_id])
        next_id += 1
    random.shuffle(rows)
    write(f"data/customers_day{day}.csv", rows)
print("customers after day 3:", len(state))
