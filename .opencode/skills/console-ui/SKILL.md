---
name: console-ui
description: Fatiar uma tela do redesenho do console (SHOW/SETUP + programmer) em Tailwind v4, seguindo a referência de design e o tracker local. Use ao mexer em ui/src/console ou ui/src/setup.
---

# console-ui

## Quando usar

Trabalho na UI do console (redesenho): SHOW/SETUP, pools, grade, bancadas, programmer, patch, modais.

> Validade: revisar quando o esforço `.scratch/console-redesign` fechar (o mapa e as decisões ficam obsoletos).

## Fluxo

1. **Issue primeiro** — a fatia vira `.scratch/console-redesign/issues/NN-<slug>.md` (`Type:`/`Status:`/`Blocked by:` no topo; convenções em `docs/agents/issue-tracker.md`). Destino e decisões fechadas em `.scratch/console-redesign/map.md`.
2. **Componente** — em `ui/src/console/` ou `ui/src/setup/`, por área (`pools/`, `grid/`, `bank/`, `drawer/`, `modals/`, `patch/`, `tech/`, `menus/`).
3. **Estilo** — Tailwind v4. Tokens do design em `@theme` (`ui/src/styles.css`), extraídos do design (fonte em `docs/design.md`; papéis em `.scratch/console-redesign/research/01-referencia.md`). **Sem CSS por classe novo.**
4. **Copy** — pt-BR exatamente como no design (exceções registradas no mapa).
5. **Teste** — vitest (`*.test.tsx` na área). Compare tela a tela com os renders da referência (sem pixel-diff).
6. **Fora de escopo** — vira TODO desabilitado na UI (não some com o buraco).

## Drag-and-drop (armadilhas)

Duas coisas quebram o DnD nativo do console — as duas já morderam:

1. **O Tauri engole o DnD HTML5.** O handler de drag-drop do Tauri (arquivos do
   SO) substitui o do WKWebView/WebView2 e o `dragstart` interno nunca chega ao
   conteúdo. A janela nasce com `.disable_drag_drop_handler()` em
   `apps/desktop/src/main.rs`; não remova sem trocar o DnD por outra coisa (o app
   não usa drop de arquivos — a Library usa o seletor nativo).
2. **A caixa de seleção da grade rouba o gesto.** O `PlaybackGrid` arma a caixa
   no `pointerdown`; num gesto que começa numa célula arrastável o
   `pointermove` chamava `preventDefault` + `setPointerCapture`, o que suprime o
   `mousemove` que inicia o drag no Chrome. `startBox` marca `dragSource` e o
   `onPointerMove` não cancela/captura nesse caso; o grid também cancela a caixa
   no `dragstart`. Não remova esses guards ao mexer na seleção em lote.

Regra: fonte de arraste = `<button draggable>` (o `draggable` basta: o WebKit
converte para `-webkit-user-drag: element`); alvo = `onDragOver` com
`preventDefault` quando o MIME bate + `onDrop`. Valide no app real
(no app), não só no `vite dev`.

## Regras

- Semântica do console (pools/programmer/blind) não existe no C++ → testes próprios + comparação visual (sem oráculo).
- Fontes empacotadas offline (Inter/JetBrains Mono em `ui/public/fonts`).
- Não reintroduza telas clássicas no nav (destino = issue 22).
- **Menu de contexto** — renderer da lib local `@openlights/context-menu` (`ui/packages/context-menu/`, import por alias); cada menu é um `<Área>Menu.tsx` em `ui/src/console/menus/` (`CellMenu.tsx` é a referência) e a tela só chama `useContextMenu` no gatilho — nada de markup de menu inline (issues 28/29).

## Verificação

- `npm --prefix ui test`.
- `npx --prefix ui tauri dev` (da raiz do repo) para o visual.
