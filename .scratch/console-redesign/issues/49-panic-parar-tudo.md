# Panic (parar tudo) sem entrada na UI

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

`engine.stop_all` existe no protocolo e no host, mas só o app legado em quarentena tinha o botão (`ui/src/legacy/LegacyApp.tsx:77`); o console novo não tem nenhum. `engine.fade_and_stop_all {ms}` está no protocolo do engine (`crates/protocol/README.md`) e **nem existe no `ui/src/protocol.ts`**.

Senso comum de mesa: operação ao vivo precisa de um "para tudo" (o BLACKOUT zera a saída, mas as funções continuam rodando — são coisas diferentes).

## Escopo

- Botão de panic no console (candidato: TopBar ao lado do BLACKOUT, vermelho, confirmação em 2 toques como as outras ações destrutivas — issue 40); emite `engine.stop_all`.
- Decidir se o `fade_and_stop_all` entra junto (ex.: segurar = fade) — e adicioná-lo ao `protocol.ts`.
- Feedback de sucesso/erro — issue 32.

## Aceite

- Panic para todas as funções rodando (as células voltam a "parada" via `function.state`); teste de UI emite `engine.stop_all`.

Refs: `crates/protocol/README.md` (`engine.stop_all`/`engine.fade_and_stop_all`), `issues/22-destino-telas-antigas.md`.
