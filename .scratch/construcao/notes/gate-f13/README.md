# Gate da F1.3c — RGBMatrix + Collection (a sine por cima da cena)

> 2026-11-16 · harness: `apps/conformance` + `run` do `openlights-cli` + a captura da PoC (`research/02-poc/capture.py`).

## Cenário

`oracle-sine.qxw` = `Legacy.qxw` derivado (script Python, ver o histórico do commit):

1. `<Engine Autostart="30">`;
2. Collection `[Scene 5 "MiniLED ON" (fader 1º), RGBMatrix 4 "Sine"]`;
3. patch de saída da Universe 0 → `127.0.0.1` + `transmitMode="Full"` (mesma receita do gate-f0).

A matriz sozinha **não pinta nada** (`Subtractive` contra `preGM = 0`, f13b §7.2) — a wave só é
visível por cima da cena que acende os 8 dimmers (fixtures 0..6 e 9, endereços 0,16,…,112).

## Script = estado externo (achado)

O `.qxw` referencia o `sine.lua` **pelo nome** (`Onda Sine Continua`). A cópia **instalada** em
`~/Library/Application Support/QLC+/RGBScripts/sine.lua` era uma versão **antiga** do script
(sem `resolution`, `x-1`, `sin(gp - lp)`, sem o resscale min/max) — e é essa que o oráculo carrega.
O copy do repo (`packages/engine/testdata/sine.lua` = `qlcplus-LEGACY/resources/rgbscripts/sine.lua`)
é a versão nova. O gate **pina a cópia usada** em `scripts/sine.lua` (= a instalada) e roda o Rust
com `--scripts scripts`; os dois engines, então, usam o mesmo arquivo. **RGBScripts são estado
externo, como os `.qxf`.**

## Artefatos e comandos

```bash
# Derivação do .qxw: Autostart=30 + Collection + patch (o commit tem o script)
python3 derive.py   # (ver oracle-sine.qxw no repo)

# Oráculo (2× — o ruído do próprio oráculo é o baseline do veredito)
python3 ../../../web-version/research/02-poc/capture.py --seconds 10 --out cpp-sine.csv &
QT_QPA_PLATFORM=offscreen ~/www/qlcplus-LEGACY/build/main/qlcplus -n -m -o "$PWD/oracle-sine.qxw" -p
# (repetir para cpp-sine2.csv)

# Rust
cargo run -q -p openlights-cli -- run --project oracle-sine.qxw \
  --fixtures ../../../../packages/engine/testdata --scripts scripts \
  --ticks 250 --mode Full --capture rust-sine.csv

# Veredito (janela comum de 250 frames, baseline de ruído)
python3 run-gate.py
```

## Veredito: **PASSOU**

| Comparação | frames | delta máx | divergências |
|---|---|---|---|
| Rust × oráculo | 250 | 9 | **0** |
| oráculo × oráculo (ruído) | 250 | 9 | 1 |

Critério do gate (`run-gate.py`): o delta máximo e a contagem do engine ≤ os do ruído **e** toda
divergência do engine tem ruído equivalente no mesmo canal em frame ±2. O engine fica com **zero**
divergências sob o contrato refinado — o delta máximo de 9 LSB é jitter do oráculo nas rampas
(coberto pela tolerância); o próprio oráculo tem 1 divergência contra si mesmo (crista da onda).

## Por que o oráculo não bate contra si mesmo

O `elapsedMs` do tick de **universo** é medido (f04 §6.2: 19–25 ms), não nominal. A matriz retargeta
cada canal com `fadeTime = 20 ms` a cada tick do MasterTimer; quando o tick do universo mede < 20 ms,
o `nextStep` **não** fica `ready` e o fader interpola entre o corrente e o alvo — 1–4 LSB nas
cristas/vales (onde o degrau é grande e a tolerância do contrato, baseada na inclinação local, fica
pequena). O engine Rust usa **20 ms nominal determinístico** (f13b §1: a fase é por índice de tick);
o replay do dt medido é explicitamente fora do contrato. Com o contrato refinado, o engine fica em
0 divergências e o próprio oráculo em 1 contra si mesmo.

## Contrato do comparador refinado (com os dados)

1. **Platô** passou a exigir constância numa janela de **±3 frames** (um valor que repete 2–3 frames
   num sinal em movimento — o topo da senoide — não é platô; exigia exatidão e divergia).
2. A inclinação para a tolerância de rampa é o **maior** dos deltas de **1 frame** (cada um sobre o
   seu dt) — num ponto de virada (crista/vale) a diferença de 2 frames subestima o movimento.
   Em rampa monotônica o valor é o mesmo do contrato anterior (o gate-f0 não muda: re-rodado,
   fade 452×151 = delta 4 / 0 divergências, igual ao README do gate-f0).
3. **Chegada de rampa** exige que o alvo **permaneça** na janela à frente (a crista chega e já vai
   embora; a chegada real de um fade fica).

## Primeiros testes (tick 1 = `247,246,247,250,254,255,254,250`)

O produto dos dois primeiros ticks está em `teste unitário` (`sine_over_scene_tick_one_matches_the_gate_vector`)
e no `rust-sine.csv`; o oráculo publicado aqui bate byte a byte nos frames de rampa lenta.

## Notas

- O `rgbmatrix.rs` foi portado de `notes/f13b-semantica-rgbmatrix.md`; o vetor de cor do §8 V3 tinha
  o número errado (`4294901760` é vermelho, não ciano — corrigido no spec).
- `<ChannelGroupsVal>` de cena **não** escreve DMX (metadado do editor; `scene.cpp:827-861`) — o
  `scene.rs` foi corrigido (antes expandia o grupo, o que zeraria o dimmer da Scene 5).
- Cenários extras do corpus (f13b §7.3) ainda sem gate: ID 8 (`White`, `Normal`), ID 15 (`SingleShot`).
  Cobertos por teste unitário da coleção/`SingleShot`; gate dedicado fica quando doer (F2/F1.7).
