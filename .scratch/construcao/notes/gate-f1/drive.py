#!/usr/bin/env python3
"""Roda o roteiro do gate nos dois engines e grava os tempos dos checkpoints.

Uso:
  python3 drive.py oracle --wait-before 2.0 --out steps-oracle.json   # webaccess (:9999)
  python3 drive.py rust  --port 9765 --token dev --out steps-rust.json

Os checkpoints ficam em **relógio de parede** (`time.time()`, o mesmo das
capturas de ArtDmx — `monotonic()` reinicia por processo neste ambiente), então
o comparador só precisa dos fins de passo.
"""
import argparse
import base64
import json
import os
import socket
import struct
import time

from timeline import STEPS


class WS:
    """Cliente RFC6455 mínimo (o mesmo do drive_ws.py da PoC)."""

    def __init__(self, host, port, path="/"):
        self.sock = socket.create_connection((host, port), timeout=5)
        key = base64.b64encode(os.urandom(16)).decode()
        req = (
            "GET %s HTTP/1.1\r\nHost: %s:%d\r\nUpgrade: websocket\r\n"
            "Connection: Upgrade\r\nSec-WebSocket-Key: %s\r\nSec-WebSocket-Version: 13\r\n\r\n"
            % (path, host, port, key)
        )
        self.sock.sendall(req.encode())
        buf = b""
        while b"\r\n\r\n" not in buf:
            buf += self.sock.recv(4096)
        assert b"101" in buf.split(b"\r\n")[0], buf[:200]

    def send(self, text):
        payload = text.encode()
        mask = os.urandom(4)
        header = b"\x81"
        n = len(payload)
        if n < 126:
            header += struct.pack("!B", 0x80 | n)
        elif n < 65536:
            header += struct.pack("!BH", 0x80 | 126, n)
        else:
            header += struct.pack("!BQ", 0x80 | 127, n)
        masked = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
        self.sock.sendall(header + mask + masked)
        print("[%.3f] -> %s" % (time.time(), text))

    def drain(self, seconds):
        end = time.time() + seconds
        self.sock.settimeout(0.05)
        while time.time() < end:
            try:
                head = self.sock.recv(2)
            except (socket.timeout, TimeoutError):
                continue

            if len(head) < 2:
                return
            length = head[1] & 0x7F
            if length == 126:
                length = struct.unpack("!H", self._recv_exact(2))[0]
            elif length == 127:
                length = struct.unpack("!Q", self._recv_exact(8))[0]
            data = self._recv_exact(length)
            if (head[0] & 0x0F) == 1:
                print("[%.3f] <- %s" % (time.time(), data.decode(errors="replace")[:160]))

    def _recv_exact(self, n):
        buf = b""
        while len(buf) < n:
            chunk = self.sock.recv(n - len(buf))
            if not chunk:
                raise EOFError
            buf += chunk
        return buf


def oracle_messages(step_commands):
    out = []
    for command in step_commands:
        kind = command[0]
        if kind == "button":
            out.append(("%d|%d" % (command[1], 255 if command[2] else 0), 0.15))
        elif kind == "slider":
            out.append(("%d|%d" % (command[1], command[2]), 0.15))
        elif kind == "ch":
            out.append(("CH|%d|%d" % (command[1] + 1, command[2]), 0.15))
        elif kind == "ch_reset":
            out.append(("QLC+API|sdResetChannel|%d" % (command[1] + 1), 0.15))
        elif kind == "ch_reset_universe":
            out.append(("QLC+API|sdResetUniverse|1", 0.15))
        elif kind == "gm":
            out.append(("GM_VALUE|%d" % command[1], 0.15))
        elif kind == "function":
            out.append(("QLC+API|setFunctionStatus|%d|%d" % (command[1], 1 if command[2] else 0), 0.15))
        elif kind == "mode":
            out.append(("QLC+CMD|opMode", 0.15))
    return out


def rust_messages(step_commands, mode):
    out = []
    for command in step_commands:
        kind = command[0]
        if kind == "button":
            out.append((json.dumps({"cmd": "widget.press" if command[2] else "widget.release", "id": command[1]}), 0.15 if command[2] else 0.05))
        elif kind == "slider":
            out.append((json.dumps({"cmd": "widget.set_value", "id": command[1], "value": command[2]}), 0.15))
        elif kind == "ch":
            out.append((json.dumps({"cmd": "simpledesk.set_channel", "universe": command[1] // 512, "channel": command[1] % 512, "value": command[2]}), 0.15))
        elif kind == "ch_reset":
            out.append((json.dumps({"cmd": "simpledesk.reset", "universe": command[1] // 512, "channel": command[1] % 512}), 0.15))
        elif kind == "ch_reset_universe":
            out.append((json.dumps({"cmd": "simpledesk.reset", "universe": 0}), 0.15))
        elif kind == "gm":
            out.append((json.dumps({"cmd": "grandmaster.set", "value": command[1]}), 0.15))
        elif kind == "function":
            out.append((json.dumps({"cmd": "function.set_status", "id": command[1], "status": "running" if command[2] else "stopped"}), 0.15))
        elif kind == "mode":
            out.append((json.dumps({"cmd": "engine.set", "mode": "design" if mode == "design" else "operate"}), 0.15))
    return out


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("flavor", choices=["oracle", "rust"])
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=9999)
    parser.add_argument("--token", default="")
    parser.add_argument("--wait-before", type=float, default=0.0)
    parser.add_argument("--out", required=True)
    parser.add_argument("--path", default="")
    args = parser.parse_args()

    time.sleep(args.wait_before)
    path = args.path or ("/qlcplusWS" if args.flavor == "oracle" else "/")
    ws = WS(args.host, args.port, path)
    if args.flavor == "rust":
        ws.send(json.dumps({"cmd": "hello", "token": args.token, "protocol": 1}))
        ws.drain(0.5)
        ws.send(json.dumps({"cmd": "query.state"}))
        ws.drain(0.3)

    steps = []
    mode = "operate" if args.flavor == "oracle" else "design"
    for name, hold, commands in STEPS:
        # O modo corrente acompanha os passos de modo.
        for command in commands:
            if command[0] == "mode":
                mode = command[1]
        messages = oracle_messages(commands) if args.flavor == "oracle" else rust_messages(commands, mode)
        start = time.time()
        for text, pause in messages:
            ws.send(text)
            ws.drain(pause)
        # O hold termina com um drain do resto (o checkpoint é o fim).
        remaining = hold - (time.time() - start)
        if remaining > 0:
            ws.drain(min(remaining, 1.0))
            time.sleep(max(0.0, remaining - 1.0))
        end = time.time()
        steps.append({"name": name, "start": start, "end": end})
        print("[%.3f] passo %-45s fim" % (end, name))

    with open(args.out, "w") as handle:
        json.dump(steps, handle, indent=1)
    print("checkpoints:", args.out)


if __name__ == "__main__":
    main()
