#!/usr/bin/env python3
"""Deriva os cenários do gate da F3 a partir do corpus (Legacy.qxw).

Três cenários (as funções novas entram com IDs 21..24 e o Autostart aponta para
o chaser):

- `cenario-time.qxw`: chaser Loop, tempos em ms (PerStep: 100/400/100,
  0/500/200, 200/300/0);
- `cenario-beats.qxw`: `<Tempo>Beats</Tempo>` + `<BeatGenerator Internal BPM=150>`
  (a batida = 400 ms = 20 ticks), hold em milésimos de batida (2000/1000/1500);
- `cenario-pingpong.qxw`: RunOrder PingPong, Direction Backward.
"""
import sys
from pathlib import Path

CORPUS = Path(__file__).parent.parent.parent.parent.parent / "packages/engine/testdata/Legacy.qxw"
HERE = Path(__file__).parent
OUT = HERE / "cenarios"
OUT.mkdir(exist_ok=True)


def scenes():
    # A: dimmers 10..80 + vermelho i*30; B: dimmers 200 + vermelho 255;
    # C: dimmers 0..3 em 255 (os outros apagam).
    values_a = "".join(
        f'<FixtureVal ID="{i}">0,{(i + 1) * 10},2,{i * 30}</FixtureVal>' for i in range(8)
    )
    values_b = "".join(f'<FixtureVal ID="{i}">0,200,2,255</FixtureVal>' for i in range(8))
    values_c = "".join(f'<FixtureVal ID="{i}">0,255,2,0</FixtureVal>' for i in range(4))
    return (
        f'<Function ID="21" Type="Scene" Name="F3 A"><Speed FadeIn="0" FadeOut="0" Duration="0"/>{values_a}</Function>'
        f'<Function ID="22" Type="Scene" Name="F3 B"><Speed FadeIn="0" FadeOut="0" Duration="0"/>{values_b}</Function>'
        f'<Function ID="23" Type="Scene" Name="F3 C"><Speed FadeIn="0" FadeOut="0" Duration="0"/>{values_c}</Function>'
    )


def steps(speeds):
    return "".join(
        f'<Step Number="{number}" FadeIn="{fade_in}" Hold="{hold}" FadeOut="{fade_out}">{fid}</Step>'
        for number, (fid, fade_in, hold, fade_out) in enumerate(speeds)
    )


def chaser(tempo, run_order, direction, speeds, common_duration):
    return (
        '<Function ID="24" Type="Chaser" Name="F3 Chaser">'
        f"<Tempo>{tempo}</Tempo>"
        f'<Speed FadeIn="0" FadeOut="0" Duration="{common_duration}"/>'
        f"<Direction>{direction}</Direction>"
        f"<RunOrder>{run_order}</RunOrder>"
        '<SpeedModes FadeIn="PerStep" FadeOut="PerStep" Duration="PerStep"/>'
        f"{steps(speeds)}"
        "</Function>"
    )


def build(name, tempo, run_order, direction, speeds, common_duration, beat_generator=None):
    src = CORPUS.read_text()
    src = src.replace("<Engine>", '<Engine Autostart="24">', 1)
    if beat_generator is not None:
        src = src.replace(
            '<BeatGenerator BeatType="Disabled" BPM="0"/>',
            f'<BeatGenerator BeatType="Internal" BPM="{beat_generator}"/>',
            1,
        )
    body = scenes() + chaser(tempo, run_order, direction, speeds, common_duration)
    assert "</Engine>" in src
    src = src.replace("</Engine>", body + "</Engine>", 1)
    patch = '<Output Plugin="ArtNet" Name="192.168.0.101" UID="" Line="2"/>'
    new_patch = (
        '<Output Plugin="ArtNet" Name="OpenLights harness" UID="" Line="0">\n'
        '     <PluginParameters outputIP="127.0.0.1" outputUni="0" transmitMode="Full"/>\n'
        "    </Output>"
    )
    assert patch in src
    src = src.replace(patch, new_patch, 1)
    path = OUT / f"cenario-{name}.qxw"
    path.write_text(src)
    print("cenário:", path)


build(
    "time",
    "Time",
    "Loop",
    "Forward",
    [(21, 100, 400, 100), (22, 0, 500, 200), (23, 200, 300, 0)],
    1000,
)
build(
    "beats",
    "Beats",
    "Loop",
    "Forward",
    # Sem fades neste cenário: o alvo é a grade de batidas (fades longos com o
    # quirk de milésimos-de-batida-vira-ms somam ruído de sub-tick e saíram do
    # gate; os fades são o alvo do cenário `time`).
    [(21, 0, 2000, 0), (22, 0, 1000, 0), (23, 0, 1500, 0)],
    4000,  # comum em milésimos de batida (não usado: PerStep)
    150,
)
build(
    "pingpong",
    "Time",
    "PingPong",
    "Backward",
    [(21, 0, 300, 0), (22, 0, 500, 0), (23, 0, 400, 0)],
    1000,
)
