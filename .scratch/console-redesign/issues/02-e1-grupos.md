# E1 · Grupos de fixture no protocolo

Type: implement
Status: done
Blocked by: —

## Escopo

Expor os grupos de fixture (já modelados no engine) no protocolo WS e permitir criar/editar/excluir, para o pool GRUPOS, as tags "Grupo: X" do SETUP e o campo "GRUPO DE DESTINO" do popover.

## Notes

- **Engine**: `packages/engine/src/doc.rs` já tem `fixture_groups()`, `fixture_group(id)` (`FixtureGroup { id, name, size:(x,y), heads: Vec<GroupHead { x, y, fixture, head }> }`, heads ordenados por (y,x)); `workspace.rs` preserva `<FixtureGroup>` no `.qxw` (2 no `Legacy.qxw`: IDs 0 e 1). Falta a superfície de edição em `edit.rs` (espelhar o estilo de `fixture_add/fixture_delete`): `group_create(name) -> id` (Name + Size + Heads vazios), `group_set_fixtures(id, [fixture])` (1 head por fixture, posições sequenciais 0..n; decide comportamento com heads já existentes), `group_delete(id)`.
- **Protocolo** (`packages/protocol/src/schema.rs` + `dispatch.rs`):
  - `query.groups` → evento `groups.list { groups: [{ id, name, fixtures: [u32], size: {x,y} }] }` (fixtures = únicos dos heads, na ordem dos heads).
  - `group.create { name }`, `group.set_fixtures { id, fixtures }`, `group.delete { id }`.
  - Re-emissão de `groups.list` após mutação (como as outras listas) + `dirty` do projeto marcado.
- Round-trip: grupo criado/editado salva como `<FixtureGroup>` (mesmo formato do fork) — teste de save/load.
- **Nota de escopo**: posições dos heads (x,y) existem para o grid de palco; a UI v1 usa `fixtures` só como conjunto. `ChannelsGroup` fica de fora (quando o corpus pedir).
- UI desta fatia: pool GRUPOS do SHOW só consome depois (issue 03); SETUP depois (issue 08).

## Critérios

- `query.groups` devolve os 2 grupos do `Legacy.qxw` (fixtures corretas em cada um).
- create/set_fixtures/delete persistem no `.qxw` e sobrevivem a reload (round-trip R1/R3).
- Testes unitários no engine + integração no dispatch (formato do evento).
