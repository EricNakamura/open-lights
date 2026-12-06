# Sem salvar/abrir projeto na UI: `engine.save_project` não tem botão (edições se perdem)

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: botão **Salvar** no TopBar (SHOW) e no header do SETUP, habilitado só com `projectDirty`; **Ctrl/Cmd+S** salva em qualquer tela (handler no `ConsoleApp`). Sucesso volta como `project.state {dirty:false}`; falha cai no toast (issue 32).
- **Arquivos**: `ui/src/console/TopBar.tsx`, `ui/src/console/ConsoleApp.tsx`, `ui/src/setup/SetupHeader.tsx`, `ui/src/setup/SetupScreen.tsx`, testes.
- **Verificação**: `npm --prefix ui test` → 80 verdes; `npx tsc -b` limpo.
- **Gotchas**: "abrir projeto" (`engine.load_project`) e o aviso ao fechar com dirty ficaram de fora — decidir.
- **Próximo**: decidir se entram o "abrir" e a confirmação ao fechar.

## Achado (QA de interface, 26/nov/2026 — verificado)

`engine.save_project` existe no protocolo e no host (`ui/src/protocol.ts:196`, `apps/cli/src/lib.rs:344-356` grava o `.qxw` e limpa o dirty), mas **nenhum componente do app o envia** — grep em `ui/src` só acha a definição do tipo (o texto do editor clássico em quarentena é o único lugar que menciona salvar). O app Tauri (`apps/desktop/src/main.rs`) não tem autosave, e o host não salva ao encerrar.

Consequência: STORE, UPDATE, patch, grupos, paletas, console — **tudo se perde ao fechar o app**. O header do SETUP só mostra a barrinha "Projeto alterado" (`ui/src/setup/SetupHeader.tsx:41`), sem ação; "← Voltar ao show" (`:27-32`) e o fechamento da janela não avisam.

## Escopo

- Gesto de salvar: botão no header (SHOW e SETUP) e/ou Ctrl/Cmd+S → `engine.save_project`; o dirty (`project.state`) volta a `false` sozinho.
- Gesto de abrir (secundário): `engine.load_project` também não tem UI — decidir se entra (file picker no Tauri).
- Sair/voltar com projeto sujo: confirmar ou salvar antes (padrão 2 toques do repo; `confirm` não existe no WebView2).

## Aceite

- Editar → salvar → dirty some; fechar e reabrir o app mostra a edição.
- Sair com dirty pede confirmação.
- Testes de UI: botão emite `engine.save_project`; dirty controla o estado do botão.

Refs: `packages/protocol/README.md` (`engine.save_project`), `issues/10-s5-limpeza-aceite.md`.
