#!/usr/bin/env python3
"""Art-Net oracle capture: bind 127.0.0.1:6454 and log every ArtDmx frame.

Usage: python3 capture.py --seconds 6 --out run1.csv [--bind 127.0.0.1] [--port 6454]

Coexists with the QLC+ fork's own socket (Qt binds 0.0.0.0:6454 with
ShareAddress|ReuseAddressHint -> SO_REUSEADDR+SO_REUSEPORT on macOS).
Writes CSV: frame_index_per_universe,host_wall_ns,universe,sequence,length,data_hex

O `host_ns` é **relógio de parede** (`time.time_ns()`): em alguns ambientes o
`time.monotonic()` reinicia (~0) por processo, o que quebraria o alinhamento
entre a captura e os scripts de comando (cada um é um processo).
"""
import argparse
import socket
import struct
import time

ARTNET_DMX = 0x5000


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bind", default="127.0.0.1")
    ap.add_argument("--port", type=int, default=6454)
    ap.add_argument("--seconds", type=float, default=6.0)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEPORT, 1)
    sock.bind((args.bind, args.port))
    sock.settimeout(0.2)

    deadline = time.monotonic() + args.seconds
    per_universe = {}
    frames = 0
    other = 0
    with open(args.out, "w") as fh:
        fh.write("idx,host_ns,universe,seq,len,data_hex\n")
        while time.monotonic() < deadline:
            try:
                pkt, _ = sock.recvfrom(2048)
            except socket.timeout:
                continue
            t = time.time_ns()
            if len(pkt) < 18 or pkt[0:8] != b"Art-Net\x00":
                other += 1
                continue
            opcode = struct.unpack("<H", pkt[8:10])[0]
            if opcode != ARTNET_DMX:
                other += 1
                continue
            seq = pkt[12]
            universe = pkt[14] | (pkt[15] << 8)
            length = (pkt[16] << 8) | pkt[17]
            data = pkt[18:18 + length]
            idx = per_universe.get(universe, 0)
            per_universe[universe] = idx + 1
            fh.write("%d,%d,%d,%d,%d,%s\n"
                     % (idx, t, universe, seq, length, data.hex()))
            frames += 1
    print("frames=%d other_packets=%d universes=%s" % (frames, other, sorted(per_universe)))


if __name__ == "__main__":
    main()
