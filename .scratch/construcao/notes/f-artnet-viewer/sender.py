#!/usr/bin/env python3
"""Sender sintético para o smoke do `artnet-viewer`: 5 ArtDmx no universo 1 +
1 ArtPoll; imprime a resposta se houver (`--reply` do visualizador).

Uso: python3 sender.py [--port 6454] [--to 127.0.0.1]
"""
import argparse
import socket
import struct
import time

parser = argparse.ArgumentParser()
parser.add_argument("--port", type=int, default=6454)
parser.add_argument("--to", default="127.0.0.1")
args = parser.parse_args()


def artdmx(universe: int, seq: int, values: list) -> bytes:
    data = bytes(values)
    if len(data) % 2:
        data += b"\x00"
    return (
        b"Art-Net\x00"
        + struct.pack("<H", 0x5000)
        + struct.pack(">H", 14)
        + bytes([seq, 0, universe & 0xFF, universe >> 8])
        + struct.pack(">H", len(data))
        + data
    )


def artpoll() -> bytes:
    return b"Art-Net\x00" + struct.pack("<H", 0x2000) + struct.pack(">H", 14) + b"\x02\x00"


sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
sock.bind((args.to, 0))

for sequence in range(1, 6):
    sock.sendto(artdmx(1, sequence, [sequence * 10, 0, 255]), (args.to, args.port))
    time.sleep(0.1)
sock.sendto(artpoll(), (args.to, args.port))

sock.settimeout(1.0)
try:
    data, addr = sock.recvfrom(2048)
    opcode = struct.unpack("<H", data[8:10])[0]
    name = data[26:44].split(b"\0")[0].decode(errors="replace")
    print(f"resposta de {addr[0]}: opcode={opcode:#x} len={len(data)} nome={name!r}")
except socket.timeout:
    print("sem resposta (esperado sem --reply)")
sock.close()
