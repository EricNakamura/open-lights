# 23 — Seleção da grade acessível (aria + teclado)

Type: task
Status: done

## Relatório — 01/dez/2026

- **Mudou**: `aria-pressed` na célula e Ctrl/Cmd+Espaço alterna a seleção da célula focada sem disparar a cena.
- **Arquivos**: `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 129; `npx tsc -b` → limpo.
- **Gotchas**: o toggle reusa o mesmo `selectCell` do Ctrl+clique (a âncora acompanha).
- **Próximo**: validar com leitor de tela no app real.

## Escopo

A seleção múltipla precisa de estado acessível e de um caminho por teclado; hoje
só o rato seleciona.

## Causa

`SceneCell` marca `data-selected` mas não expõe estado ARIA
(`ui/src/console/grid/PlaybackGrid.tsx:542-552`, linhas do commit 77a493a). O
teclado só abre o menu (Shift+F10); Enter/Espaço disparam a cena. Um usuário de
teclado não consegue selecionar duas células.

## Correção

- `aria-pressed={selected}` no botão da célula.
- `Ctrl/Cmd+Espaço` no `onKeyDown` alterna a seleção da célula focada
  (`preventDefault` para não disparar a cena), usando o mesmo toggle do
  Ctrl+clique e movendo a âncora para o slot.
- Sem mudar o clique/atalhos existentes.

## Aceite

- [ ] Teste: `aria-pressed` true/false conforme a seleção.
- [ ] Teste: keydown Ctrl+Espaço numa célula focada alterna e **não** emite
  `function.set_status`.
- [ ] `npm --prefix ui test` verde.

## Arquivos

`ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`.
