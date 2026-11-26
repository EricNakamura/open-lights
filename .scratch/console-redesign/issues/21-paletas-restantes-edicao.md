# Paletas restantes: Shutter/Gobo/Zoom aplicáveis + edição de paletas na UI

Type: implement
Status: in progress (Shutter/Gobo aplicáveis; Zoom/Position3D e edição na UI pendentes)
Blocked by: —

## Relatório — 26/nov/2026 (Shutter e Gobo)

- **Mudou**: `values_from_fixtures` agora resolve **Shutter** (`Value` = "preset,percentual"; o índice do preset mapeia a tabela `QLCCapability::Preset` do fork — 65 nomes na ordem; acha a `<Capability Preset>` do canal de shutter; Open/Close = meio da faixa, o resto distribui o percentual) e **Gobo** (`Value` = DMX cru no primeiro canal de gobo, como o fork).
- **Suporte**: `ChannelInfo` ganhou `capabilities` (`<Capability Preset Min Max>` do `.qxf`, parseado no `channel_info_for`).
- **Arquivos**: `crates/engine/src/doc.rs` (`ChannelCapability` + parse), `crates/engine/src/palette.rs` (tabela de presets + branches + teste).
- **Verificação**: `cargo test --workspace` → engine 133 (teste novo: def sintética com Shutter+Gobo), demais verdes.
- **Gotchas**: o `Position3D` do fork é mira 3D com matriz do monitor — fora do v1; Zoom depende de faixas de beam da def (não parseadas ainda).
- **Pendente nesta issue**: Zoom/Position3D aplicáveis; criação/edição/exclusão de paleta pela UI (a decisão de onde vive + o STORE/UPDATE com origem paleta, herdado da 13 — conversar com o Eric); fanning de paletas já entrou (issue 11).

## Contexto

A E2a resolve Dimmer e Color (e Pan/Tilt se os ranges entrarem); Shutter/Gobo/Zoom/Position3D ficam só listáveis, e a UI v1 não cria/edita paletas (pools são read-only). A referência tem o pool `POSIÇÕES & EFEITOS` — "efeitos" pedem ao menos Shutter/Zoom.

## Escopo

- `values_from_fixtures` para Shutter (faixa `a,b` → canal de shutter dentro da faixa), Gobo (canal gobo; valor = ?), Zoom, Position3D.
- Criação/edição/exclusão de paleta pela UI (onde? menu do pool? modal?) + comandos `palette.create/set_value/rename/delete` (com IDs pelo engine, padrão dos outros edits).
- Fanning: depende do `issues/11`.

## Em aberto

- No design não há UI de edição de paleta — conversar com o Eric onde ela vive. **Migrado da 13 (fechada)**: UPDATE/STORE com **origem paleta** (carregar a paleta no programmer e gravar de volta) depende dessa decisão. Provável caminho: STORE do programmer com a paleta armada como destino.

Refs: `issues/04-e2a-paletas.md`, `qlcpalette.cpp` (Shutter/Gobo/Zoom).

## Entrega parcial (22/nov/2026) — POSIÇÕES

- **Pan/Tilt/PanTilt aplicáveis**: `RuntimeFixture` ganhou `pan_max`/`tilt_max` (lidos do `<Mode><Physical><Focus PanMax/TiltMax>`, com fallback na def e no default do fork 360/270) e `position_to_values` (graus → MSB + LSB `*Fine`, `chDone` por head). As paletas `Pan`, `Tilt` e `PanTilt` agora resolvem valores e o pool POSIÇÕES aplica nos selecionados.
- **Drawer**: PAN/TILT virou interativo — pad (clique → pan 0–360 / tilt 0–270), inputs numéricos e `programmer.set_pan_tilt` (graus → DMX por fixture).
- **Testes**: paleta Pan/Tilt/PanTilt com def sintética de moving head (3ch com PanFine) e `programmer.set_pan_tilt` no engine; drawer no `show.test`. Rust 198 verdes; UI 53. O corpus (MiniLED) não tem Pan/Tilt — a validação visual depende do show real do Eric.
- **Pendente nesta issue**: Shutter/Gobo/Zoom/Position3D aplicáveis, fanning (issue 11) e edição/criação de paletas na UI.
