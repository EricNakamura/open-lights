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

## Organização esperada

- Separe entrada/interface, regra de negócio/serviço e acesso a dados/integração.
- Funções focadas em uma única responsabilidade; valide entradas nas bordas.
- Reutilize utilitários e tipos existentes antes de criar novos.

## Checklist antes de concluir

- [ ] Cada arquivo tem responsabilidade clara e sem lógica misturada.
- [ ] Erros tratados de forma explícita e previsível.
- [ ] Novos módulos e dependências refletidos em `docs/graph/PROJECT_GRAPH.md` (rode `node docs/graph/generate.mjs` se a fronteira de crate/módulo mudou).
- [ ] Decisão duradoura tomada? Registre um ADR em `docs/adr/`.
- [ ] Testes ou cenários de verificação adicionados/atualizados.

## Verificação

- Rust: `cargo test` (testes inline `#[cfg(test)]` no módulo tocado).
- UI: `npm --prefix ui test`.
- `cargo fmt` antes de commitar.
