---
name: retomar
description: Retomar as tarefas pendentes numa sessão nova sem re-investigar tudo, e gravar o mini-relatório ao fechar cada tarefa. Use em "seguir com as tarefas pendentes", "retomar contexto" ou ao concluir uma tarefa.
---

# retomar

O ciclo: **retomar → fazer → fechar (mini-relatório) → retomar**. O mini-relatório é o que faz a próxima sessão começar rápido; sem ele, a próxima sessão re-explora.

## Quando usar

- Sessão nova / "seguir com as tarefas pendentes" / "retomar contexto" → modo **Retomar**.
- Ao concluir (ou parar) uma tarefa → modo **Fechar**.

## Retomar (leitura, pare quando já souber o suficiente)

Nesta ordem — e **nada de pesquisa profunda**:

1. `docs/memory/HANDOFF.md` → "Próximo passo exato".
2. O esforço ativo em `.scratch/` → `map.md`: a lista de Issues e os últimos Comments (mais recentes).
3. A issue escolhida (menor número **aberto**) — leia o `## Relatório` do topo primeiro; só depois o escopo.
4. `docs/graph/PROJECT_GRAPH.md` para saber o nó/arquivo; carregue a skill do fluxo (`protocolo` / `qxw-edicao` / `console-ui` / `feature-padrao`).

**Regra anti-retrabalho**: se o `## Relatório`, o HANDOFF ou o mapa já respondem (arquivos, comandos, gotchas), **não re-explore** — abra só os arquivos que a tarefa vai tocar.

**Escolher a tarefa**: menor número aberto **sem decisão em aberto**. Se a issue for `needs-triage` ou tiver "Em aberto", **não a force** — ou trie (decida/pergunte), ou pule para a próxima. Diga em 1 linha qual tarefa escolheu e por quê.

## Fechar (mini-relatório — sempre)

Ao concluir, grave o mesmo retrato em três lugares (curto — a próxima sessão lê em segundos):

1. **Na issue** — bloco no topo do corpo, mais recente primeiro:

   ```md
   ## Relatório — <data>

   - **Mudou**: <1–3 linhas>.
   - **Arquivos**: <lista curta>.
   - **Verificação**: `<comando>` → <resultado real>.
   - **Gotchas**: <o que não funcionou e por quê / suposição adotada>.
   - **Próximo**: <ação exata>.
   ```

2. **No `map.md`** — uma linha no `## Comments` (rollup escaneável).
3. **No `HANDOFF.md`** — "Feito nesta sessão" + "Próximo passo exato".
4. **Status** da issue (`done`, `in progress`, …).

Feature ou tela nova: o relatório inclui o **veredito do qa3** (`open-lights-ma3-qa`) — o que aprovou, o atrito que ficou e o cenário de teste usado.

## Regras

- O mini-relatório descreve **o que os comandos/testes mostraram**, não o que se pretendia. Sem resultado forçado.
- Não crie artefato novo: reusa a issue, o `map.md` e o `HANDOFF.md` que já existem.
- Se parou no meio, o "Próximo" tem que ser retomável sem adivinhação.
