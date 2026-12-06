#!/usr/bin/env python3
"""Deriva o cenário do gate a partir do corpus (Legacy.qxw):

- `<Engine Autostart="30">` (a Collection abaixo);
- Collection 30 = [Scene 5 "MiniLED ON", RGBMatrix 4 "Sine"] (a ordem importa:
  o fader da cena fica primeiro na lista do universo);
- patch da Universe 0 → 127.0.0.1, Art-Net, `transmitMode="Full"`.

Uso: python3 derive.py  (de dentro de .scratch/construcao/notes/gate-f13/)
"""
from pathlib import Path

HERE = Path(__file__).parent
CORPUS = HERE.parent.parent.parent.parent / "packages/engine/testdata/Legacy.qxw"

src = CORPUS.read_text()
collection = """  <Function ID="30" Type="Collection" Name="Sine over ON">
   <Step Number="0">5</Step>
   <Step Number="1">4</Step>
  </Function>
"""
assert "</Engine>" in src and "<Engine>" in src
src = src.replace("</Engine>", collection + "</Engine>", 1)
src = src.replace("<Engine>", '<Engine Autostart="30">', 1)

old_patch = '<Output Plugin="ArtNet" Name="192.168.0.101" UID="" Line="2"/>'
new_patch = (
    '<Output Plugin="ArtNet" Name="OpenLights harness" UID="" Line="0">\n'
    '     <PluginParameters outputIP="127.0.0.1" outputUni="0" transmitMode="Full"/>\n'
    "    </Output>"
)
assert old_patch in src
src = src.replace(old_patch, new_patch, 1)

(HERE / "oracle-sine.qxw").write_text(src)
print("oracle-sine.qxw derivado")
