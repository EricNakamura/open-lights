#!/usr/bin/env python3
"""Deriva `oracle-f1.qxw`: corpus real + patch de saída Art-Net para o harness
(127.0.0.1, Full). Sem autostart — o roteiro interativo dirige tudo.
"""
from pathlib import Path

HERE = Path(__file__).parent
CORPUS = HERE.parent.parent.parent.parent / "packages/engine/testdata/Legacy.qxw"

src = CORPUS.read_text()
old_patch = '<Output Plugin="ArtNet" Name="192.168.0.101" UID="" Line="2"/>'
new_patch = (
    '<Output Plugin="ArtNet" Name="OpenLights harness" UID="" Line="0">\n'
    '     <PluginParameters outputIP="127.0.0.1" outputUni="0" transmitMode="Full"/>\n'
    "    </Output>"
)
assert old_patch in src
src = src.replace(old_patch, new_patch, 1)
(HERE / "oracle-f1.qxw").write_text(src)
print("oracle-f1.qxw derivado")
