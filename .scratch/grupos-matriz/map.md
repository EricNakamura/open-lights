# Grupos como matriz X×Y + grade do console

## Destination

Os grupos de fixtures deixam de ser uma lista 1×N: ganham a grade X×Y do QLC+
(`<FixtureGroup><Size X Y/><Head X Y Fixture>`) de ponta a ponta — engine, protocolo,
`.qxw` — e o console ganha um visualizador/editor de grade à la grandMA3 (células,
seleção por linha/coluna, arrastar para trocar, reorganizar em X colunas). A grade
também alimenta a RGBMatrix, que usa a posição de cada head como pixel.

GitHub: [issue #2](https://github.com/EricNakamura/open-lights/issues/2).

## Notes

- **Fonte de verdade**: `FixtureGroup`/`fixturegroup.cpp` do fork (grade ilimitada,
  heads posicionados, troca por arraste, X/Y no editor). No Open Lights o modelo já
  existia em `doc.rs` (o RGBMatrix consome), mas o protocolo só expunha fixtures
  achatadas e a escrita `group.set_fixtures` forçava 1×N.
- **Sem oráculo**: a grade do console é UI nova (não existe no C++); testes próprios.
- Fora de escopo: heads múltiplos de uma fixture no editor de composição (nova
  fixture entra só com o head 0); casualidades de layout do QLC (setas de
  adicionar) — o fluxo é o pool + grade.

## Decisions

1. **Um comando de escrita**: `group.set_layout {id, size{x,y}, heads[]}` grava a
   grade inteira; o host valida contra o XML e recarrega o `Doc` do timer.
2. **Composição preserva a grade**: `group.set_fixtures` mantém a largura e as
   posições existentes; fixture nova ocupa a primeira célula livre e a altura
   cresce. Editar fixtures não destrói mais a matriz.
3. **Protocolo expõe posições**: `GroupInfo.heads[{x,y,fixture,head}]` (os
   `fixtures[]` continuam, únicos, na ordem (y,x)) — a UI não recalcula layout.
4. **Grade = viewer + editor**: célula seleciona a fixture (Shift alterna), os
   cabeçalhos selecionam linha/coluna e tudo, arrastar troca células, X/Y +
   Aplicar reorganiza row-major; a própria grade configura a composição
   ("+ Adicionar aparelho…" põe a próxima célula livre, "Remover" tira o head da
   célula escolhida) e o botão do pool mostra X×Y (duplo clique abre a grade).

## Issues

- `01-grade-x-por-y-e-visualizador.md` — implementada nesta sessão.
