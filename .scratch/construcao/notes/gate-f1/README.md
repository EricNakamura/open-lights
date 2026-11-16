# Gate da F1 — `Legacy.qxw` inteiro em operação (roteiro interativo replayado)

> 2026-11-16 · harness: `openlights-conformance` + `run-gate.sh` (timeline + drivers + captura da PoC).
> Plano: *"Gate: `Legacy.qxw` inteiro em operação com DMX idêntico + roteiros interativos replayados."*

## Cenário

`oracle-f1.qxw` = corpus real + patch de saída Art-Net para `127.0.0.1` (sem
autostart). O **mesmo roteiro** (`timeline.py`, 17 passos) é aplicado nos dois
engines por WebSocket:

| Passo | Comandos |
|---|---|
| toggle MiniLED ON (2) | press de botão (Toggle → Scene 5) |
| flash/release White pulse (1) | press/release de Flash (RGBMatrix 15) |
| toggle Sine (5) | Toggle do RGBMatrix 4 (`Subtractive`, o caso do corpus) |
| slider GlobalTransition (10) = 51/0 | `widget.set_value` (fórmula `v*5000/255`) |
| toggle MiniLED AMBAR (12) | Toggle com transição global ativa (fade de 1 s) |
| flash/release MiniLED Strobe (4) | press/release de Flash (Scene 7) |
| simple desk CH17 = 200 + reset do canal/universo | `CH`/`sdResetChannel`/`sdResetUniverse` |
| GM = 128/255 | `GM_VALUE` |
| stop das cenas | `setFunctionStatus` (0) das cenas ligadas |
| design/operate | `QLC+CMD|opMode` (widgets mudos em Design) |

### Mesmo vocabulário nos dois lados

| Semântica | Oráculo (webaccess) | Rust (protocolo) |
|---|---|---|
| botão | `<id>|255` / `<id>|0` | `widget.press` / `widget.release` |
| slider | `<id>|<v>` | `widget.set_value {id, value}` |
| Simple Desk | `CH|addr+1|v`, `QLC+API|sdResetChannel/Niverse` | `simpledesk.set_channel/reset` |
| GM | `GM_VALUE|v` | `grandmaster.set {value}` |
| função | `QLC+API|setFunctionStatus|id|s` | `function.set_status {id, status}` |
| modo | `QLC+CMD|opMode` | `engine.set {mode}` |

## Comandos

```bash
./run-gate.sh
```

Faz: derive do cenário → **duas** rodadas do oráculo (`cpp-f1.csv`, `cpp-f1b.csv`
— a segunda é o baseline de ruído) → `serve` do Rust com a mesma saída Art-Net
(`rust-f1.csv`, script `sine.lua` pinado da cópia instalada) → `compare.py`.

## Veredito: **PASSOU**

| passo | divergências do ruído | divergências do engine |
|---|---|---|
| 16 dos 17 passos | 0–3 | **0** |
| release MiniLED Strobe (4) | 40 | 50 (todas contidas no ruído, canal e frame ±2) |

0 divergências não explicadas. Nas janelas byte-exatas o DMX coincide canalm a
canal (botões, dial de transição, blackout de cenas, Simple Desk, GM, Design).

## Metodologia (o que foi aprendido)

1. **Mesmo relógio entre captura e driver.** `time.monotonic()` reinicia por
   processo neste ambiente (verificado com Perl/Ruby/C: `CLOCK_MONOTONIC`
   devolve 0; `MONOTONIC_RAW`/`UPTIME_RAW` corretos) — a captura e os drivers
   passaram a gravar **`time.time_ns()`** (relógio de parede).
2. **Processos órfãos.** Um `qlcplus` sobrevivente seguia enviando ArtDmx no
   mesmo `6454`, intercalando sequências (dois contadores de `seq` no CSV). O
   `run-gate.sh` mata órfãos antes de cada rodada e a comparação valida que a
   captura tem **uma** família de sequência.
3. **Script pinado.** O oráculo carrega `sine.lua` da cópia **instalada**
   (`~/Library/Application Support/QLC+/RGBScripts/`), não a do repo — o
   `run-gate.sh` copia a instalada para `scripts/` e aponta o Rust para ela
   (mesma lição do gate-f13).
4. **Janela assentada + deslocamento de frames.** O webaccess aplica comandos
   com latência de 2–4 frames; a comparação alinha cada janela por
   deslocamento inteiro de frames (o "alinhamento por frames observados" do
   ticket 02) e recorta uma faixa **sem comando dentro** (0,25–0,7 s antes do
   próximo), onde o efeito já assentou.
5. **Ruído do oráculo como baseline.** O `elapsedMs` medido por tick de universo
   (19–25 ms) faz o fade do strobe divergir do próprio oráculo entre rodadas —
   o veredito exige que toda divergência do engine tenha uma equivalente do
   oráculo contra si mesmo (mesmo canal, frame ±2), como no gate-f13.

## Limitações declaradas

- Sem análogo no webaccess: dial/presets do SpeedDial, blackout e panic — cobertos pelos
  vetores da F1.1 e pelo smoke da UI (`notes/f14/smoke-serve.mjs`).
- O gate cobre **operação** (a v1); editores entram na F2.
- Sem exclusividade de SoloFrame no roteiro (o corpus não tem SoloFrame).
