# Protocolo UI ↔ engine

> Ticket: [06-protocolo-ui-engine.md](../issues/06-protocolo-ui-engine.md) · Status: rascunho para confirmação · Data: 2026-11-16
>
> **Fontes**: research/05-arquitetura-engine-rust.md (§9), research/02-oraculo-de-conformidade.md + `02-poc/drive_ws.py` (primitivas que o harness já dirige no fork), recon do `webaccess` (upstream), corpus §2.3 (widgets da VC), ADR-0001/0003.

## 0. Objetivo e restrições

A UI (React, no webview do Tauri) fala com o engine (Rust, thread dedicada, mesmo processo) por um **protocolo local**. Decisões carimbadas: **WebSocket local**; **vocabulário espelhando o webaccess** (o que o oráculo já dirige); **1 sessão de controle + observadores em leitura**.

Restrições herdadas: widgets leem/injetam no engine **por tick** (05 §9); taxa da UI desacoplada do tick; 1 operador por máquina; modos Design/Operate portados; o harness replaya comandos; a UI remota futura (porta aberta pelo ADR-0001) usa **este mesmo protocolo** por outra interface — nada aqui é específico do Tauri.

## 1. Transporte

- **WebSocket em `127.0.0.1`** (só loopback na v1), porta padrão fixa (**9765**; configurável) — separada da 9999 do webaccess.
- **Token de sessão** gerado no start e entregue à UI pelo shell (env/argv): primeira mensagem `hello {token, protocol: 1}`; sem token → conexão rejeitada. Protege contra outros processos locais; não é auth de usuário.
- Mensagens **JSON** (serde), UTF-8, texto. `welcome {protocol, engine_version, project}` fecha o handshake; versão incompatível → erro claro.
- Sem TLS na v1 (loopback).

## 2. Modelo de execução (borda do tick)

- **Comandos entram numa fila e são aplicados na borda do tick** — nunca no meio de um tick. Cada comando aplicado ganha um `ack {cmd_id, applied_tick}`.
- Estado sai por **eventos coalescidos** (última escrita ganha); a thread do WebSocket nunca bloqueia a do engine.
- **Determinismo/replay**: em modo operação o engine grava `commands.jsonl` (comando + `tick`). O harness replaya o mesmo roteiro no engine Rust (tick-exato) e no fork C++ (via webaccess; latência medida de 2–4 frames → alinhamento por frames observados, o Rust é o relógio exato).
- O **runner headless** (`crates/cli`, do desenho 05) expõe **o mesmo servidor** — o harness conversa com o engine como a UI conversa, sem caminho privilegiado.

## 3. Vocabulário (espelha o webaccess)

**Comandos (UI → engine)** — equivalência webaccess em parênteses:

| Domínio | Mensagem | Semântica |
|---|---|---|
| Funções | `function.set_status {id, status: running\|stopped\|paused}` | (`setFunctionStatus`) |
| VC — widgets | `widget.set_value {id, value}` + `widget.press {id}` / `widget.release {id}` | (`<widgetID>\|val`) — press/release cobrem Flash; toggle é resolvido no engine como o fork |
| VC — frames | `frame.set_page {id, page}` | páginas de Frame/Multipage |
| Grand Master | `grandmaster.set {value}` (+ modos via `engine.set {grandmaster_mode}`) | (`GM_VALUE`) |
| Simple Desk | `simpledesk.set_channel {universe, channel, value}` · `simpledesk.reset {universe, channel?}` | (`CH\|…`) |
| Engine | `engine.set {mode: design\|operate}` · `engine.blackout {on}` · `engine.stop_all` (panic) · `engine.load_project {path}` · `engine.save_project` | (`QLC+CMD\|opMode`) |

**Consultas (UI → engine)**: `query.functions` (`getFunctionsList`), `query.channels {universe, from, count}` (`getChannelsValues`), `query.widgets`, `query.state`.

**Eventos (engine → UI)**: `welcome`, `ack`/`error {cmd_id, reason}`, `function.state {id, running}`, `widget.state {id, value, active}` (coalescido ~20 Hz), `channels.values {universe, from, values}` (stream do Monitor, ~25 Hz), `engine.state {mode, blackout, gm, grandmaster_mode}`, `project.changed` (sujo), `project.loaded`.

**Subscrições**: `subscribe {widgets: all|[...], channels: [...], ui_hz, channels_hz}` — defaults: widgets que a UI exibe + engine state a 20 Hz; canais só com a tela de Monitor aberta, a 25 Hz. Taxas calibráveis sem quebrar o contrato.

## 4. Semântica por widget da v1 (corpus §2.3)

- **Button**: `press`/`release` (Flash) e toggle resolvido no engine (estados Inactive/Monitoring/Active, ações Toggle/Flash/Blackout/StopAll — como o fork).
- **Slider**: `Level` (value 0–255 → canal; LowLimit/HighLimit), `Playback` (intensidade da função), `Submaster` (nível do grupo de canais), `GlobalTransition` (mesma fórmula do fork: `ms = value*5000/255`, zerado ao trocar de modo).
- **SpeedDial**: `widget.set_value` (valor absoluto) + multiplicadores de função (`FadeIn/FadeOut/Duration`, `Factor` dos presets) — comportamento do fork.
- **GrandMaster**: valor e modos (Channel/Value/Slider) via `engine.state`.
- **Frame/SoloFrame**: enable/disable e páginas; exclusividade do SoloFrame é do engine.
- **Label/Clock (v1 básico)**: sem valor (Clock entra com o resto da VC, fora da v1).

## 5. Taxas e latência

- Comando → aplicação: ≤1 tick (20 ms) + rede local; `ack` traz o tick aplicado.
- UI: eventos coalescidos a 20 Hz (default); Monitor a 25 Hz; nenhum gate de latência de UI (ferramenta local) — o gate do harness é o DMX por tick, e o log de comandos dá o tick exato.

## 6. Segurança

- Loopback + token de sessão; sem usuário/senha (single-user local).
- **Observadores**: conexões extras autenticam com o mesmo token, recebem estado/eventos e **têm comandos rejeitados** (`error: observer_read_only`) — reservado para conferência/preparação; nada de multi-controle (fora de escopo).
- `engine.load_project` aceita apenas caminhos locais escolhidos pelo shell (o protocolo não abre diálogo de arquivo).

## 7. Harness (ligação com o ADR-0002)

- Roteiros interativos do harness usam **este protocolo** (cliente WS) no engine Rust e o **webaccess** no C++; as primitivas da tabela §3 cobrem o que `drive_ws.py` já exercita (`setFunctionStatus`, `getChannelsValues`, `CH`, GM, valores de widget).
- Replay tick-exato no Rust (`commands.jsonl`); no C++, alinhamento por frames observados (contrato do ticket 02).
- Sem caminho privilegiado: o que a UI não consegue fazer, o harness também não.

## 8. Pendências (construção)

- Schema completo das mensagens (nomes/campos finais) — este doc fixa vocabulário e primitivas, não o schema byte a byte.
- Porta padrão definitiva e checagem de `Origin` do webview.
- Defaults de taxa a calibrar com a UI real; TLS/autenticação só quando a UI remota existir (decisão futura, ADR-0001).
