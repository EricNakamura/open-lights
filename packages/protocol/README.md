# Protocolo UI ↔ engine — referência única

O contrato do fio entre a UI (React) e o engine (Rust): **WebSocket local + JSON**.
A **fonte de verdade** é [`src/schema.rs`](src/schema.rs) (os enums `Command` e
`Event`); este arquivo é a referência humana **completa** e o teste
`schema::tests::readme_documents_every_command_and_event` falha se um
comando/evento novo não estiver documentado aqui. O espelho do cliente é
`ui/src/protocol.ts` (tipos + a classe `EngineClient`).

## Transporte e envelope

- **Endereço**: `ws://127.0.0.1:9765` (`DEFAULT_PORT`), token de sessão
  (o shell injeta `window.__OPENLIGHTS__ = { port, token }`; no dev:
  `?port=9765&token=openlights-dev`).
- **Handshake** (mensagem manual, fora do enum `Command`):
  `{"cmd":"hello","token":"...","protocol":1}` → resposta `welcome {protocol, role}`.
  Token errado ou versão incompatível → `error` e a conexão fecha.
- **Papéis**: a **primeira** conexão autenticada é `control`; as demais são
  `observer` (só passam comandos `is_read_only`; o resto recebe
  `error: observer_read_only`). Ao desconectar, o controle é liberado.
- **Stream do Monitor** (transporte, fora do enum): `{"cmd":"subscribe","channels":[0],"channels_hz":25}`
  → o host passa a emitir `channels.values` nessa taxa (default 25 Hz, mín. 1/máx. 50).
  Uma assinatura por conexão (a última vence) e é limpa ao desconectar.
  `channels: []` cancela a assinatura da conexão (unsubscribe: nada é emitido).
- **Borda do tick**: todo comando é aplicado no limite do tick de 50 Hz. A
  resposta começa com `ack {command, tick}`; comandos de estado emitem também os
  eventos correspondentes (broadcast para **todos** os clientes, controle e
  observadores).
- **`commands.jsonl`** (`--commands arquivo`): uma linha por comando aplicado com
  o tick — é o replay determinístico do harness.
- Comandos de **edição** não mexem no documento no despachante: viram um
  `EditRequest` que o **host** aplica no `.qxw`, recarrega o runtime e emite as
  listas atualizadas (e `project.state {dirty: true}`).

## Comandos (UI → engine)

### Operação (runtime; não grava no `.qxw`)

| Comando | Campos | O que faz |
|---|---|---|
| `function.set_status` | `id, status: running\|stopped\|paused` | Liga/desliga uma função (`paused` fora do v1 → `error`) |
| `grandmaster.set` | `value: 0–255` | Grand Master |
| `engine.blackout` | `on` | Blackout (envia zeros/LTP congelado) |
| `engine.blind` | `on` | Blind: o host para de emitir ArtDmx (saída congelada) |
| `engine.set_bpm` | `bpm: u32` | BPM do gerador de batidas interno (0 desliga) |
| `engine.stop_all` | — | Para todas as funções |
| `engine.fade_and_stop_all` | `ms` | Para todas com fade-out |
| `engine.set` | `mode: design\|operate` | Modo do Doc (Design gateia os widgets; Operate roda o autostart) |
| `engine.load_project` | `path` | Carrega um `.qxw` (o host lê o arquivo) |
| `engine.new_project` | — | Cria um show vazio em memória (4 universos, sem saídas); o arquivo só nasce no primeiro save |
| `engine.save_project` | `path?` | Grava o `.qxw` atual; `path` presente = salvar em outro arquivo |
| `simpledesk.set_channel` | `universe, channel, value: 0–255` | Override por canal absoluto (prioridade SimpleDesk) |
| `simpledesk.reset` | `universe, channel?` | Solta um canal (ou o universo) |
| `widget.press` / `widget.release` | `id` | Botão da VC (Flash/Toggle) |
| `widget.set_value` | `id, value: u32` | Slider (0–255) ou dial do SpeedDial (ms) |
| `widget.preset` | `id, preset_id` | Preset do SpeedDial (factor) |
| `widget.speed_dial` | `id, action: tap\|mult\|div\|reset\|apply` | Tap e afins do dial |
| `frame.set_page` / `frame.next_page` / `frame.prev_page` | `id, page?` | Páginas de Frame/SoloFrame |

### Programmer (console)

| Comando | Campos | O que faz |
|---|---|---|
| `programmer.set_attribute` | `attribute, value` | Escreve o atributo na seleção (graus para Pan/Tilt, % para o resto); reemite `programmer.state` |
| `programmer.select` | `fixtures[]?, groups[]?, toggle?` | Seleciona fixtures e/ou grupos (toggle alterna) |
| `programmer.clear_selection` | — | Limpa a seleção |
| `programmer.set_value` | `fixture, channel, value` | Valor cru no canal relativo da fixture |
| `programmer.reset_value` | `fixture, channel?` | Solta um canal (ou todos da fixture) |
| `programmer.apply_palette` | `id` | Aplica a paleta nos selecionados (Dimmer/Color/Pan/Tilt/PanTilt/Shutter/Gobo/Zoom) |
| `palette.apply` | `palette_id, fixture_ids[]?, fade_ms?` | Busk ao vivo (E2): aplica a paleta nos `fixture_ids` (vazio = seleção) com crossfade de `fade_ms` (0 = snap) na camada do programmer |
| `palette.create` | `palette_type, name, value` | Cria paleta no pool (issue 21); reemite `palettes.list` |
| `palette.capture` | `group, name` | Captura os atributos do grupo na seleção como preset (nativo do fork quando cabe; `<AttributeValues>` quando não; ADR-0005) |
| `palette.rename` | `id, name` | Renomeia a paleta |
| `palette.set_value` | `id, value` | Troca o valor cru da paleta |
| `palette.delete` | `id` | Apaga a paleta |
| `programmer.set_dimmer` | `value` | Dimmer (master + heads) da seleção |
| `programmer.set_color` | `red, green, blue, white` | RGBW da seleção (W só onde existe) |
| `programmer.set_pan_tilt` | `pan?, tilt?` (graus) | Pan/Tilt da seleção (degrees→DMX pela def) |
| `programmer.clear` | — | Limpa os valores staged e abandona a cena carregada (mantém a seleção) |
| `programmer.store` | `name, page?, slot?, mode?` | Cria/atualiza uma `Scene` com os valores staged e limpa o programmer; `page`+`slot` vinculam à célula do console; em destino ocupado `mode` (`merge`/`overwrite`, padrão `overwrite`) escolhe entre preservar e limpar a cena |
| `programmer.load_scene` | `id` | Carrega a cena no programmer para edição: valores staged, seleção = fixtures da cena e a origem fica rastreada (issue 13) |
| `programmer.update` | — | UPDATE: grava na cena carregada só os canais alterados desde o load; a cena segue carregada |
| `programmer.update_active` | `target_function_id?, merge?` | UPDATE rápido (E1): grava os valores staged na cena alvo (explícita → carregada → última cena disparada); `merge` (padrão `true`) mantém os canais fora do programmer e `false` limpa a cena antes |
| `programmer.set_effect` | `kind, size?, speed?, phase?, direction?` | Efeito inline (E7): Circle/Figure 8/Tilt Sine/Pan Sweep/Dimmer Sine/Sparkle/Color Pulse; o STORE empacota Scene + EFX numa Collection |
| `programmer.clear_effect` | — | Remove o efeito inline do programmer |
| `programmer.blind` | `on` | Blind de edição (issue 20): a camada do programmer não sai no cálculo; cenas/sliders seguem |

### Grupos e patch

| Comando | Campos | O que faz |
|---|---|---|
| `group.create` | `name, fixtures?` | Cria `<FixtureGroup>` (id = maior+1) e, com `fixtures`, já as vincula no mesmo pedido |
| `group.set_fixtures` | `id, fixtures[]` | Define as fixtures do grupo preservando a largura e as posições da grade (heads mantidos; fixtures novas na primeira célula livre) |
| `group.set_layout` | `id, size{x,y}, heads[{x,y,fixture,head}]` | Define a grade X×Y explícita do grupo (trocar células/reorganizar em colunas); heads fora da grade, células/heads repetidos e fixture inexistente são erro |
| `group.delete` | `id` | Apaga o grupo |
| `group.rename` | `id, name` | Renomeia o grupo (`<Name>` do bloco; issue 35) |
| `group.set_master` | `id, value: 0–255` | Master dimmer do grupo (bancada; 255 = sem master) |
| `fixture.locate` | `fixtures[], on` | LOCATE/TESTAR (intensidade a 100% numa camada acima de tudo) |
| `fixture.add` | `manufacturer, model, mode, universe, address, name?, group?` | Adiciona fixture (def resolvida no host); com `group`, o host vincula a fixture criada ao grupo no mesmo pedido (issue 41) |
| `fixture.delete` | `id` | Apaga a fixture (limpa cenas e heads) |
| `fixture.set_patch` | `id, universe?, address?, name?` | Patch/nome (endereço 0-based; sobreposição é permitida) |
| `fixture.set_mode` | `id, mode` | Troca o modo da definição |
| `fixture.replace` | `id, manufacturer, model, mode` | Substitui a definição/modo mantendo ID, nome e patch; remapeia as cenas por grupo/cor e emite `fixtures.list` |
| `fixture.set_invert` | `id, pan?, tilt?, swap?` | Walk (E5): inverte Pan/Tilt e/ou troca os eixos em runtime (não grava no `.qxw`); reemite `fixtures.list` |
| `fixture_def.import` | `filename, content` | Importa um `.qxf` (conteúdo cru; grava no diretório de definições e recarrega o catálogo — issue 17) |
| `fixture_def.delete` | `manufacturer, model` | Apaga o `.qxf` do `--fixtures` (recusa se houver fixtures patchadas com ele) |
| `fixture_def.save` | `def{source?, manufacturer, model, type_name, channels[], modes[]}` | Grava a definição editada no diretório `--fixtures` (sobrescreve o `source`), recarrega o catálogo e re-instancia o runtime |
| `patch.set_output` | `universe, output_ip?, output_uni?, transmit_mode?` | Patch de saída Art-Net do universo |
| `patch.add_universe` | — | Cria um universo vazio com o próximo id (issue 43); reemite `patch.list` |
| `patch.remove_universe` | `universe` | Remove universo sem fixtures patchadas; recusa se houver (issue 43) |

### Funções, cenas e VC (edição de documento)

| Comando | Campos | O que faz |
|---|---|---|
| `scene.create` | `name, page?, slot?` | Cena nova vazia; `page`+`slot` vinculam à célula do console (issue 12) |
| `scene.set_value` / `scene.remove_value` | `id, fixture, channel, value?` | Valores da cena |
| `scene.set_values` | `ids, values` | Vários valores em várias cenas num pedido só (issue 19); um `scene_state` por cena |
| `function.delete` / `function.rename` | `id, name?` | Apaga/renomeia qualquer função |
| `function.set_speed` | `id, fade_in?, fade_out?, duration?` (ms) | Tempos da função |
| `dmxdump.to_scene` | `name, nonzero_only, universe?, page?, slot?` | Cena nova a partir do DMX atual (pre-GM); `page`+`slot` vinculam à célula do console |
| `rgbmatrix.set_property` | `id, name, value` | Propriedade da matriz (ex.: `M1`, `Angle`); `name: "tempo"` grava `Time`/`Beats` (BPM) |
| `efx.set_property` | `id, property, value` | Altera algoritmo/geometria/velocidades do EFX (F3); `property: "tempo"` = `Time`/`Beats` (BPM) |
| `efx.add_fixture` / `efx.remove_fixture` | `id, fixture, head` | Membro (fixture/head) do EFX; reemite `efx.state` |
| `efx.add_selection` | `id` | Adiciona a seleção do programmer ao EFX (o host expande fixture × heads); reemite `efx.state` |
| `efx.set_member` | `id, fixture, head, direction, start_offset` | Direção/offset de um membro do EFX; reemite `efx.state` |
| `efx.create` | `name` | Cria um EFX vazio (Circle, sem fixtures); reemite `functions.list`, `efx.state` e `efx.created` |
| `chaser.set_property` | `id, property, value` | Tempos/direção/run order/tempo/modos de velocidade do cue list |
| `chaser.add_step` | `id, scene, index?` | Adiciona uma cena como passo (fim ou posição); reemite `chaser.state` |
| `chaser.remove_step` / `chaser.move_step` | `id, index` / `id, from, to` | Remove/move passo; reemite `chaser.state` |
| `chaser.set_step` | `id, index, scene?, fade_in?, hold?, fade_out?` | Edita um passo; reemite `chaser.state` |
| `chaser.goto` | `id, index` | Toca o passo `index` (inicia se parado — GO/⏮/⏭ do painel); reemite `chaser.state` com o lead |
| `chaser.create` | `name` | Cria um cue list vazio (sem passos); reemite `functions.list`, `chaser.state` e `cue.generated` |
| `console.preview_matricks` | `count, matricks{blocks, wings, groups, interleave, phase, direction, steps}` | Preview da janela Matricks (mesma função do gerador) → `matricks.preview` |
| `console.generate_cue_list` | `name, groups[], look{dimmer?, color?, position?, strobe?}, matricks{...}, fade_in, hold, fade_out, create_groups?, bind?` | Gera/atualiza as Scenes dos passos e o Chaser; opcionalmente cria grupos sugeridos e vincula à primeira célula livre; reemite `functions.list`, `console.list`, `chaser.state` e `cue.generated` |
| `rgbmatrix.set_color` | `id, index, argb?` | Cor do passo (null = remove) |
| `rgbmatrix.set_speed_multiplier` | `id, multiplier` | Velocidade |
| `rgbmatrix.set_option` | `id, tag, value` | `<ControlMode>`, `<RunOrder>`, `<Direction>`, `BlendMode` (atributo) |
| `rgbmatrix.preview` | `id, phase, step?` | Preview do editor por fase |
| `rgbmatrix.create` | `name, group, script` | Cria a matriz `grupo × script` (SETUP › Funções › Matrizes); reusa a existente do mesmo grupo+script. Reemite `functions.list`, `rgbmatrix.state`, `rgbmatrix.scripts` e `rgbmatrix.created` |
| `vc.set_geometry` | `id, x, y, width, height` | Geometria do widget |
| `vc.set_caption` | `id, caption` | Legenda |
| `vc.set_function` | `id, function?` | Vincula/desvincula a função do widget |

### Console (páginas de playback)

| Comando | Campos | O que faz |
|---|---|---|
| `console.set_cell` | `page, slot, function?` | Vincula/limpa o slot da página à função (bloco `<ConsolePage>` do `.qxw`; issue 12) |
| `console.add_page` | — | Cria uma página de console vazia com o próximo id (issue 34); reemite `console.list` |
| `console.set_shortcuts` | `shortcuts[{key, function}]` | Substitui o mapa de atalhos do console no `<ConsoleShortcuts>` do `.qxw` (vazio remove); reemite `console.list` |
| `console.set_fader` | `slot, function?, mode: intensity\|temp\|speed\|group\|speed_master\|size_master, group?` | Atribui/limpa um fader de playback no `<ConsoleFaders>` do `.qxw`; `temp` só aceita cena, `speed` cena/matriz, `group` exige `group` (Group Master) e `speed_master`/`size_master` são masters globais (E3); reemite `console.list` |
| `console.fader_value` | `slot, value: 0–255` | Move um fader de playback (runtime; não grava o projeto) → `console.fader` |
| `console.fader_flash` | `slot, active` | Flash/bump momentâneo (E3): `active` sobe a 255 e guarda o valor; `false` restaura → `console.fader` |
| `console.store_to_fader` | `page_id?, fader_index, mode: merge\|overwrite\|create_new, name_hint?` | Direct Store (E1): grava o programmer numa cena e vincula ao fader da bancada; `merge`/`overwrite` agem sobre a cena já vinculada e `create_new` sempre cria outra; `page_id` também vincula à célula vazia. Reemite `functions.list`, `scene.state`, `console.list` e `programmer.state` |
| `console.bootstrap` | — | Auto-bootstrap pós-patch (E6): cria **All Fixtures**, um grupo por modelo, Odd/Even, paletas de cor/posição/beam suportadas pelo rig e a bancada (Group Masters + Speed/Size Masters) de forma idempotente; reemite `groups.list`, `palettes.list` e `console.list` |
| `console.generate_scenes` | `groups[], categories[] (dimmer\|color\|move\|strobe\|matrix), matrix_scripts[]?, brighten?, create_groups?` | Wizard de cenas: cria/atualiza as cenas por grupo, as páginas nomeadas por categoria e as RGBMatrix animadas; `brighten` acende o dimmer nas cenas de cor/strobo/matriz e `create_groups` cria Palco/Frente/Aéreo/Piso quando não há grupos. Reemite `groups.list`, `functions.list` e `console.list` |

### Consultas (`is_read_only: true` — observadores podem)

| Comando | Campos | Responde com |
|---|---|---|
| `query.state` | — | `state` (snapshot completo) |
| `query.widgets` | — | `widgets.list` |
| `query.functions` | — | `functions.list` |
| `query.scene` / `query.rgbmatrix` / `query.efx` | `id` | `scene.state` / `rgbmatrix.state` / `efx.state` |
| `query.efx_preview` | `id` | `efx.trail` (um ciclo da trajetória por membro) |
| `query.chaser` | `id` | `chaser.state` (cue list: tempos e passos) |
| `query.channels` | `universe, from, count` | `channels.values` (pós-GM, uma vez) |
| `query.fixtures` / `query.patch` / `query.fixture_defs` | — | `fixtures.list` / `patch.list` / `fixture_defs.list` |
| `query.fixture_def` | `manufacturer, model` | `fixture_def.state` (definição completa para o editor do SETUP) |
| `query.fixture_def_meta` | — | `fixture_def.meta` (tipos/presets/grupos/cores do QLC+) |
| `query.groups` | — | `groups.list` |
| `query.palettes` | — | `palettes.list` |
| `query.console` | — | `console.list` |
| `query.scene_wizard` | — | `scene_wizard.state` (atributos reais por grupo + scripts de matriz disponíveis) |
| `query.rgbmatrix_scripts` | — | `rgbmatrix.scripts` (scripts de `--scripts` + matrizes existentes por grupo × script) |
| `query.locate` | — | `locate.state` |

## Eventos (engine → UI)

### Handshake e controle

| Evento | Campos |
|---|---|
| `welcome` | `protocol, role: control\|observer` |
| `ack` | `command, tick` (aplicado na borda do tick) |
| `error` | `command, reason` |

### Estado

| Evento | Campos |
|---|---|
| `state` | `mode, blackout, grandmaster, global_transition_ms, blind, bpm, universes, running[], buttons[], sliders[], speed_dials[], frames[], project{path,dirty}` |
| `engine.state` | `mode, blackout, grandmaster, global_transition_ms, blind, bpm` |
| `project.state` | `path, dirty` |

### Funções e VC

| Evento | Campos |
|---|---|
| `functions.list` | `functions[{id, name, kind, running}]` |
| `function.state` | `id, running` |
| `scene.state` | `id, name, fade_in, fade_out, duration, values[{fixture, channel, value}]` |
| `rgbmatrix.state` | `id, name, fade_in, fade_out, duration, tempo, speed_multiplier, paused, effective_speed, blend_mode, control_mode, fixture_group, run_order, backward, colors[], properties[{name, value, kind, values}]` |
| `efx.state` | `id, name, algorithm, width, height, rotation, start_offset, is_relative, fade_in, fade_out, duration, tempo, direction, run_order, propagation, x_offset, y_offset, x_frequency, y_frequency, x_phase, y_phase, fixtures[{fixture, head, mode, direction, start_offset}]` |
| `chaser.state` | `id, name, fade_in, fade_out, duration, fade_in_mode, fade_out_mode, duration_mode, direction, run_order, tempo, lead, steps[{scene, name, fade_in, hold, fade_out}]` |
| `matricks.preview` | `steps[levels[fixture]]` (0–255 por fixture original, um vetor por passo) |
| `cue.generated` | `chaser, name, bound?, generated` (slot da célula vinculada; `null` = não vinculado; `generated` = veio do Matricks) |
| `efx.created` | `id, name` (EFX vazio criado; a UI abre o editor) |
| `efx.trail` | `id, members[{fixture, head, points[[x, y]]}]` (trajetória do padrão, um ciclo) |
| `rgbmatrix.map` | `id, phase, width, height, pixels[]` (ARGB em ordem de leitura) |
| `widgets.list` | `width, height, widgets[]` (layout da VC clássica) |
| `widget.button` / `widget.slider` | `id, state\|value` (0/127/255) |
| `widget.speed_dial` | `id, ms, factor` |
| `widget.frame` | `id, page` |

### Console (pools, programmer, bancadas)

| Evento | Campos |
|---|---|
| `groups.list` | `groups[{id, name, fixtures[], size{x,y}, heads[{x,y,fixture,head}], master, matrix}]` (heads = posição de cada head na grade; `matrix` = geometria + RGB: aceita RGBMatrix animada) |
| `group.master` | `id, value` |
| `palettes.list` | `palettes[{id, type, name, value}]` (valor cru; `#rrggbb`/`#rrggbbwwaauv`) |
| `programmer.state` | `selection[], values[{fixture, channel, value}], origin` (id da cena carregada ou `null`), `active_edit_target` (última cena disparada pelo operador — alvo do UPDATE rápido, E1), `effect` (efeito inline do E7 ou `null`), `blind` (issue 20), `fixture_values[{fixture, dimmer, red, green, blue, white, pan, tilt}]` (valores semânticos do drawer — pan/tilt em graus; `null` = a fixture não tem o canal ou não há valor; issue 30), `attribute_pages[{group, attributes[{attribute, label, unit, values[{fixture, head, value}]}]}]` (páginas por feature group só com os atributos da seleção; `unit` = `degrees`/`percent`) |
| `locate.state` | `fixtures[]` |
| `console.list` | `pages[{id, name, cells[{slot, function}]}]` (slots 0-based; ausente = célula vazia; `name` é a extensão do wizard, vazio = página numerada), `shortcuts[{key, function}]` (atalhos de teclado do console), `faders[{slot, function, group, mode, value}]` (faders de playback; `function` é `null` em Group Master, `group` só no modo `group`; `value` é runtime) |
| `console.fader` | `slot, value` (movimento de um fader de playback) |
| `scene_wizard.state` | `fixtures`, `without_def[]` (sem `.qxf`), `ungrouped[]`, `groups[{id, name, fixtures, looks[{category, name}], matrix, without_def[]}]`, `suggested_groups[]` (quando não há grupos), `scripts[]` (RGBMatrix disponíveis em `--scripts`) |
| `rgbmatrix.scripts` | `scripts[]` (RGBMatrix em `--scripts`), `matrices[{id, name, group, script}]` (matrizes existentes no show) |
| `rgbmatrix.created` | `id, name, group, script, created` (`created=false` quando reusou a matriz existente) |
| `output.state` | `outputs[{universe, transmitting, hz}]` (status real das saídas, ~1 Hz — issue 18) |

### Patch e monitor

| Evento | Campos |
|---|---|
| `fixtures.list` | `fixtures[{id, name, universe, address, channels, mode, manufacturer, model}]` |
| `patch.list` | `universes[{universe, name, plugin, output_ip, output_uni, transmit_mode}]` |
| `fixture_defs.list` | `defs[{manufacturer, model, modes[{name, channels}]}]` |
| `fixture_def.state` | `def{source?, manufacturer, model, type_name, channels[{name, preset?, default?, group?, colour?, byte?, capabilities[{name, preset?, min, max}], channel_type?}], modes[{name, channels[], heads[[]], pan_max?, tilt_max?}]}` |
| `fixture_def.meta` | `types[], presets[{name, group, colour}], groups[], colours[], capability_presets[], fixtures_dir` |
| `channels.values` | `universe, from, values[]` (pós-GM; uma vez ou no stream do `subscribe`) |

## Exemplo de conversa

```jsonc
// UI → engine
{"cmd":"hello","token":"openlights-dev","protocol":1}
{"cmd":"query.functions"}
{"cmd":"function.set_status","id":2,"status":"running"}
{"cmd":"subscribe","channels":[0],"channels_hz":10}

// engine → UI
{"event":"welcome","protocol":1,"role":"control"}
{"event":"ack","command":"query.functions","tick":1042}
{"event":"functions.list","functions":[{"id":2,"name":"MiniLED BLUE","kind":"Scene","running":false}]}
{"event":"ack","command":"function.set_status","tick":1043}
{"event":"function.state","id":2,"running":true}
{"event":"channels.values","universe":0,"from":0,"values":[0,0,255,0,0,0,0,0]}
```

## Adicionar um comando/evento novo

1. **`src/schema.rs`**: variante no `enum Command` com `#[serde(rename = "área.ação")]`
   + braço no `name()` (+ `is_read_only()` se for consulta); se houver evento,
   variante no `enum Event` e os structs de payload.
2. **`src/dispatch.rs`**: o braço em `apply_command_ctx` — muta o runtime
   (`timer...`) e/ou emite eventos; para editar o documento,
   `context.request = Some(ProjectRequest::Edit(EditRequest::Novo { .. }))`.
3. **`apps/cli/src/lib.rs`**: se editar documento, o braço em `apply_edit`
   (mutação no `Workspace` + `reload_*` + `set_project_dirty(true)` + eventos).
4. **`ui/src/protocol.ts`**: união `Command`/`Event`.
5. **`ui/src/store.ts`**: reduzir o evento (se houver).
6. **Documentar aqui** (o teste de completude cobra) e cobrir com testes:
   `cargo test -p openlights-protocol` e `npm --prefix ui test`.

## Para praticar

```bash
# engine headless (sem a janela); imprime a porta
cargo run -p openlights-cli -- serve --project packages/engine/testdata/Legacy.qxw \
  --fixtures packages/engine/testdata --scripts packages/engine/testdata --operate \
  --commands /tmp/cmds.jsonl
```

```js
// node /tmp/probe.mjs — conversa crua com o engine
const ws = new WebSocket("ws://127.0.0.1:9765");
const send = (cmd) => ws.send(JSON.stringify(cmd));
ws.onmessage = (m) => console.log(JSON.parse(m.data));
ws.onopen = () => send({ cmd: "hello", token: "openlights-dev", protocol: 1 });
// depois do welcome: send({ cmd: "query.functions" }), function.set_status, subscribe...
```

⚠️ Com o app aberto, o app é o `control` e o seu script entra como `observer`
(só consultas). Use o engine headless, ou conecte antes de abrir o app.
No app, DevTools → **Network → WS** mostra a conversa ao vivo.
