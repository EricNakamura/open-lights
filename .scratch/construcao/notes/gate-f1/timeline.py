"""Roteiro interativo do gate da F1 (o mesmo nos dois engines).

Cada passo: (nome, hold_s, comandos). O `checkpoint` é tirado nos ~0,4 s finais
do hold (valores assentados). Comandos:

- ("button", id, on)          press/release (o mapa real está no corpus)
- ("slider", id, value)       set_value 0–255 (GlobalTransition = slider 10)
- ("ch", abs, value)          Simple Desk por endereço absoluto (0-based)
- ("ch_reset", abs)           solta um canal do Simple Desk
- ("ch_reset_universe",)      reset do universo do Simple Desk
- ("gm", value)               Grand Master
- ("function", id, on)        setFunctionStatus (a via do webaccess)
- ("mode", "design")          Design/Operate (QLC+CMD|opMode no oráculo)

Fora do roteiro (sem análogo no webaccess do oráculo): dial/presets do
SpeedDial, blackout, panic e páginas de frame — cobertos pelos vetores da F1.1
e pelo smoke da UI (`.scratch/construcao/notes/f14/`).
"""

STEPS = [
    # Botões reais: 1=Flash(f15), 2=Toggle(f5), 4=Flash(f7), 5=Toggle(f4),
    # 12=Toggle(f9), 13=Toggle(f2).
    ("toggle MiniLED ON (2)", 2.0, [("button", 2, True)]),
    ("flash White pulse (1)", 2.0, [("button", 1, True)]),
    ("release White pulse (1)", 2.0, [("button", 1, False)]),
    ("toggle Sine (5) — matriz Subtractive", 3.0, [("button", 5, True)]),
    ("slider GlobalTransition (10) = 51", 1.5, [("slider", 10, 51)]),
    ("toggle MiniLED AMBAR (12) com transição", 3.0, [("button", 12, True)]),
    ("flash MiniLED Strobe (4)", 2.0, [("button", 4, True)]),
    ("release MiniLED Strobe (4)", 1.5, [("button", 4, False)]),
    ("simple desk CH17 = 200", 2.0, [("ch", 16, 200)]),
    ("simple desk solta o CH17", 2.0, [("ch_reset", 16)]),
    ("GM = 128", 1.5, [("gm", 128)]),
    ("GM = 255", 1.5, [("gm", 255)]),
    ("stop das cenas por setFunctionStatus", 2.0, [("function", 5, False), ("function", 4, False), ("function", 9, False), ("function", 2, False)]),
    ("design: widgets mudos (13 fica parado)", 1.5, [("mode", "design"), ("button", 13, True)]),
    ("operate: 13 agora liga", 2.5, [("mode", "operate"), ("button", 13, True)]),
    ("slider GlobalTransition (10) = 0", 1.5, [("slider", 10, 0)]),
    ("reset do universo do simple desk", 2.0, [("ch_reset_universe",)]),
]
