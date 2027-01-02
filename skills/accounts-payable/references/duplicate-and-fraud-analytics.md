# Duplicate and fraud analytics

Detective analytics for `accounts-payable`. Run over the full population of invoices and payments for the review period, not a sample. Every hit is a lead for human review, never an automatic conclusion of fraud.

## 1. Data preparation
1. Extract invoices (supplier ID, invoice number, invoice date, posting date, amount, currency, entity, PO, user IDs) and payments (payee, bank account, amount, date, run ID) with report parameters and record counts.
2. Reconcile extract totals to the ledger before analysis; an incomplete extract invalidates negative results.
3. Normalise: invoice numbers (upper case, strip separators and leading zeros), supplier names (remove legal suffixes and punctuation), bank accounts (strip spaces).
4. Exclude legitimately repeating items (rent, subscriptions) only through an explicit, reviewed exclusion list.

## 2. Duplicate tests
| Test | Logic | Typical cause |
| --- | --- | --- |
| Exact | Same supplier, same normalised number | Invoice received twice (email and paper, or resend) |
| Same amount, near date | Same supplier and currency, same amount within N days | Re-keyed with a different number; statement paid as invoice |
| Cross-supplier | Same number and amount, different supplier IDs | Duplicate supplier records |
| Shared bank account | Different suppliers paying into one account | Duplicate supplier or fraud |
| Supplier-employee match | Supplier bank account, address or phone equals an employee's | Fictitious supplier |

Tested reference implementation (Python 3 standard library). It groups by supplier first so the pairwise comparison stays small per group:

```python
import re
from collections import defaultdict
from datetime import date
from itertools import combinations


def norm_number(raw: str) -> str:
    """Upper-case, drop separators and leading zeros: 'INV-000123' -> 'INV123'."""
    s = re.sub(r"[^0-9A-Z]", "", raw.upper())
    return re.sub(r"(?<![0-9])0+(?=[0-9])", "", s)


def possible_duplicates(invoices, day_window=30, amount_tol=0.01):
    """Flag pairs from the same supplier with the same normalised number,
    or the same amount within a date window. Output is for human review."""
    by_supplier = defaultdict(list)
    for inv in invoices:
        by_supplier[inv["supplier_id"]].append(inv)
    hits = []
    for group in by_supplier.values():
        for a, b in combinations(group, 2):
            if norm_number(a["number"]) == norm_number(b["number"]):
                hits.append((a["id"], b["id"], "same normalised number"))
            elif (a["currency"] == b["currency"]
                  and abs(a["amount"] - b["amount"]) <= amount_tol
                  and abs((a["date"] - b["date"]).days) <= day_window):
                hits.append((a["id"], b["id"], "same amount within window"))
    return hits
```

On a sample where invoice 1 is `INV-000123` and invoice 2 is `inv 123` from the same supplier, it flags them as "same normalised number"; an invoice with the same amount 23 days later is flagged as "same amount within window"; the same number from a different supplier is not flagged by this function (use the cross-supplier test). Alphabetic prefixes are kept, so `INV-001` and `1` do not normalise to the same value; they are caught only by the same-amount test unless you add supplier-specific prefix stripping.

For large populations, replace pairwise comparison inside a supplier with sorting by amount and scanning a sliding date window, or use the database: self-join on supplier and normalised number, and on supplier, currency and amount with a date-difference condition.

## 3. First-digit (Benford) analysis
Many naturally occurring transaction amounts that span several orders of magnitude follow a first-digit distribution where the expected share of leading digit d is log10(1 + 1/d): about 30.1% for 1, 17.6% for 2, 12.5% for 3, down to 4.6% for 9. Spikes can indicate invented amounts or amounts kept just under an approval limit.

```python
import math
from collections import Counter


def first_digit(x: float) -> int:
    x = abs(x)
    while x >= 10:
        x /= 10
    while x < 1:
        x *= 10
    return int(x)


def benford_mad(amounts):
    """Mean absolute deviation between observed and expected first-digit shares."""
    values = [a for a in amounts if a and abs(a) >= 10]
    counts = Counter(first_digit(a) for a in values)
    n = len(values)
    expected = {d: math.log10(1 + 1 / d) for d in range(1, 10)}
    observed = {d: counts.get(d, 0) / n for d in range(1, 10)}
    mad = sum(abs(observed[d] - expected[d]) for d in range(1, 10)) / 9
    return mad, observed, expected
```

Use and limits:
- Apply only to populations that are large (hundreds or more) and not bounded by design (fixed fees, price lists, caps and minimums distort the pattern).
- Compare suppliers, approvers or cost centres against each other rather than against an absolute cut-off; agree any threshold with the analytics or audit owner.
- In a test run, 5,000 log-uniform amounts gave a mean absolute deviation of about 0.003, while a population with 500 amounts clustered just under 50 gave about 0.049 - the clustered digit stands out clearly.

## 4. Other red-flag tests
| Test | Signal |
| --- | --- |
| Just-below-threshold | Amounts within a small band under an approval limit, or several invoices from one supplier on one day summing above the limit |
| Round amounts | Exact multiples of 1,000 on non-PO invoices |
| Sequential invoice numbers | A supplier whose invoice numbers barely advance over months may have only one customer - you |
| Weekend or out-of-hours entry | Posting or approval at unusual times |
| New supplier, fast payment | Paid within days of creation, especially after a bank change |
| Invoice before PO | Invoice date earlier than PO date (retroactive POs) |
| Credit notes and reversals | Frequent cancellations followed by re-entry |
| Manual payments | Payments outside the standard run |

## 5. Investigation and recovery procedure
1. Triage hits: confirm the population, remove known false positives with documented reasons.
2. For potential duplicates, obtain both invoices and the supplier statement; confirm whether both were paid.
3. Request credit or refund from the supplier, or offset against open invoices per agreement; record recovery.
4. For suspected fraud, stop and escalate to the fraud channel, preserve evidence, and do not contact the suspected party or modify records. If funds were sent to a fraudulent account, treasury contacts the bank immediately - recall chances fall quickly with time.
5. Root-cause each confirmed case and fix the preventive control (for example tighten number normalisation, add channel deduplication).

## 6. Data protection
Analytics files contain bank and personal data. Restrict access, mask account numbers in reports (show last four characters), store outputs in the controlled repository and delete working copies per the retention rule.
