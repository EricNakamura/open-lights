# INV PAN/TILT, SWAP P/T, CURVA DIMMER e troca de modo em lote

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

A tabela técnica da referência mostra `INV PAN`, `INV TILT`, `SWAP P/T` e `CURVA DIMMER` por fixture (hoje desabilitados) e `TROCAR MODO DMX` em lote. A investigação no fork mostrou que **não são flags do patch**: o fork tem `QLCChannel::ChannelModifier` na *definição* da fixture (`engine/src/channelmodifier.{h,cpp}`), e o `.qxw`/`.qxf` carrega os modifiers por canal. O patch não tem `invertPan`/`swap` por fixture.

## Escopo a fechar

- Confirmar o formato dos `<ChannelModifier>` no `.qxf` e como o fork aplica (inversão/swap/curva) no caminho de escrita.
- Decidir o modelo do Open Lights: portar os channel modifiers da definição (paridade) e/ou expor os toggles do design como modifiers por modo de fixture (novo campo opcional no `.qxw`).
- UI: habilitar as colunas/lote quando existir o modelo; `TROCAR MODO DMX` em lote precisa de um seletor de modo destino (o design não mostra diálogo).
- Testes: round-trip dos modifiers + escrita DMX com inversão/swap/curva por modo.

Refs: `docs/VC-REDESIGN-TODO.md` não cobre; fork `engine/src/channelmodifier.h`; quadro 05 da referência.
