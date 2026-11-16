#!/usr/bin/env python3
"""Alinha duas capturas para o `conformance diff --no-align`.

Ancora no primeiro frame que muda (como o `--align` do comparador) e escolhe o
deslocamento final (±3 frames) pelo **número de divergências do contrato** — o
critério que o gate usa. Contar |Δ| engana: numa série periódica um
deslocamento errado pode igualar os platôs e só errar as rampas, com soma
menor que a diferença real de sub-tick do alinhamento certo.

Uso: python3 align.py A.csv B.csv A-out.csv B-out.csv [--binary caminho]
"""
import argparse
import csv
import subprocess
import sys
from pathlib import Path


def load(path):
    frames = []
    with open(path) as handle:
        for row in csv.DictReader(handle):
            if row["universe"] != "0":
                continue
            frames.append((int(row["host_ns"]), bytes.fromhex(row["data_hex"])))
    return frames


def first_change(frames):
    for index in range(1, len(frames)):
        if frames[index][1] != frames[index - 1][1]:
            return index
    return 0


def write(path, frames):
    with open(path, "w") as handle:
        handle.write("idx,host_ns,universe,seq,len,data_hex\n")
        for index, (host_ns, data) in enumerate(frames):
            handle.write(
                "%d,%d,0,%d,%d,%s\n"
                % (index, host_ns, (index % 255) + 1, len(data), data.hex())
            )


def divergences(binary, a_path, b_path):
    result = subprocess.run(
        [str(binary), "diff", str(a_path), str(b_path), "--universe", "0", "--no-align"],
        capture_output=True,
        text=True,
    )
    for line in result.stdout.splitlines():
        if "divergências" in line:
            return int(line.split("divergências")[1].strip().split()[0])
    return 10**9


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("a")
    parser.add_argument("b")
    parser.add_argument("out_a")
    parser.add_argument("out_b")
    parser.add_argument("--binary", required=True)
    parser.add_argument("--search", type=int, default=3)
    args = parser.parse_args()

    a = load(args.a)
    b = load(args.b)
    a, b = a[first_change(a) :], b[first_change(b) :]

    tmp_a = Path(args.out_a).with_suffix(".tmp-a.csv")
    tmp_b = Path(args.out_b).with_suffix(".tmp-b.csv")
    best = None
    for shift in [0] + [s for s in range(-args.search, args.search + 1) if s != 0]:
        if shift >= 0:
            overlap = min(len(a), len(b) - shift)
            a_slice, b_slice = a[:overlap], b[shift : shift + overlap]
        else:
            overlap = min(len(a) + shift, len(b))
            a_slice, b_slice = a[-shift : -shift + overlap], b[:overlap]
        if overlap < 50:
            continue
        write(tmp_a, a_slice)
        write(tmp_b, b_slice)
        count = divergences(args.binary, tmp_a, tmp_b)
        if best is None or count < best[0]:
            best = (count, shift, overlap, a_slice, b_slice)
        if count == 0 and shift == 0:
            break
    if best is None:
        print("sem janela comparável")
        return 2
    count, shift, overlap, a_slice, b_slice = best
    write(args.out_a, a_slice)
    write(args.out_b, b_slice)
    print(f"alinhamento: {shift} frames · {overlap} comparáveis · {count} divergências")
    tmp_a.unlink(missing_ok=True)
    tmp_b.unlink(missing_ok=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
