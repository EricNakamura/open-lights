# `fixture.add` não devolve o id criado (o popover prevê a sequência para o grupo)

Type: implement
Status: done (29/nov/2026)
Blocked by: —

## Relatório — 29/nov/2026

- **Mudou**: `fixture.add` ganhou `group?` — o host appenda a fixture criada ao grupo no **mesmo EditRequest** (lê os membros atuais do `<FixtureGroup>`, faz `group_set_fixtures` e reemite `fixtures.list` + `groups.list`), usando o id que o próprio `fixture_add` devolve. O popover não prevê mais ids (`nextId`/`shortcut` fora); os `query.*` redundantes saíram (o host reemite o que a UI precisa).
- **Arquivos**: `packages/protocol/src/schema.rs`/`dispatch.rs` (+teste), `apps/cli/src/lib.rs` (+teste de host: 3 adds com grupo → membros exatamente `[0,1,2]`), `packages/protocol/README.md`, `ui/src/protocol.ts`, `ui/src/setup/modals/AddFixtureModal.tsx`, `ui/src/setup/setup-s4.test.tsx`.
- **Verificação**: cargo (engine/protocol/cli) → 134/24/14 verdes; `npm --prefix ui test` → 85; `npx tsc -b` → limpo.
- **Gotchas**: decisão do Eric — host vincula no add (opção 2 do escopo). Grupo inexistente no `group?` → `error` visível (issue 32) com a fixture já criada (parcial aceito).
- **Próximo**: nil — fechada.

## Contexto

O popover ADICIONAR FIXTURE calcula o id que o engine vai atribuir (`max + 1`) e monta o `group.set_fixtures` com essa previsão — está marcado no código:

> `shortcut: o engine atribui ids max+1 no fixture.add mas não devolve o id; prevemos a sequência para o append no grupo. Revisar se houver ack.` (`ui/src/setup/modals/AddFixtureModal.tsx:79-81`)

A previsão quebra se o engine mudar a regra de id, se houver id reaproveitado (fixture apagada) ou se dois clientes adicionarem juntos (observer não pode escrever, mas o controle pode ter duas janelas em dev). O grupo fica com fixtures erradas — silenciosamente.

## Escopo (decidir)

1. **Protocolo**: `fixture.add` responde com os ids criados (ex.: evento `fixtures.added {ids}` ou ack com payload) — o popover usa o id real no `group.set_fixtures`.
2. Ou **host** faz o vínculo: `fixture.add {…, group?}` adiciona ao grupo no mesmo `EditRequest` (atômico, sem previsão).

## Aceite

- Adicionar 3 fixtures com grupo de destino → grupo contém exatamente as 3 criadas (teste de host + UI sem o `nextId`).
- Remover o comentário `shortcut:` quando resolvido.

Refs: `issues/09-s4-setup-tecnico-modais.md`, `packages/protocol/README.md` (`fixture.add`).
