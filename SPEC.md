# Open Lights — Spec de implementação

> Status: **planejamento completo** (2026-11-16) — arquitetura e spec fechadas; a construção começa pelo [plano de construção](docs/plano-de-construcao.md).
> **UI**: segue o redesenho do console (SHOW/SETUP + programmer) em [`.scratch/console-redesign/map.md`](.scratch/console-redesign/map.md) — a VC-canvas fica como tela clássica (issue 22).
> Mapa do esforço (7/7): [`.scratch/web-version/map.md`](.scratch/web-version/map.md) · Decisões: [`docs/adr/`](docs/adr/) · Vocabulário: [`GLOSSARY.md`](GLOSSARY.md).

## O que é

A versão web do fork LEGACY do QLC+ (Qt Widgets, 4.14.x): controle de iluminação ao vivo com **engine reescrito em Rust**, UI React em shell Tauri-like, rodando **local, na LAN do rig** (Art-Net), com **paridade verificada tick a tick** contra o fork C++ — o **oráculo de conformidade**. Ferramenta aberta (Apache 2.0), 1 operador por máquina, sem servidor central.

## Escopo da v1 — "rodar os cultos" (operar)

- **F0 (alicerce)**: engine 50 Hz (tempo/fades/HTP-LTP/GM/blackout) + universos (1–2, Art-Net broadcast+unicast com autoconfig Easy Art-Net) + patch mínimo (sobreposição incluída) + `.qxw`/`.qxf` round-trip semântico + harness de conformidade.
- **F1 em operação**: Scene (fades do fork) + VC operável (Frame/SoloFrame, Button, Slider Level/Playback/Submaster/GlobalTransition, SpeedDial com `Factor`, Label, GM, páginas, atalhos, monitor/flash) + blackout/panic.
- **RGBMatrix em Lua rodando** (fase contínua 50 Hz + `SpeedMultiplier`); **Simple Desk básico**; **Monitor básico** (valores DMX); tela mínima do patch de saída Art-Net.

**Fora da v1**: editores, edição de VC, DMX dump, patch completo, EFX (futuro do Eric), Chaser/Cue List, Show, Script, áudio/vídeo, entradas externas, RDM, webaccess, i18n.

**Aceite da v1**: rodar **um culto real** com o `Legacy.qxw`, DMX idêntico ao fork no harness, com o fork de banco como fallback.

## Arquitetura (resumo — detalhe em [`research/05-arquitetura-engine-rust.md`](.scratch/web-version/research/05-arquitetura-engine-rust.md))

- **Filosofia**: porte estrutural do núcleo semântico (ADR-0004); Rust idiomático nas bordas; divergências só na direção segura e com aviso.
- **Workspace**: `packages/{engine, artnet}` + `apps/{cli, desktop}` + `ui/` (React+Vite) + `resources/` (dados do fork) + `apps/conformance`.
- **Tempo**: o engine não conhece relógio — recebe `Tick {index, period_ms, frame_dt_ms, beat}`; driver real (deadline absoluto + re-base, sem rajada; Windows 10 1803+ com timers de alta resolução) e driver virtual (dt fixo ou replay do CSV do oráculo).
- **`.qxw`/`.qxf`**: round-trip semântico R1–R5 (R5: conteúdo legível-mas-não-modelado volta como XML opaco); ids preservados; catálogo de presets portado verbatim; resolução usuário→sistema→pasta do projeto; scripts por nome declarado.
- **Funções v1**: Scene (CrossFade/preGMValue, fade mínimo de 1 tick, transição global) + RGBMatrix (fase contínua, `SpeedMultiplier`); as demais ficam opacas até suas fases.
- **Saída**: universos pós-GM → módulo Art-Net (ArtDmx + ArtPoll/ArtPollReply; modos `Standard`/`Full`/`Partial`; autoconfig casando **por universo** com aviso; interface por `Name`→`Line` com aviso).
- **Lua**: `mlua` + LuaJIT vendored; build HRT no macOS com fallback automático `jit.off()`; **sandbox + watchdog** (divergência deliberada).
- **App**: processo único Tauri; engine em thread dedicada; App Nap neutralizado no macOS.

## Protocolo UI ↔ engine (resumo — detalhe em [`research/06-protocolo-ui-engine.md`](.scratch/web-version/research/06-protocolo-ui-engine.md))

- WebSocket local `127.0.0.1:9765` + token de sessão; JSON; handshake `hello`/`welcome` com versão.
- Comandos aplicados na **borda do tick** (`ack {applied_tick}`); eventos coalescidos (UI ~20 Hz; canais ~25 Hz).
- Vocabulário espelhando o webaccess (funções, widgets, GM, Simple Desk, engine); **1 controle + observadores em leitura**.
- `commands.jsonl` para replay tick-exato no harness; o runner headless expõe o mesmo servidor (sem caminho privilegiado).

## Verificação (o harness — ADR-0002)

- **Oráculo**: fork C++ headless (offscreen) com captura Art-Net unicast em `127.0.0.1:6454`; `Sequence` = índice de frame; self-test contra frame perdido (PoC em `research/02-poc/`).
- **Contrato de diff**: platôs byte-exatos por índice de frame (constância em ±3 frames) e **chegada de rampa** (o valor-alvo no mesmo índice, com permanência); início/meio de rampa com tolerância `max(1, ceil(LSB/ms × 15 ms))` (inclinação = maior delta de 1 frame — ponto de virada da onda; calibrado nos gates: o fork mede até 4 LSB num fade de 1 s); taxa/jitter é métrica de soak, não gate. Cenário com sinal contínuo (matriz): baseline de **ruído do próprio oráculo** (duas capturas) — o gate passa se as divergências do engine estiverem contidas nele.
- **Gates por fase/feature**: F0 = `oracle-static`/`oracle-fade` + corpus real; F1 = `Legacy.qxw` inteiro em operação. Golden de datagrama cru no harness.
- **Sem oráculo no Windows**: paridade no macOS/CI; Windows valida relógio (soak) e smoke.

## Decisões fixadas

| # | Decisão | Onde |
|---|---|---|
| 1 | App local por local, engine na rede do rig; sem servidor central | ADR-0001 |
| 2 | Engine Rust reescrito; o fork C++ é o oráculo; faseamento estreito-e-fiel | ADR-0002 |
| 3 | Shell leve (Tauri-like) + UI React; piso ~2015 / Windows 10 + macOS | ADR-0003 |
| 4 | Porte estrutural do núcleo semântico | ADR-0004 |
| 5 | v1 = operar; v1.1 = programar; v2 = listas/movimento | ticket 04 |
| 6 | Scripts Lua: sandbox + watchdog; JIT com fallback | ticket 05 |
| 7 | Art-Net: autoconfig por universo com aviso | ticket 05 |
| 8 | Protocolo WS local; espelha o webaccess; 1 controle + observadores | ticket 06 |

## Riscos e pendências de construção

- Windows antigo real não testado — revalidar quando a máquina do piso aparecer (caminho crítico: timers de alta resolução).
- Build MSVC do `mlua`/LuaJIT não testado — spike no início da F0.
- **Ordem intra-tick do fork a provar no harness** — é o primeiro gate.
- Watchdog do LuaJIT vs JIT — plano B: aviso pós-frame.
- Validações empíricas do corpus (reabertura das matrizes Lua; `Adjust`→`Submaster`).
- Performance de RGBMatrix grande no piso (com JIT) não medida.

## Índice dos documentos

- Mapa do esforço: [`.scratch/web-version/map.md`](.scratch/web-version/map.md)
- Pesquisas: `research/01-inventario-de-features.md`, `02-oraculo-de-conformidade.md`, `03-corpus-qxw.md`, `05-tempo-50hz.md`, `05-luajit.md`, `05-artnet.md`
- Desenhos: `research/05-arquitetura-engine-rust.md`, `research/06-protocolo-ui-engine.md`
- Plano: [`docs/plano-de-construcao.md`](docs/plano-de-construcao.md)
