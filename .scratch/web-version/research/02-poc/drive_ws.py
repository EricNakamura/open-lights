#!/usr/bin/env python3
"""Drive the headless QLC+ 4 oracle over its WebSocket API (no patches).

Usage: python3 drive_ws.py --port 9999 --script 'wait 1.0; api setFunctionStatus 0 1; wait 2.0; api setFunctionStatus 0 0; wait 1.0; get 1 1 8'

Minimal RFC6455 client (stdlib only): text frames, masked client->server.
Prints every server message with a host timestamp so the harness can align
commands with captured Art-Net frames.
"""
import argparse
import base64
import os
import re
import socket
import struct
import time


class WS:
    def __init__(self, host, port):
        self.sock = socket.create_connection((host, port), timeout=5)
        key = base64.b64encode(os.urandom(16)).decode()
        req = ("GET /qlcplusWS HTTP/1.1\r\nHost: %s:%d\r\nUpgrade: websocket\r\n"
               "Connection: Upgrade\r\nSec-WebSocket-Key: %s\r\n"
               "Sec-WebSocket-Version: 13\r\n\r\n" % (host, port, key))
        self.sock.sendall(req.encode())
        buf = b""
        while b"\r\n\r\n" not in buf:
            buf += self.sock.recv(4096)
        assert b"101" in buf.split(b"\r\n")[0], buf[:200]
        print("[%.3f] ws open" % time.monotonic())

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
        print("[%.3f] -> %s" % (time.monotonic(), text))

    def recv_all(self, seconds):
        end = time.monotonic() + seconds
        self.sock.settimeout(0.2)
        while time.monotonic() < end:
            try:
                head = self.sock.recv(2)
            except socket.timeout:
                continue
            if len(head) < 2:
                return
            opcode = head[0] & 0x0F
            length = head[1] & 0x7F
            if length == 126:
                length = struct.unpack("!H", self._recv_exact(2))[0]
            elif length == 127:
                length = struct.unpack("!Q", self._recv_exact(8))[0]
            data = self._recv_exact(length)
            print("[%.3f] <- %s" % (time.monotonic(), data.decode(errors="replace")))

    def _recv_exact(self, n):
        buf = b""
        while len(buf) < n:
            chunk = self.sock.recv(n - len(buf))
            if not chunk:
                raise EOFError
            buf += chunk
        return buf


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--host", default="127.0.0.1")
    ap.add_argument("--port", type=int, default=9999)
    ap.add_argument("--wait-before", type=float, default=2.0)
    args = ap.parse_args()

    time.sleep(args.wait_before)
    ws = WS(args.host, args.port)
    ws.send("QLC+API|getFunctionsList")
    ws.recv_all(0.4)
    ws.send("QLC+API|getChannelsValues|1|1|8")
    ws.recv_all(0.4)
    ws.send("QLC+API|setFunctionStatus|0|1")     # start scene 0
    ws.recv_all(1.5)
    ws.send("QLC+API|getChannelsValues|1|1|8")
    ws.recv_all(0.4)
    ws.send("QLC+API|setFunctionStatus|0|0")     # stop scene 0
    ws.recv_all(1.0)
    ws.send("CH|1|77")                            # simple desk absolute channel 0 = 77
    ws.recv_all(1.0)
    ws.send("CH|1|0")
    ws.recv_all(0.6)


if __name__ == "__main__":
    main()
