#!/usr/bin/env python3
"""Deriva o cenário do gate da F2 a partir do arquivo **editado** pelo engine:
autostart aponta para a cena criada e o patch de saída vai para 127.0.0.1.
"""
import argparse
import json
from pathlib import Path

HERE = Path(__file__).parent

parser = argparse.ArgumentParser()
parser.add_argument("--project", required=True, help=".qxw editado pelo serve")
parser.add_argument("--edit-result", required=True, help="JSON do edit-driver")
parser.add_argument("--out", required=True)
args = parser.parse_args()

edit = json.loads(Path(args.edit_result).read_text())
src = Path(args.project).read_text()

old_engine = "<Engine>"
new_engine = f'<Engine Autostart="{edit["scene"]}">'
assert old_engine in src
src = src.replace(old_engine, new_engine, 1)

old_patch = '<Output Plugin="ArtNet" Name="192.168.0.101" UID="" Line="2"/>'
new_patch = (
    '<Output Plugin="ArtNet" Name="OpenLights harness" UID="" Line="0">\n'
    '     <PluginParameters outputIP="127.0.0.1" outputUni="0" transmitMode="Full"/>\n'
    "    </Output>"
)
assert old_patch in src
src = src.replace(old_patch, new_patch, 1)
Path(args.out).write_text(src)
print("cenário derivado:", args.out, "· autostart =", edit["scene"])
