# `fixture.add` não devolve o id criado (o popover prevê a sequência para o grupo)

Type: implement
Status: needs-triage
Blocked by: —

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

Refs: `issues/09-s4-setup-tecnico-modais.md`, `crates/protocol/README.md` (`fixture.add`).
