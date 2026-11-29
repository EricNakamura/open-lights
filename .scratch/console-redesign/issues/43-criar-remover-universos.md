# Criar/remover universos (o "+ NOVO UNIVERSO" da régua segue desabilitado)

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

A régua mostra `+ NOVO UNIVERSO` desabilitado com `title="TODO: universos fixos no engine v1"` (`ui/src/setup/patch/UniverseRuler.tsx:97-104`) — o design (quadro 04) tem o botão ativo. A issue 08 registrou o TODO; a régua, o modal de saídas e o DESK já leem `state.universes`/`patch.list` (1–2 universos do `.qxw`).

## Escopo (decidir)

- **Engine/host**: como criar/remover um universo no documento (bloco `<Universe>`/`patch.set_output` já existe — falta o ciclo de vida: adicionar e remover) e o que acontece com fixtures/endereços ao remover (bloquear com fixtures ou mover?).
- **Protocolo**: comando (ex.: `patch.add_universe`/`patch.remove_universe`) + evento/`patch.list` atualizado.
- **UI**: habilitar o botão, aba nova na régua; remover universo com confirmação (issue 40).

## Aceite

- Criar universo 2 → aba `UNIVERSO 2` na régua, DESK e SAÍDAS listam; round-trip no `.qxw`.
- Remover com fixtures → recusa com erro visível (issue 32) ou realoca (decidir).

Refs: `issues/08-s3-setup-simples.md` (TODO), `issues/18-saidas-protocolo-status.md`.
