---
name: protocolo
description: Adicionar ou alterar um comando/evento do protocolo UI↔engine (WebSocket+JSON). Use ao mexer no contrato do fio entre a UI e o engine.
---

# protocolo

## Quando usar

Qualquer mudança no contrato do fio entre a UI (React) e o engine (Rust): novo comando, novo evento, campo novo.

A fonte de verdade é `packages/protocol/src/schema.rs` (enums `Command`/`Event`); a referência humana completa é `packages/protocol/README.md`.

## Fluxo (nesta ordem)

1. **`packages/protocol/src/schema.rs`** — variante no enum `Command`/`Event` com `#[serde(rename = "grupo.acao")]`; ajuste `Command::name()` conforme o padrão local.
2. **`packages/protocol/src/dispatch.rs`** — braço em `apply_command_ctx` (match). Emita os eventos de estado; recuse com o closure `error`. Se for **edição**, devolva um `EditRequest` (o despachante não mexe no documento).
3. **`packages/protocol/README.md`** — documente o comando/evento. **Obrigatório**: o teste `readme_documents_every_command_and_event` falha se o nome do `rename` não aparecer como `` `nome` `` no README.
4. **`ui/src/protocol.ts`** — variante no union `Command`/`Event` (tipos espelhados).
5. **`ui/src/store.ts`** — braço no `switch (event.event)` do `reduce`.
6. **Testes** — inline em `dispatch.rs` (o primeiro evento é sempre o `ack`) + UI quando houver lógica no `reduce`.

## Regras

- Comandos aplicam na **borda do tick** (50 Hz); todo comando responde `ack {command, tick}` antes dos eventos.
- Observers (`is_read_only`) só passam comandos read-only; o resto recebe `error`.
- Nome no wire com ponto: `grupo.acao` (ex.: `group.set_master`).
- Comandos de runtime **não** gravam no `.qxw`; só edição grava.

## Verificação

- `cargo test -p openlights-protocol` (inclui o teste de completude do README).
- `npm --prefix ui test`.
