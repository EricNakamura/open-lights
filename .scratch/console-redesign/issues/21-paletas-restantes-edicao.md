# Paletas restantes: Shutter/Gobo/Zoom aplicáveis + edição de paletas na UI

Type: implement
Status: needs-triage
Blocked by: —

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
