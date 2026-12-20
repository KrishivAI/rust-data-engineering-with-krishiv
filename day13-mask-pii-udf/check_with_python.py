"""Checks the Rust output with plain Python (no Krishiv): same masking rules, same totals."""

import csv
from collections import defaultdict


def mask_email(email: str) -> str:
    email = email.strip().lower()
    name, at, domain = email.rpartition("@")
    if not at or not name or not domain:
        return "***"
    return f"*@{domain}" if len(name) == 1 else f"{name[0]}***@{domain}"


def mask_phone(phone: str) -> str:
    phone = phone.strip()
    digits = sum(c.isdigit() for c in phone)
    if digits < 7:
        return "***"
    out, seen = [], 0
    for c in phone:
        if c.isdigit():
            seen += 1
            c = c if seen > digits - 4 else "*"
        out.append(c)
    return "".join(out)


rows = list(csv.DictReader(open("data/customers.csv", encoding="utf-8")))
emails = [mask_email(r["email"]) if r["email"] else None for r in rows]
phones = [mask_phone(r["phone"]) for r in rows]
leaks = sum(e == r["email"].strip().lower() for e, r in zip(emails, rows) if e) + sum(
    p == r["phone"] for p, r in zip(phones, rows)
)
by_domain = defaultdict(lambda: [0, 0.0])
for e, r in zip(emails, rows):
    if e and "@" in e:
        by_domain[e.split("@")[1]][0] += 1
        by_domain[e.split("@")[1]][1] += float(r["lifetime_value"])
print("customers", len(rows), "emails", sum(e is not None for e in emails), "not_an_email", emails.count("***"),
      "raw_left", leaks)
for d in sorted(by_domain):
    print(d, by_domain[d][0], round(by_domain[d][1], 2))
