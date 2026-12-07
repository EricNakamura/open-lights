# 01 — Grade X×Y do grupo + visualizador no console

Type: task
Status: resolved
Blocked by: —

## Pedido

Issue #2: "no QLC quanto no grandMA3 os grupos têm a organização das fixtures numa
matriz X por Y … quero ter essas funcionalidades, e gostaria de um visualizador
parecido com o grandMA3".

## O que entrou

- **Engine** (`edit.rs`): `group_set_layout` (tamanho X×Y + posição de cada head;
  valida fixture, célula/head repetido e fora da grade) e `group_set_fixtures`
  passa a preservar largura/posições (nova fixture na primeira célula livre).
- **Protocolo**: `group.set_layout`; `GroupInfo.heads[{x,y,fixture,head}]` no
  `groups.list`; README atualizado.
- **Host**: aplica o `EditRequest::GroupSetLayout`, recarrega os grupos do timer,
  marca o projeto sujo e reemite `groups.list`.
- **UI**: `pools/GroupGrid.tsx` — grade do grupo (abre pelo menu "Grade do grupo…"
  ou duplo clique no grupo): célula seleciona a fixture (Shift/Cmd alterna),
  cabeçalhos selecionam linha/coluna, "Tudo" seleciona o grupo, arrastar célula
  troca/move, X/Y + Aplicar reorganiza; **configura a composição** com
  "+ Adicionar aparelho…" (primeira célula livre, cresce uma linha quando cheia)
  e **Remover** (tira o head da célula escolhida); botão do pool mostra o
  tamanho X×Y.
- **Testes**: engine (round-trip save/load + erros + composição preservando a
  grade), protocolo (dispatch e heads), host (Doc do timer com posições),
  UI (seleção por célula/linha/coluna, aplicar e arrastar).

## Verificação

- `cargo test --workspace` verde (engine 201, protocol 37, cli 36+2).
- `npm --prefix ui test` → 210; `npx tsc -b` limpo; `npm --prefix ui run build` ok.
