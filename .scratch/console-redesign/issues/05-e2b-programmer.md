# E2b · Programmer (seleção, valores, aplicar paleta, clear, store)

Type: implement
Status: done
Blocked by: 04

## Escopo

O "programmer" do console: seleção de fixtures, valores staged por canal, camada de saída, aplicação de paleta na seleção, clear e store (cria cena). É o que dá vida ao drawer do EDIT, ao STORE armado e às cores do pool.

## Notes

- **Modelo** (`packages/engine/src/programmer.rs`, novo): `selection: Vec<u32>` (ids de fixture, ordem de seleção) e `values: HashMap<(fixture, channel), u8>`; estado puro, sem dependência de tick.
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

## Entrega (22/nov/2026)

- **`packages/engine/src/programmer.rs`**: seleção ordenada + valores staged `(fixture, canal)`; select/toggle, clear_selection, set_value, reset_value (canal ou fixture), clear (mantém seleção).
- **`MasterTimer`**: camada de override própria — fader por universo na prioridade `Override` (1) + flag `OVERRIDE`, re-mapeado do staged para endereços absolutos a cada mudança (funções Auto perdem; Flash 2 e Simple Desk 3 vencem). API: `programmer_select` (ids + grupos via `Doc::fixture_group`), `programmer_set_value` (valida fixture/canal), `programmer_reset_value`, `programmer_clear_values`, `programmer_values`.
- **Setters semânticos** (o front não conhece o índice dos canais): `programmer.set_dimmer` (dimmers master+heads da seleção) e `programmer.set_color` (R/G/B/W por head, W só onde existe).
- **Protocolo/host**: `programmer.select|clear_selection|set_value|reset_value|apply_palette|set_dimmer|set_color|clear|store` + evento `programmer.state {selection, values}`; `programmer.store` vira `EditRequest::ProgrammerStore {name, values}` e o host cria a `Scene` (`scene_create` + `scene_set_value`), recarrega e limpa o programmer.
- **Bug pré-existente corrigido**: `function_info` era snapshot do construtor — cena criada (STORE/+ da grade) ou renomeada não aparecia no `functions.list`. `reload_scene`/`reload_matrix` agora atualizam o snapshot (`remember_function`) e `forget_function` remove; rename recarrega o template.
- **UI**: tipos do `programmer.state`/comandos no `protocol.ts`/`store.ts` (a UI do drawer é a issue 07).
- **Testes**: programmer puro; precedência (programmer > cena, desk > programmer, clear devolve); seleção por grupo no Legacy; setters semânticos; protocolo (select/set/apply_palette/store/clear/erros); `function_info` sincronizado. QA real por WS no `/tmp/palettes.qxw`: paleta aplicada (255/233/196), STORE criou a cena (functions.list 22). Rust 191 verdes; UI 24.
