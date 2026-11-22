# E2b · Programmer (seleção, valores, aplicar paleta, clear, store)

Type: implement
Status: ready-for-agent
Blocked by: 04

## Escopo

O "programmer" do console: seleção de fixtures, valores staged por canal, camada de saída, aplicação de paleta na seleção, clear e store (cria cena). É o que dá vida ao drawer do EDIT, ao STORE armado e às cores do pool.

## Notes

- **Modelo** (`crates/engine/src/programmer.rs`, novo): `selection: Vec<u32>` (ids de fixture, ordem de seleção) e `values: HashMap<(fixture, channel), u8>`; estado puro, sem dependência de tick.
- **Camada de saída**: um fader dedicado por universo na prioridade `FaderPriority::Override` (1) com flag `OVERRIDE` por canal (decisão 7 do mapa: funções Auto(0) perdem; Flash(2) e Simple Desk(3) vencem). Reescrever os canais do programmer por tick quando sujo (mesmo padrão do `simple_desk_set_channel`/`mastertimer.rs`). Testar a ordem de precedência.
- **Semânticas**:
  - `programmer.select { fixtures?, groups?, toggle? }` — grupos resolvem para fixtures (issue 02); `programmer.clear_selection`.
  - `programmer.set_value { fixture, channel, value: u8 }` / `programmer.reset_value { fixture, channel? }` (valor cru de canal relativo, como `simpledesk`).
  - `programmer.apply_palette { id }` → `values_from_fixtures(doc, seleção)` da 04, aplicados como valores staged (substitui por canal). Com seleção vazia: no-op com erro claro.
  - `programmer.clear` → limpa valores staged (mantém seleção; dock CLEAR chama `clear` + `clear_selection` na UI — decidir na 07).
  - `programmer.store { name? }` → cria `Scene` nova com os valores staged (reusa `scene_create` + `scene_set_value` em lote; nome default `Cena NN`), limpa os valores (mantém seleção), marca dirty, emite `functions.list` atualizado.
- **Eventos**: `programmer.state { selection: [u32], values: [{ fixture, channel, value }] }` coalescido (~20 Hz, como o resto) + re-emissão após cada comando.
- **Blind**: a flag da issue 06 é lida aqui só quando decidido (a saída congela no host, não no programmer) — não duplicar lógica.
- Sem UI nesta fatia; 07 consome.

## Critérios

- Testes: seleção por grupo; `set_value` vence cena rodando e perde para `simpledesk.set_channel` (tick a tick); `apply_palette` Color numa fixture RGBW do corpus; `store` gera cena com os valores e limpa o programmer; `clear_selection`/`clear` separados corretamente.
- `programmer.state` coalescido e estável (sem flood por tick).
