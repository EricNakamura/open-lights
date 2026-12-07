---
name: feature-padrao
description: Padroniza a criação de uma funcionalidade nova (endpoint, caso de uso, módulo de domínio) mantendo separação de camadas, código modular e testes. Use ao criar ou alterar funcionalidade.
---

# feature-padrao

## Quando usar

Ao criar uma nova funcionalidade, endpoint, caso de uso ou módulo de domínio.

Se o fluxo tiver skill própria, ela manda — esta é o guarda-chuva:

- comando/evento no fio UI↔engine → skill `protocolo`
- operação de edição no `.qxw` → skill `qxw-edicao`
- tela do console (redesenho) → skill `console-ui`

## Feature = engine + UI

Pedido de feature só está pronto quando o operador alcança o resultado **pela tela**. Engine sozinho é meio caminho; tela sozinha é placebo. Rode o fluxo inteiro no mesmo pedido:

1. **Engine** — regra, runtime e estado. Mudou o fio? Skill `protocolo` (schema → dispatch → host → README) e o evento de volta que a UI consome.
2. **Persistência** — o que o show precisa guardar: skill `qxw-edicao` preservando o round-trip.
3. **UI** — o controle dispara o comando e mostra o **estado real** que volta do engine (não otimista), com vazio/carregando/erro; skill `console-ui`.
4. **QA de UX** — skill `open-lights-ma3-qa` (qa3) sobre a tela pronta; corrija showstopper e ergonomia antes de fechar.

Não entregue um lado só nem peça ao usuário para dividir. Se a feature não cabe inteira nesta rodada, diga o que falta e por quê e **não feche como concluída**.

## Portão de UX (qa3)

Carregue `open-lights-ma3-qa` (global, `~/.agents/skills/open-lights-ma3-qa`; ausente na máquina? cumpra os critérios abaixo do mesmo jeito) e dê o parecer no formato dela (Veredito de Palco / O que funciona / Atritos / Cenário de teste). No mínimo:

- [ ] Da intenção ao palco em poucos toques (busking não aceita formulário).
- [ ] Estado ativo/rodando visível no escuro, sem depender de hover ou de ler um número solto.
- [ ] Ação destrutiva perto de FLASH/GO pede confirmação ou desfazer.
- [ ] Teclado: hotkey global não é engolida por input; botão focado não reativa a última ação no Enter/Espaço.
- [ ] Nada de modal bloqueando o palco para operação de show; erro do engine aparece na tela, não só no console.

## Organização esperada

- Separe entrada/interface, regra de negócio/serviço e acesso a dados/integração.
- Funções focadas em uma única responsabilidade; valide entradas nas bordas.
- Reutilize utilitários e tipos existentes antes de criar novos.

## Checklist antes de concluir

- [ ] Engine e UI cobrem o mesmo pedido; nenhum dos lados ficou de fora.
- [ ] Cada arquivo tem responsabilidade clara e sem lógica misturada.
- [ ] Erros tratados de forma explícita e previsível.
- [ ] Novos módulos e dependências refletidos em `docs/graph/PROJECT_GRAPH.md` (rode `node docs/graph/generate.mjs` se a fronteira de crate/módulo mudou).
- [ ] Decisão duradoura tomada? Registre um ADR em `docs/adr/`.
- [ ] Testes ou cenários de verificação adicionados/atualizados.
- [ ] Parecer do qa3 anexado ao fechamento (mini-relatório da skill `retomar`).

## Verificação

- Rust: `cargo test` (testes inline `#[cfg(test)]` no módulo tocado).
- UI: `npm --prefix ui test`; typecheck/build quando a tela mudou.
- QA: skill `open-lights-ma3-qa` — veredito e riscos no relatório.
- `cargo fmt` antes de commitar.
