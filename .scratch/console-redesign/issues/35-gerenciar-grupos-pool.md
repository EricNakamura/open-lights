# Gerenciar grupos no pool: renomear, editar fixtures e apagar

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

O pool GRUPOS só cria: `+` nomeia e emite `group.create` (`ui/src/console/pools/Pools.tsx:36-39`, `:108`). O protocolo já tem `group.delete {id}` (`ui/src/protocol.ts:229`) — sem nenhum uso na UI — e `group.set_fixtures` (usado só no `AddFixtureModal` para o grupo de destino). **Não existe `group.rename` no protocolo.** No SETUP é igual: só dá para **anexar** fixtures a um grupo existente (grupo de destino do popover), sem criar, editar ou apagar.

Senso comum de console: grupo criado por engano (ou com o nome errado) não tem como ser corrigido no app; as fixtures do grupo também não podem ser editadas depois (só na criação da fixture).

## Escopo

- Menu de contexto no botão do grupo (padrão dos menus do console, issues 28/29): **Renomear** (precisa de `group.rename` no protocolo + host), **Editar fixtures** (selecionar na grade/patch? decidir interação — mínimo: lista com toggle por fixture emitindo `group.set_fixtures`), **Apagar** (confirmação em 2 toques, como a célula).
- Decidir se `group.rename` entra no protocolo (não existe no fork? conferir paridade — hoje o nome só se define na criação).

## Aceite

- Renomear/apagar/editar fixtures de um grupo pelo pool; `groups.list` reflete; persistência no `.qxw` (round-trip).
- Testes de UI + engine/host para o rename (se novo).

Refs: `issues/02-e1-grupos.md`, `issues/28-menus-de-contexto-padrao.md`, `crates/protocol/README.md` (comandos de grupo).
