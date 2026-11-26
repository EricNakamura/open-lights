# Lib local de menu de contexto (@openlights/context-menu)

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: o renderer da issue 28 virou a lib local `ui/packages/context-menu/` (fonte TS, sem build, peer `react`, Apache-2.0): `ContextMenu.tsx` + `useContextMenu.ts` + `index.ts`, README e testes. Consumo por **alias** (`ui/vite.config.ts` + `ui/tsconfig.json` paths) — sem dependência nova no lock.
- **Melhorias embutidas**: posição clampada **medida** (`getBoundingClientRect` + margem; antes chutes 200/80), listener de `keydown` montado uma vez com refs (sem re-inscrição), foco no primeiro item + ↑↓/Home/End/Escape + **foco devolvido ao gatilho** (com guardas), itens `disabled`, tema por CSS vars + `className`/`style`/`zIndex`, backdrop com `data-context-menu-backdrop` (testes/consumidores).
- **Memória**: listener único removido no unmount; sem timers/observers/globais; estado (com payload) liberado no close; ref do gatilho só para devolver foco. Documentado no README.
- **App**: `console/menus/CellMenu.tsx` só define itens/ações (usa a lib); `PlaybackGrid` usa `useContextMenu<FunctionInfo>()`; vars `--cm-*` mapeadas nos tokens do console em `styles.css`.
- **Arquivos**: `ui/packages/context-menu/**` (novo), `ui/vite.config.ts`, `ui/tsconfig.json`, `ui/src/styles.css`, `ui/src/console/menus/CellMenu.tsx`, `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/show.test.tsx`, `.opencode/skills/console-ui/SKILL.md`, `docs/graph/generate.mjs` + `PROJECT_GRAPH.md` (nó ui passa a listar `packages/`).
- **Verificação**: `npm --prefix ui test` → 72 verdes (12 arquivos); `npx tsc -b` limpo; grafo regenerado.
- **Próximo**: verificação visual no app real (posição/teclado novos). Publicar no npm: adicionar build `tsc` (hoje `exports` aponta pro fonte).

## Contexto

Depois da issue 28 (padrão em `console/menus/`), o Eric pediu uma lib reutilizável em outros projetos, customizável e sem vazamento de memória.

## Escopo

- Extrair o renderer para pacote fonte em `ui/packages/context-menu/`; o app consome por alias.
- Customização: CSS vars + `className`/`style`/`zIndex`; item com `danger`/`disabled`/`style`.
- Fora agora (sem uso): submenu, separador, render custom de item, provider global, build/publish.

## Comments

- 26/nov/2026: estilo migrado para **Tailwind-first** (classes com os tokens do console; `@source` no `styles.css`; `tailwindcss` como peer opcional) — as CSS vars `--cm-*` saíram. Verificação: `vite build` gera as classes do pacote no CSS do app (36,4 kB), UI 72 verdes, tsc limpo.
