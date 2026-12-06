# INV PAN/TILT, SWAP P/T, CURVA DIMMER e troca de modo em lote

Type: implement
Status: done (29/nov/2026) — ChannelModifiers da definição + troca de modo em lote; Position3D/Zoom não são desta issue
Blocked by: —

## Contexto

A tabela técnica da referência mostra `INV PAN`, `INV TILT`, `SWAP P/T` e `CURVA DIMMER` por fixture (hoje desabilitados) e `TROCAR MODO DMX` em lote. A investigação no fork mostrou que **não são flags do patch**: o fork tem `QLCChannel::ChannelModifier` na *definição* da fixture (`engine/src/channelmodifier.{h,cpp}`), e o `.qxw`/`.qxf` carrega os modifiers por canal. O patch não tem `invertPan`/`swap` por fixture.

## Relatório — 29/nov/2026

- **Decisões do Eric**: portar os **ChannelModifiers da definição** (paridade com o fork), não toggles no patch; **modal com seletor** para trocar modo em lote.
- **Mudou**: `Channel::modifiers()` interpreta os `<ChannelModifier>` do `.qxf` (atributo `Modifier`, aceito `Type`; nomes `Invert`/`Swap`/`Curve`); como os `children` já preservavam o XML, o round-trip R5 está intacto. `ChannelInfo.modifiers` leva os modifiers ao runtime, e `RuntimeFixture::apply_modifiers` aplica **Invert** (255-v) e **Curve** (quadrática) no caminho do programmer. `FixtureInfo.modifiers` (por canal, com prefixo de grupo `Pan:`/`Tilt:`/`Dimmer:`) leva os modifiers à UI: as colunas INV PAN/INV TILT/SWAP/CURVA do TÉCNICO mostram ✓/—/Curve somente-leitura. `BulkBar` ganhou **Trocar modo DMX** habilitado com modal (união dos modos selecionados, aplica `fixture.set_mode` só nos que mudam).
- **Arquivos**: `packages/engine/src/fixture_def.rs`/`doc.rs`/`mastertimer.rs` (+teste), `packages/protocol/src/schema.rs`/`dispatch.rs`, `apps/cli/src/lib.rs`, `ui/src/protocol.ts`, `ui/src/setup/tech/{TechTable,TechView,BulkBar}.tsx`, `ui/src/setup/setup-s4.test.tsx`.
- **Verificação**: cargo (engine/protocol/cli) → 139/24/15 verdes; `npm --prefix ui test` → 89 (1 novo); `npx tsc -b` → limpo.
- **Gotchas**: formato assumido do `<ChannelModifier>` (o fork `channelmodifier.h` não está neste repo) — atributo `Modifier` ou `Type`, nomes case-insensitive; nomes desconhecidos são preservados no XML mas ignorados no cálculo. **Swap** está parseado e sinalizado na UI, mas a troca efetiva Pan↔Tilt no cálculo DMX não foi aplicada (só Invert/Curve entram no `apply_modifiers`). A inversão/curva entram só no programmer; cenas/DMX dump seguem o valor cru.
- **Próximo**: se o Eric confirmar o formato do fork, revisar os nomes; se quiser Swap e cenas aplicando modifiers, nova fatia.

## Escopo a fechar

- Confirmar o formato dos `<ChannelModifier>` no `.qxf` e como o fork aplica (inversão/swap/curva) no caminho de escrita.
- Decidir o modelo do Open Lights: portar os channel modifiers da definição (paridade) e/ou expor os toggles do design como modifiers por modo de fixture (novo campo opcional no `.qxw`).
- UI: habilitar as colunas/lote quando existir o modelo; `TROCAR MODO DMX` em lote precisa de um seletor de modo destino (o design não mostra diálogo).
- Testes: round-trip dos modifiers + escrita DMX com inversão/swap/curva por modo.

Refs: `docs/VC-REDESIGN-TODO.md` não cobre; fork `engine/src/channelmodifier.h`; quadro 05 da referência.
