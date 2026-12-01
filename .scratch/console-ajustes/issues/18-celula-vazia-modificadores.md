# 18 — Ctrl/Cmd/Shift na célula vazia não abre a nomeação

Type: task
Status: done

## Relatório — 01/dez/2026

- **Mudou**: `EmptyCell` ignora Ctrl/Cmd/Shift no clique (não abre a nomeação); clique simples continua criando.
- **Arquivos**: `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 129 (teste novo); `npx tsc -b` → limpo.
- **Gotchas**: Shift+clique na célula vazia não estende o intervalo (só mantém a seleção) — o escopo pedia não abrir o form.
- **Próximo**: validar no app real.

## Escopo

Ctrl/Cmd+clique e Shift+clique são da seleção múltipla. Numa célula vazia eles
não podem abrir o formulário de nome da cena (e criar cena com Enter).

## Causa

`EmptyCell` (`ui/src/console/grid/PlaybackGrid.tsx:846-853`, linhas do commit
77a493a) trata qualquer clique como "criar cena"; só `SceneCell` lê os
modificadores. Caso: Ctrl+clique em A (seleciona), Shift+clique na célula 05
vazia para estender o intervalo → abre o input de nome em vez de manter a
seleção.

## Correção

No `onClick` da `EmptyCell`, retornar cedo quando
`event.metaKey || event.ctrlKey || event.shiftKey`. Não mudar o clique simples
(continua abrindo a nomeação) nem os modos Teclas/Mover.

## Aceite

- [ ] Teste em `batch.test.tsx`: Ctrl+clique em A, Shift+clique na célula 05
  vazia → nenhum form "Nome da célula 05"; nenhum `scene.create` /
  `programmer.store`; "1 selecionada" continua.
- [ ] Clique simples na célula vazia continua abrindo o form (teste existente da
  criação de cena).
- [ ] `npm --prefix ui test` verde.

## Arquivos

`ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`.
