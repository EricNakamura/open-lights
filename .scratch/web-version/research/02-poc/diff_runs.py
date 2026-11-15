#!/usr/bin/env python3
"""Compare two capture.py runs tick by tick (same .qxw, same base time).

Usage: python3 diff_runs.py run1.csv run2.csv [--universe 0] [--show 5]

Prints: frame counts, rate, jitter, frames identical, first divergence,
per-frame max channel delta distribution.
"""
import argparse
import csv


def load(path, universe):
    rows = []
    with open(path) as fh:
        r = csv.DictReader(fh)
        for row in r:
            if int(row["universe"]) != universe:
                continue
            rows.append((int(row["host_ns"]), int(row["seq"]), bytes.fromhex(row["data_hex"])))
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("a")
    ap.add_argument("b")
    ap.add_argument("--universe", type=int, default=0)
    ap.add_argument("--show", type=int, default=5)
    args = ap.parse_args()

    a = load(args.a, args.universe)
    b = load(args.b, args.universe)
    print("frames A=%d B=%d" % (len(a), len(b)))

    for name, rows in (("A", a), ("B", b)):
        if len(rows) < 3:
            continue
        deltas = [rows[i + 1][0] - rows[i][0] for i in range(len(rows) - 1)]
        deltas_ms = sorted(d / 1e6 for d in deltas)
        seq_gaps = [rows[i + 1][1] - rows[i][1] for i in range(len(rows) - 1)]
        missing = sum(1 for g in seq_gaps if g != 1)
        print("%s: rate=%.2f Hz  delta ms min/p50/p95/max=%.2f/%.2f/%.2f/%.2f  seq_gaps!=1: %d"
              % (name, 1000.0 / (sum(deltas) / len(deltas) / 1e6) if deltas else 0,
                 deltas_ms[0], deltas_ms[len(deltas_ms) // 2], deltas_ms[int(len(deltas_ms) * 0.95)],
                 deltas_ms[-1], missing))

    n = min(len(a), len(b))
    identical = 0
    first_div = None
    max_deltas = []
    for i in range(n):
        da, db = a[i][2], b[i][2]
        w = min(len(da), len(db))
        d = max((abs(da[j] - db[j]) for j in range(w)), default=0)
        max_deltas.append(d)
        if d == 0:
            identical += 1
            continue
        if first_div is None:
            first_div = i
    print("compared=%d identical=%d (%.1f%%) first_divergence=%s"
          % (n, identical, 100.0 * identical / n if n else 0, first_div))

    hist = {}
    for d in max_deltas:
        bucket = 0 if d == 0 else (1 if d == 1 else (2 if d == 2 else (3 if d <= 5 else 4)))
        hist[bucket] = hist.get(bucket, 0) + 1
    print("max-channel-delta per frame: 0:%d 1:%d 2:%d 3-5:%d >5:%d"
          % (hist.get(0, 0), hist.get(1, 0), hist.get(2, 0), hist.get(3, 0), hist.get(4, 0)))

    for i in range(min(args.show, n)):
        print("frame %d A=%s B=%s" % (i, a[i][2].hex(), b[i][2].hex()))


if __name__ == "__main__":
    main()
