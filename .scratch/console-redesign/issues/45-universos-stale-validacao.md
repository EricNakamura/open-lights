# Universo novo não aparece nas tabs (state.universes stale) e o universo digitado não é validado

Type: implement
Status: needs-triage
Blocked by: —

## Achados (QA de interface, 26/nov/2026 — verificado)

1. **Staleness**: a régua e o select do DESK leem `state.universes` (`ui/src/setup/SetupScreen.tsx:109,121`), que só chega no evento `state` — as edições reemitem `project.state`/listas, nunca `state` (`crates/cli/src/lib.rs:359-375`; o SETUP não manda `query.state`). O engine **cresce o Doc** quando uma fixture é adicionada num universo novo (`crates/engine/src/doc.rs:317-319`) e `fixture.add` não valida o universo (`crates/engine/src/edit.rs:339-345`): adicionar no universo 2 → fixture existe, mas a tab `UNIVERSO 2` só aparece depois de reconectar.
2. **Sem validação na UI**: `parsePatch` aceita qualquer universo ≥ 1 (`ui/src/setup/format.ts:9-15`) — TÉCNICO (`TechTable.tsx:113-126`) e ADICIONAR FIXTURE (`AddFixtureModal.tsx:69-75`) deixam patchear num universo sem saída; só o `patch.set_output` reclama ("universo não existe", `edit.rs:761`), depois.

## Escopo (decidir)

- Reemitir `state` (ou um `universes` enxuto) depois de edições que mexem no Doc, ou o SETUP pedir `query.state` depois de add/set_patch.
- Validar o universo na UI contra `universes`/`patch.list` (com feedback — issue 32) ou no host (`fixture.add`/`set_patch` recusando universo inexistente — decidir a paridade com o fork).

## Aceite

- Adicionar fixture no universo 2 → tab `UNIVERSO 2` na régua e opção no DESK sem reconectar.
- Patchear em universo inexistente → recusa com mensagem.
- Testes: host/engine (se validar lá) + UI (tab nova após o evento).

Refs: `issues/08-s3-setup-simples.md`, `issues/09-s4-setup-tecnico-modais.md`, `issues/43-criar-remover-universos.md`.
