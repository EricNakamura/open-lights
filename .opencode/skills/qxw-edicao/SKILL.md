---
name: qxw-edicao
description: Adicionar uma operação de edição no documento .qxw (edit.rs → workspace/doc → dispatch → host) preservando o round-trip R1–R5. Use ao criar ou alterar edição de projeto.
---

# qxw-edicao

## Quando usar

Nova operação que altera o documento do projeto: criar/editar/apagar função, fixture, grupo, patch, célula do console, geometria de VC, etc.

## Fluxo (nesta ordem)

1. **`packages/engine/src/edit.rs`** — função espelhando as vizinhas (`fixture_add`, `group_create`, `patch_set_output`…). Devolva um id ou `Result<_, EditError>`. Reuse `set_attr`/`next_function_id`.
2. **`packages/engine/src/doc.rs` / `workspace.rs`** — garanta que o modelo lê e que o `workspace` **preserva** o dado no XML (R5: conteúdo não modelado volta opaco).
3. **`packages/protocol/src/schema.rs` + `dispatch.rs`** — o comando de edição vira `EditRequest` (o despachante **não** mexe no documento); re-emita as listas afetadas.
4. **Host** — aplica o `EditRequest` no `.qxw`, recarrega o runtime, emite as listas e `project.state {dirty: true}`.
5. **UI** — consome o evento de lista (ver skill `protocolo`) e dispara o comando.
6. **Teste round-trip (R1/R3)** — salva → recarrega → confirma o dado; teste unitário da função em `edit.rs`.

## Regras

- Round-trip semântico R1–R5 é invariante (`SPEC.md` §Arquitetura); ids preservados.
- Divergência do fork só na direção segura, com aviso.
- Comandos de runtime **não** gravam no `.qxw`; só edição grava.

## Verificação

- `cargo test -p openlights-engine` e `cargo test -p openlights-protocol`.
- Teste de save/load com `packages/engine/testdata/` quando aplicável.
