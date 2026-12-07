# F2 — Programar (v1.1): editores

Type: implement
Status: done (núcleo + UI + gate; patch completo = overhaul F3 do inventário fica na F3)
Blocked by: F1.6

## Escopo

Editores de Scene e RGBMatrix (com preview por fase), edição de VC, DMX dump,
patch completo (overhaul F3 do inventário). Gate por editor no harness quando
aplicável (dump/edição via round-trip + DMX). Ref.: `docs/plano-de-construcao.md` §F2.

## Notes

- **Engine (`packages/engine/src/edit.rs`)**: mutações tipadas que preservam o XML
  (R1/R5) — `scene_create` (ID = maior+1, nome único), `scene_set_value/remove_value`
  (pares ordenados, `<FixtureVal>` some quando vazio), `function_delete/rename/set_speed`,
  `rgbmatrix_set_property/color/speed_multiplier/option` (ordem de gravação do fork:
  Speed, Direction, RunOrder, Algorithm, SpeedMultiplier, Color*, ControlMode,
  FixtureGroup, Property*; `BlendMode` é atributo), `vc_set_geometry/caption/function`
  (botão `<Function ID>`, slider `<Playback><Function>`), `fixture_set_patch`
  (universo/endereço/nome; sem validar sobreposição — o fork permite) e
  `patch_set_output` (cria `<Output Plugin="ArtNet">` + `PluginParameters`
  outputIP/outputUni/transmitMode). 20 testes no módulo.
- **Runtime recarrega por tipo** (`mastertimer.rs`): `reload_scene/reload_matrix`
  re-instanciam o template; `forget_function`; `reload_vc`; `vc_set_widget_function`;
  `preview_matrix(id, phase, step)` reusa o script (`RGBMatrix::previewMap`,
  `rgbmatrix.cpp:331-359`) com a cor do passo (`color_for_step`, como o
  `initializeDirection` do editor).
- **Protocolo**: comandos `scene.*`, `function.*`, `rgbmatrix.*`
  (incl. `set_option {tag}`, `set_speed_multiplier`, `preview {phase, step}`),
  `vc.set_*`, `dmxdump.to_scene`, `fixture.set_patch`, `patch.set_output`;
  queries `query.scene/rgbmatrix/fixtures/patch`; eventos `scene.state`,
  `rgbmatrix.state`, `rgbmatrix.map`, `fixtures.list`, `patch.list`.
  O host (`apps/cli/src/lib.rs`) aplica via `EditRequest` e recarrega.
- **UI (`ui/src/screens/Editors.tsx`)**: abas Cenas (grid por fixture × canal,
  remover valor, velocidades, rename/deletar, dump), Matrizes (opções
  modo/ordem/blend/direção, cores com remoção, propriedades do script, preview
  animado por fase em canvas) e Patch (saída Art-Net por universo + fixtures
  com nome/universo/endereço editáveis, mapa visual por universo). VC ganhou
  modo de edição (arrastar move via `vc.set_geometry`, duplo clique renomeia).
- **Verificado**:
  - `cargo test --workspace`: 145 testes.
  - `ui`: tsc + 14 testes vitest (store, VC real do corpus, Simple Desk,
    Monitor, editores de cena/matriz/patch) + build.
  - Smokes reais contra `serve` com WS: `notes/f2/smoke-edit.mjs` (criar cena,
    valor, dump, salvar, recarregar), `smoke-matrix.mjs` (opções → estado,
    cor, multiplicador, propriedade, preview 8×1, salvar com
    `ControlMode>White`/`RunMode>PingPong`/`SpeedMultiplier>2` no arquivo),
    `smoke-patch.mjs` (`patch.set_output` no universo 1 + `fixture.set_patch`
    → `query.patch`/`query.fixtures` de volta e arquivo salvo).
  - **Gate F2 PASSOU** (`notes/gate-f2/README.md`): editar pelo protocolo →
    salvar → derivar o cenário do arquivo editado → os dois engines com DMX
    idêntico (200 frames, delta máx 4, 0 divergências).
- **Patch completo (fatia final)**: `fixture.add` (definição/modo resolvidos no
  host pelo cache do `--fixtures`), `fixture.delete` (limpa valores de cena e
  heads de grupo — `Scene::slotFixtureRemoved`), `fixture.set_mode` e
  `query.fixture_defs` (lista para o diálogo); `FixtureInfo` ganhou
  manufacturer/model; a UI tem o diálogo de adicionar, o select de modo por
  fixture, o botão de apagar e a **matriz visual do universo com sobreposição
  em vermelho**. Smoke real (`smoke-patch.mjs`): 13 checks (saída, editar,
  adicionar sobreposta, modo 6ch→3ch, erros de definição/modo, apagar com
  limpeza de cena, save). **Gate do patch PASSOU** (`run-patch-gate.sh`):
  fixture sobreposta + HTP/LTP cruzados → **delta máx 0, 0 divergências**.
- **Fora do v2 (registrado)**: abas Fixtures/Groups do fork, arrastar bloco,
  renumber/repack, RDM (sem hardware na v1), Channel Groups, reload a quente de
  `.qxf` e o editor de fixture embutido (o fork mantém o editor standalone; o
  harness reusa os `.qxf` como estão — "round-trip de `.qxf` editado" só faz
  sentido com o editor).

## Comments

_(vazio)_
