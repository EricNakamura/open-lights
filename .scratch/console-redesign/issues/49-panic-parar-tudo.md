# Panic (parar tudo) sem entrada na UI

Type: implement
Status: done (29/nov/2026)
Blocked by: —

## Relatório — 29/nov/2026

- **Mudou**: botão **PANIC** no TopBar (ao lado do BLACKOUT, borda vermelha) com confirmação em 2 toques inline ("Parar tudo? · Parar · ✕" — o padrão do apagar da célula, sem `confirm` do WebView2); confirmar emite `engine.stop_all`.
- **Arquivos**: `ui/src/console/TopBar.tsx`, `ui/src/console/console.test.tsx` (2 testes).
- **Verificação**: `npm --prefix ui test` → 83 verdes (2 novos); `npx tsc -b` → limpo.
- **Gotchas**: `fade_and_stop_all` (segurar = fade) ficou de fora — ninguém pediu; entra como follow-up se o Eric quiser. O retorno visual das células para "parada" já vem dos `function.state` do broadcast; erros seguem no `ErrorToast` (issue 32).
- **Próximo**: nil — fechada. Verificação visual no app real segue acumulada.

## Contexto

`engine.stop_all` existe no protocolo e no host, mas só o app legado em quarentena tinha o botão (`ui/src/legacy/LegacyApp.tsx:77`); o console novo não tem nenhum. `engine.fade_and_stop_all {ms}` está no protocolo do engine (`packages/protocol/README.md`) e **nem existe no `ui/src/protocol.ts`**.

Senso comum de mesa: operação ao vivo precisa de um "para tudo" (o BLACKOUT zera a saída, mas as funções continuam rodando — são coisas diferentes).

## Escopo

- Botão de panic no console (candidato: TopBar ao lado do BLACKOUT, vermelho, confirmação em 2 toques como as outras ações destrutivas — issue 40); emite `engine.stop_all`.
- Decidir se o `fade_and_stop_all` entra junto (ex.: segurar = fade) — e adicioná-lo ao `protocol.ts`.
- Feedback de sucesso/erro — issue 32.

## Aceite

- Panic para todas as funções rodando (as células voltam a "parada" via `function.state`); teste de UI emite `engine.stop_all`.

Refs: `packages/protocol/README.md` (`engine.stop_all`/`engine.fade_and_stop_all`), `issues/22-destino-telas-antigas.md`.
