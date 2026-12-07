## Agent skills

### Issue tracker

Issues live as markdown files under `.scratch/` in this repo. See `docs/agents/issue-tracker.md`.

### Triage labels

The five canonical triage roles, default label strings. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` + `docs/adr/` at the repo root. See `docs/agents/domain.md`.

## Protocolo de início de sessão

Antes de alterar código, leia nesta ordem:

1. `docs/memory/HANDOFF.md` — estado atual, o que foi feito/descartado e o próximo passo.
2. `docs/adr/` — decisões arquiteturais (não contradiga sem registrar um ADR novo).
3. `docs/graph/PROJECT_GRAPH.md` — mapa de crates e módulos e dependências, para medir impacto antes de abrir vários arquivos.
4. `.opencode/skills/` — carregue a skill do fluxo da tarefa (ver *Skills* abaixo).
5. Tarefas pendentes ("seguir com as pendentes")? Use a skill `retomar` — ela lê o HANDOFF, o mapa do esforço e o último relatório **antes** de abrir código, e define o mini-relatório de fechamento.

## Forma de trabalhar

- Antes de editar muitos arquivos, apresente um plano curto com os arquivos impactados (baseado no grafo).
- Ambiguidade com impacto arquitetural: pergunte, ou explicite a suposição adotada.
- **Pedido de feature = engine + UI + QA de UX**: implemente os dois lados no mesmo pedido (comando/evento, estado de volta e a tela que o opera) e passe a tela pela skill `open-lights-ma3-qa` antes de fechar. Fluxo na skill `feature-padrao`.
- Crie testes para o resultado esperado de funcionamento com maximo de cenários possiveis
- Ao concluir: resuma o que mudou, os arquivos tocados e o que precisa ser verificado/testado — e grave o mini-relatório (skill `retomar`: issue + `map.md` + `HANDOFF.md`). É o que faz a próxima sessão começar sem re-pesquisar.
- Nada fora do escopo.

## Grafo e memória

- Criar/remover/renomear módulo ou mudar dependência entre crates: rode `node docs/graph/generate.mjs` (o `docs/graph/graph.json` é derivado) e edite `docs/graph/PROJECT_GRAPH.md` (curado) — só os nós/arestas afetados.
- Decisões duradouras (arquitetura, bibliotecas, convenções, trade-offs e o *porquê*) vivem em **ADRs** (`docs/adr/`). Não há log paralelo de decisões.
- Ao fechar uma etapa, atualize `docs/memory/HANDOFF.md` (Estado atual / Feito nesta sessão / Descartado / Próximo passo exato). O handoff por esforço continua em `.scratch/<esforço>/map.md`.

## Skills

- Fluxo recorrente (ex.: comando/evento no protocolo, edição no `.qxw`, fatia do console): carregue a skill correspondente em `.opencode/skills/` **antes** de escrever código. Feature nova começa por `feature-padrao`.
- Toda tela nova ou alterada passa pela skill `open-lights-ma3-qa` (qa3) antes do fechamento — é o portão de UX em `.opencode/skills/feature-padrao/SKILL.md`.
- Um fluxo que se repetiu duas ou mais vezes e ainda não tem skill vira uma: `.opencode/skills/<nome>/SKILL.md` com objetivo, quando usar, estrutura esperada, regras de código e checklist de verificação.
