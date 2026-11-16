# F1.2 — Protocolo WS

Type: implement
Status: open
Blocked by: F1.1

## Escopo

Servidor WebSocket local (`127.0.0.1:9765` + token), schema de comandos/eventos espelhando o webaccess, 1 controle + observadores, comandos na borda do tick, `commands.jsonl` para replay. Ref.: `research/06-protocolo-ui-engine.md`.

## Notes

- **Fatia a (feita)**: `crates/protocol` — **schema** (`Command`/`Event` serde com nomes de wire em pontos: `widget.press`, `function.set_status`, `engine.fade_and_stop_all`, `widget.button` 0/127/255…), **despachante** (`apply_command` na borda do tick → `ack {tick}` + eventos de estado; erros tipados para widget/função inexistente, `paused` e ações Mult/Div/Reset fora do v1) e **`commands.jsonl`** (grava + `read_log` para replay). 6 testes.
- **Fatia b (pendente)**: transporte WebSocket (tungstenite em thread própria, token de sessão, `hello`/`welcome` com versão, 1 controle + observadores, broadcast dos eventos) + teste de integração com cliente real.
