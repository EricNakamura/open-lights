# F1.2 — Protocolo WS

Type: implement
Status: done
Blocked by: F1.1

## Escopo

Servidor WebSocket local (`127.0.0.1:9765` + token), schema de comandos/eventos espelhando o webaccess, 1 controle + observadores, comandos na borda do tick, `commands.jsonl` para replay. Ref.: `research/06-protocolo-ui-engine.md`.

## Notes

- **Fatia a (feita)**: `packages/protocol` — **schema** (`Command`/`Event` serde com nomes de wire em pontos: `widget.press`, `function.set_status`, `engine.fade_and_stop_all`, `widget.button` 0/127/255…), **despachante** (`apply_command` na borda do tick → `ack {tick}` + eventos de estado; erros tipados para widget/função inexistente, `paused` e ações Mult/Div/Reset fora do v1) e **`commands.jsonl`** (grava + `read_log` para replay). 6 testes.
- **Fatia b (feita)**: transporte WebSocket (`packages/protocol/src/server.rs` — tungstenite em thread por conexão, loopback, token no `hello`, `welcome {protocol, role}`, **1 controle + observadores** com `observer_read_only`, broadcast de eventos; comando desconhecido não derruba a conexão) + **`serve` no CLI** (loop real: drena comandos na borda do tick → `apply_command` → broadcast + `commands.jsonl` opcional; smoke com a porta aberta e o engine rodando). 2 testes de integração com cliente real.
- **Pendências** (para o app/F1.6): `engine.set {mode}` e `load/save_project` no schema; queries (`query.state/widgets/functions`); geração do token pelo app (aqui o CLI aceita `--token`, default `openlights-dev`).
