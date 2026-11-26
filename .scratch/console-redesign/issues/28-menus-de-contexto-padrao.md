# Menus de contexto padronizados (react-contexify fora)

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: `react-contexify` fora de vez — dependência (`ui/package.json` + lock) e pacotes, `ui/src/ContextMenus/` (4 arquivos), o uso na VC clássica (quarentena) e o bloco `.contexify` do `styles.css`. Padrão novo: `ui/src/console/menus/ContextMenu.tsx` (renderer único: clamp na janela, backdrop, Escape, tokens/roles) + `CellMenu.tsx` (menu da célula) — `PlaybackGrid` só guarda `{ x, y, fn }` no `onContextMenu` e renderiza o menu.
- **Diretriz**: regra na skill `console-ui` — todo menu de contexto vive em `ui/src/console/menus/`, um arquivo por menu (`<Área>Menu.tsx`); markup nunca inline na tela.
- **Arquivos**: `ui/src/console/menus/{ContextMenu.tsx,CellMenu.tsx,menus.test.tsx}` (novos), `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/screens/VirtualConsole.tsx`, `ui/src/screens/VirtualConsole.test.tsx`, `ui/src/styles.css`, `ui/package.json`+lock, `.opencode/skills/console-ui/SKILL.md`.
- **Verificação**: `npm --prefix ui test` → 69 verdes (12 arquivos: -1 do menu legado, +2 do renderer); `npx tsc -b` limpo; `node docs/graph/generate.mjs` (ContextMenus fora, `console/menus/` dentro).
- **Próximo**: verificação visual no app real (comportamento do menu da célula inalterado; Escape agora fecha).

## Contexto

O `react-contexify` só é usado em `ui/src/ContextMenus/` — o menu da VC clássica, em quarentena desde a issue 22. O console novo construiu o menu da célula "à mão" dentro de `grid/PlaybackGrid.tsx`, e a leitura demora a achar onde o menu vive. Pedido do Eric: remover a lib de vez e padronizar os menus de contexto para o código ficar legível/modular.

## Escopo

- Deletar `ui/src/ContextMenus/` e os usos em `screens/VirtualConsole.tsx`/`VirtualConsole.test.tsx`; remover `react-contexify` do `package.json`/lock e o CSS `.contexify` do `styles.css`.
- Padrão: `ui/src/console/menus/` — `ContextMenu.tsx` (renderer único: clamp na janela, backdrop, Escape, tokens) + **um arquivo por menu** (`CellMenu.tsx` como referência). A tela só guarda `{ x, y, payload }` no `onContextMenu`; markup de menu nunca mora na tela.
- Regra na skill `console-ui` para o padrão valer nas próximas fatias.

## Decisões (assumidas)

- A VC clássica perde o menu de contexto (quase tudo era `disabled`); continua em quarentena, fora do app.
- Sem registry/provider global: menus seguem locais ao gatilho — o padrão é o lugar previsível (`console/menus/`) + renderer compartilhado.

## Comments

- 26/nov/2026: renderer extraído para a lib local `ui/packages/context-menu/` — ver issue 29.
