# 01 — Novo show pelo SETUP

Type: task
Status: done

> Superseded pelo #03: o Novo agora cria o show só em memória e o primeiro save escolhe o arquivo.

## Relatório — 29/nov/2026

- **Mudou**: comando `engine.new_project {path}` cria um `.qxw` vazio no formato do fork (4 universos, sem fixtures nem saídas; recusa sobrescrever) e adota no engine; botão **Novo** no header do SETUP abre o modal de caminho (default ao lado do show atual + aviso de alterações não salvas). `project.state` só muda o caminho quando o host adota — pedido que falha não deixa a UI no arquivo errado.
- **Arquivos**: `crates/engine/src/workspace.rs`, `crates/protocol/src/{schema,dispatch}.rs` + `README.md`, `crates/cli/src/lib.rs`, `ui/src/protocol.ts`, `ui/src/setup/{SetupHeader,SetupScreen}.tsx` + `setup.test.tsx`.
- **Verificação**: `cargo test --workspace` → engine 155, protocol 27, cli 20, artnet 32, conformance 10; `npm --prefix ui test` → 96; `npx tsc -b` limpo; smoke WS real → `project.state` dirty=false, `patch.list` [0,1,2,3], 0 fixtures; `openlights check` no arquivo novo → 4 universos.
- **Gotchas**: caminho digitado (o WebView não expõe diálogo nativo), como no Abrir; o Art-Net não é reconfigurado ao trocar de projeto (limitação pré-existente do Abrir); o estado do shell (`./openlights`) segue no projeto do launch — o show novo se abre pelo **Abrir** depois de reiniciar.
- **Próximo**: validar no app real (Novo → patchar fixtures → assistente de primeira abertura).

## Escopo

Botão **Novo** no header do SETUP: pede o caminho do `.qxw` e cria um show vazio no formato do fork (4 universos, sem fixtures nem saídas), já aberto no engine. Recusa sobrescrever arquivo existente.

## Fora de escopo

- Diálogo nativo de arquivo (o protocolo não abre diálogo; caminho digitado, como no Abrir).
- Reconfigurar o Art-Net ao trocar de projeto (limitação pré-existente do Abrir).
