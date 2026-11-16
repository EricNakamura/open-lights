#!/usr/bin/env python3
"""Alinha duas capturas para o `conformance diff --no-align`.

Candidatos: começo cru e começo ancorado no 1º frame que muda (o oráculo manda
1–2 frames de zeros antes do 1º tick; mas quando a captura dele já começa no
meio do padrão, a âncora atrapalha) × deslocamento relativo ±search. Vence o
**menor número de divergências do contrato**; empate fica com o primeiro.

Foi assim que o gate da F3a ficou estável: contar |Δ| engana numa série
periódica, e âncora sozinha erra quando o oráculo perde o começo.

Uso: python3 align.py A.csv B.csv A-out.csv B-out.csv --binary <conformance>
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


def write(path, frames):
    with open(path, "w") as handle:
        handle.write("idx,host_ns,universe,seq,len,data_hex\n")
        for index, (host_ns, data) in enumerate(frames):
            handle.write(
                "%d,%d,0,%d,%d,%s\n"
                % (index, host_ns, (index % 255) + 1, len(data), data.hex())
            )


def first_change(frames):
    """Primeiro frame cujos dados diferem do anterior (o `--align` do comparador)."""
    for index in range(1, len(frames)):
        if frames[index][1] != frames[index - 1][1]:
            return index
    return 0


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


def candidates(a, b, search):
    anchor_a, anchor_b = first_change(a), first_change(b)
    pairs = []
    seen = set()
    for base_a in (0, anchor_a):
        for base_b in (0, anchor_b):
            for shift in range(-search, search + 1):
                a_start, b_start = base_a, base_b + shift
                if b_start < 0:
                    a_start += -b_start
                    b_start = 0
                if (a_start, b_start) not in seen:
                    seen.add((a_start, b_start))
                    pairs.append((a_start, b_start))
    return pairs


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("a")
    parser.add_argument("b")
    parser.add_argument("out_a")
    parser.add_argument("out_b")
    parser.add_argument("--binary", required=True)
    parser.add_argument("--search", type=int, default=2)
    args = parser.parse_args()

    a = load(args.a)
    b = load(args.b)
    tmp_a = Path(args.out_a).with_suffix(".tmp-a.csv")
    tmp_b = Path(args.out_b).with_suffix(".tmp-b.csv")

    best = None
    for a_start, b_start in candidates(a, b, args.search):
        a_slice, b_slice = a[a_start:], b[b_start:]
        overlap = min(len(a_slice), len(b_slice))
        if overlap < 50:
            continue
        a_slice, b_slice = a_slice[:overlap], b_slice[:overlap]
        write(tmp_a, a_slice)
        write(tmp_b, b_slice)
        count = divergences(args.binary, tmp_a, tmp_b)
        if best is None or count < best[0]:
            best = (count, a_start, b_start, overlap, a_slice, b_slice)

    if best is None:
        print("sem janela comparável")
        return 2
    count, a_start, b_start, overlap, a_slice, b_slice = best
    write(args.out_a, a_slice)
    write(args.out_b, b_slice)
    print(
        f"alinhamento: A+{a_start} B+{b_start} · {overlap} comparáveis · {count} divergências"
    )
    tmp_a.unlink(missing_ok=True)
    tmp_b.unlink(missing_ok=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
