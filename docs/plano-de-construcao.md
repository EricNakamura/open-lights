# Plano de construção

> Destilado do ticket 04 (corte e ordem), do inventário (01) e dos desenhos (05/06). Quando o esforço de construção começar, cada item vira um ticket em `.scratch/construcao/issues/NN-*.md` (mesmas convenções do tracker local). **O gate de cada fase é o harness** (ver `SPEC.md` §Verificação) — feature sem gate não fecha.

## F0 — Alicerce

**Gate**: `oracle-static`/`oracle-fade` idênticos tick a tick; corpus real carrega e salva (R1/R3); Art-Net no fio; soak de 50 Hz no macOS.

| # | Ticket | Escopo | Ref. |
|---|---|---|---|
| F0.1 | Workspace e esqueleto | crates `engine`/`artnet`/`cli`/`app`; CI mínimo (build + test) | 05 §2 |
| F0.2 | Relógio e tick | driver real (deadline + re-base) + driver virtual (dt fixo / replay do oráculo) | 05 §3 · 05-tempo |
| F0.3 | `.qxw`/`.qxf` | loader/saver v1 + R5 opaco; testes R1/R3; casos de canto do corpus | 03 §4 |
| F0.4 | Núcleo de funções e universos | faders, HTP/LTP, GM, blackout; Scene v1 (fades do fork) | 05 §5–6 |
| F0.5 | Art-Net | módulo nativo + autoconfig por universo + resolução `Name`→`Line` com aviso | 05 §6 · 05-artnet |
| F0.6 | Harness | comparador + replay + golden de datagrama; adaptar a PoC `02-poc` | 02 · 05 §10 |
| F0.7 | Runner headless | `cli`: carrega `.qxw`, roda N ticks, grava captura CSV | 05 §2 |

## F1 — Operar

**Gate**: `Legacy.qxw` inteiro em operação com DMX idêntico + roteiros interativos replayados.

| # | Ticket | Escopo | Ref. |
|---|---|---|---|
| F1.1 | VC no engine | modelo + operação (Button/Slider/SpeedDial/Frame/Label/GM), input sources | 03 §2.3 · 05 §5 |
| F1.2 | Protocolo WS | servidor + schema + comandos/eventos + observadores + `commands.jsonl` | 06 |
| F1.3 | RGBMatrix + Lua | `mlua`/LuaJIT vendored, HRT + fallback, sandbox + watchdog, fase contínua | 05 §8 · 05-luajit |
| F1.4 | UI React — VC | widgets operáveis, páginas, blackout/panic; Design/Operate | 06 §4 |
| F1.5 | UI React — Simple Desk e Monitor básicos | override por canal; valores DMX | 04 |
| F1.6 | Tauri shell | app + token + load/save + patch mínimo Art-Net + App Nap | 05 §9 |
| F1.7 | Aceite | culto real com o fork de banco; registro do resultado | 04 |

## F2 — Programar (v1.1)

Editores de Scene e RGBMatrix (com preview por fase), edição de VC, DMX dump, patch completo (overhaul F3 do inventário). Gate por editor no harness quando aplicável (dump/edição via round-trip + DMX).

## F3 — Listas e movimento (v2)

Chaser/Cue List/Collection + Simple Desk completo (F2 do inventário); EFX + XY Pad (F5). Gate: chaser/cue list com fades e batidas; EFX por N ticks idêntico.

## F4 — Por demanda

Monitor 2D completo (F4), Shows (F7), Script/áudio (F8), entradas externas e demais plugins + i18n (F9), empacotamento e distribuição para outros técnicos.

## Regras do esforço de construção

- **Gate por fase** (acima); nada de adiantar feature fora da fase (estreito-e-fiel, ADR-0002).
- Divergências do fork só na direção segura, com aviso, registradas no código e na spec.
- O fork C++ segue em produção; dogfood incremental (v1 = operar em paralelo, com o fork de banco).
- Riscos abertos da spec (`SPEC.md` §Riscos) são resolvidos dentro da fase onde doem primeiro — o spike MSVC do LuaJIT abre a F0.
