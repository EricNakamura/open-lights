# STORE não desarma depois de gravar (e clique armado com programmer vazio liga a cena)

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: gravar (`programmer.store`/`dmxdump.to_scene`) chama `onStored` → o Shell desarma o STORE; com STORE armado o clique em célula ocupada **não** liga a função (grava só quando há programmer; senão no-op) — vale para qualquer kind.
- **Arquivos**: `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/ShowScreen.tsx`, `ui/src/console/show.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 80 verdes; `npx tsc -b` limpo.
- **Gotchas**: ir ao SETUP desmonta o Shell (armado/modo resetam ao voltar) — fora deste lote; assumido que só gravar desarma.
- **Próximo**: — (o item "sair do EDIT desarma" segue em aberto na issue, se quiser).

## Contexto

O critério da issue 07 ("STORE armado grava na célula e **desarma**") não foi entregue: `storeArmed` mora no `Shell` (`ui/src/console/Shell.tsx:24`) e só o botão do dock alterna (`ui/src/console/SideDock.tsx:32`) — nenhum caminho de gravação chama `setStoreArmed(false)` (o `PlaybackGrid` nem recebe o setter).

## Achados do QA (26/nov/2026)

1. **Não desarma**: depois de `programmer.store` / `dmxdump.to_scene` numa célula, o STORE continua aceso e a próxima célula clicada grava de novo em cima — o operador tem que desarmar na mão.
2. **Clique surpresa com programmer vazio**: com STORE armado e programmer sem valores, clicar numa célula **ocupada** cai no ramo de toggle e **liga/desliga a cena** (`ui/src/console/grid/PlaybackGrid.tsx:177-187`) — o chip do drawer diz "clique numa célula do console para gravar", então rodar a cena é inesperado (numa mesa, armado o clique grava ou é no-op). Vale para **qualquer kind**: o ramo de gravação só existe para `Scene` (`:161`), então célula de RGBMatrix/Chaser com STORE armado também liga/desliga em vez de gravar.
3. **Trocar de tela reseta o armado**: ir ao SETUP desmonta o `Shell` (`ui/src/console/ConsoleApp.tsx:18-26`) — voltar ao SHOW reseta o modo para LIVE e o STORE para desarmado, sem aviso. Decidir se é intencional (provavelmente não).
4. Decidir se sair do EDIT (ou LIVE↔EDIT) também desarma.

## Aceite

- Depois de qualquer gravação (célula vazia ou ocupada), o STORE desarma e o chip some.
- Com STORE armado e programmer vazio, clicar numa célula ocupada **não** liga a cena (grava dump, no-op com feedback ou recusa — decidir; feedback é a issue 32).
- Testes de UI: grava e desarma; o clique armado não emite `function.set_status`.

Refs: `issues/07-s2-show-edit-blind.md` (critérios), `issues/13-update-store-celula-ocupada.md`.
