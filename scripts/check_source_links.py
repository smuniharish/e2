#!/usr/bin/env python3
"""Validate source URL metadata and optionally check remote HTTP reachability."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor, as_completed
from urllib.request import Request, urlopen
from urllib.error import HTTPError, URLError
import argparse
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
REGISTRY = ROOT / "evidence/source-registry.yaml"


def read_sources():
    text = REGISTRY.read_text(encoding="utf-8")
    blocks = re.split(r"^  - id: ", text, flags=re.M)[1:]
    sources = []
    for block in blocks:
        lines = block.splitlines()
        source_id = lines[0].strip()
        match = re.search(r"^    url: (https?://\S+)$", block, re.M)
        sources.append((source_id, match.group(1) if match else None))
    return sources


def check_url(item, timeout):
    source_id, url = item
    if not url:
        return source_id, "INVALID", "missing URL"
    request = Request(url, method="HEAD", headers={"User-Agent": "EngineeringExcellenceSourceChecker/1.0"})
    try:
        with urlopen(request, timeout=timeout) as response:
            return source_id, "OK", f"HTTP {response.status}"
    except HTTPError as exc:
        if exc.code not in (403, 405, 501):
            return source_id, "HTTP_ERROR", f"HTTP {exc.code}"
    except (URLError, TimeoutError, OSError) as exc:
        return source_id, "UNREACHABLE", str(exc)
    # Some documentation hosts do not implement HEAD. Retry with a small GET.
    try:
        request = Request(url, headers={"User-Agent": "EngineeringExcellenceSourceChecker/1.0", "Range": "bytes=0-0"})
        with urlopen(request, timeout=timeout) as response:
            return source_id, "OK", f"GET HTTP {response.status}"
    except (HTTPError, URLError, TimeoutError, OSError) as exc:
        return source_id, "UNVERIFIED", str(exc)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--network", action="store_true", help="Perform remote HTTP checks (may be rate-limited or blocked)")
    parser.add_argument("--timeout", type=float, default=8.0, help="Per-request timeout in seconds")
    parser.add_argument("--workers", type=int, default=4, help="Maximum concurrent checks (1-8)")
    args = parser.parse_args()
    if args.timeout <= 0 or not 1 <= args.workers <= 8:
        parser.error("timeout must be positive and workers must be between 1 and 8")
    sources = read_sources()
    ids = [source_id for source_id, _ in sources]
    errors = []
    if len(ids) != len(set(ids)):
        errors.append("duplicate source IDs")
    invalid = [(source_id, url) for source_id, url in sources if not url or not url.startswith("https://")]
    if invalid:
        errors.extend(f"{source_id}: missing or non-HTTPS URL ({url})" for source_id, url in invalid)
    print(f"Source records: {len(sources)}")
    print("Metadata: " + ("PASS" if not errors else "FAIL"))
    for error in errors:
        print("ERROR:", error)
    if args.network:
        counts = {}
        with ThreadPoolExecutor(max_workers=args.workers) as pool:
            futures = [pool.submit(check_url, item, args.timeout) for item in sources]
            for future in as_completed(futures):
                source_id, status, detail = future.result()
                counts[status] = counts.get(status, 0) + 1
                print(f"{status:12} {source_id}: {detail}")
        print("Network summary: " + ", ".join(f"{k}={v}" for k, v in sorted(counts.items())))
        if any(k in counts for k in ("HTTP_ERROR", "UNREACHABLE")):
            print("NOTE: network failures can be caused by rate limits, access controls or transient errors; triage manually.")
    else:
        print("Network checks skipped. Use --network for optional reachability checks.")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
