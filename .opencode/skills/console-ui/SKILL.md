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
3. **Estilo** — Tailwind v4. Tokens do design em `@theme` (`ui/src/styles.css`), extraídos de `ui_ux/referencia.xml` (papéis em `.scratch/console-redesign/research/01-referencia.md`). **Sem CSS por classe novo.**
4. **Copy** — pt-BR exatamente como no design (exceções registradas no mapa).
5. **Teste** — vitest (`*.test.tsx` na área). Compare tela a tela com os renders da referência (sem pixel-diff).
6. **Fora de escopo** — vira TODO desabilitado na UI (não some com o buraco).

## Regras

- Semântica do console (pools/programmer/blind) não existe no C++ → testes próprios + comparação visual (sem oráculo).
- Fontes empacotadas offline (Inter/JetBrains Mono em `ui/public/fonts`).
- Não reintroduza telas clássicas no nav (destino = issue 22).
- **Menu de contexto** — renderer da lib local `@openlights/context-menu` (`ui/packages/context-menu/`, import por alias); cada menu é um `<Área>Menu.tsx` em `ui/src/console/menus/` (`CellMenu.tsx` é a referência) e a tela só chama `useContextMenu` no gatilho — nada de markup de menu inline (issues 28/29).

## Verificação

- `npm --prefix ui test`.
- `npx --prefix ui tauri dev` (da raiz do repo) para o visual.
