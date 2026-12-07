# 05 — Lacunas do VC atual do Open Lights

> Ticket: [05-lacunas-open-lights.md](../issues/05-lacunas-open-lights.md) · Data: 2026-11-17 · Status: fatos levantados
>
> **Método**: leitura estática do código do repo (UI, protocolo, engine, testes, fixtures). Nada foi executado (nem app, nem `cargo test`, nem `vitest`); nenhum arquivo além deste e do `## Answer` do ticket foi tocado. O fork não foi reaberto — a comparação usa a semântica já fixada em `.scratch/construcao/notes/f11-semantica-vc.md` (citada como **f11**) e as perguntas dos tickets 02–04.
>
> **Legenda**: ✅ existe e funciona · 🟡 existe parcial/diverge · ❌ não existe. "Destino" = mapa (`map.md`) + tickets 02–04.

---

## 0. Gist

1. A VC atual é uma **tela de operação read-mostly**: o engine entrega um layout achatado (`widgets.list`) e a UI desenha geometria + 5 tipos (frame/soloframe, button, slider, speeddial, label) e manda `press`/`release`/`set_value`/`preset`.
2. **Edição = arrastar + renomear**. Não há criação, remoção, duplicação, seleção múltipla, resize, grid/snap, alinhamento, z-order, clipboard, undo nem inspetor. O menu de contexto lista o Edit menu do QLC inteiro, mas quase tudo está `disabled` (`ui/src/ContextMenus/VCContextMenu.tsx:52-127`).
3. **7 dos 14 tipos não têm nem render nem engine**: CueList, XYPad, Animation, Clock, AudioTriggers, Button Matrix e Slider Matrix caem no fallback `kind: "other"` (`packages/protocol/src/layout.rs:108-117`, `ui/src/screens/VirtualConsole.tsx:161-166`) e são ignorados no engine (`packages/engine/src/vc.rs:183`).
4. Mesmo nos tipos suportados, o **modelo de propriedades é raso**: `WidgetInfo` tem 28 campos, mas não expõe flash Override/ForceLTP, StopAll fade, intensity adjust, páginas por widget, `PagesLoop`, enable/disable, ícone, limites do dial, valor dos presets nem todas as funções do SpeedDial (`packages/protocol/src/layout.rs:10-47`).
5. **Operação**: Level/Playback/GlobalTransition, Toggle/Flash e SpeedDial (set/preset) funcionam; **Submaster é inerte**, botão Blackout/StopAll é inerte, `tap/mult/div/reset` do SpeedDial devolvem erro, não há exclusividade de SoloFrame, páginas não filtram input, disable/visible não existem no runtime.
6. **Dois bugs de parsing atingem o `.qxw` real**: o SpeedDial e o Slider Playback só leem a função quando ela vem em `ID="…"`, mas o QLC grava o id como texto (`<Function …>4</Function>`); no corpus, o dial 9 e o slider 10 ficam sem função no engine (`packages/engine/src/vc.rs:388-395, 449-468` vs `packages/engine/testdata/Legacy.qxw:499, 536-538`).
7. **Protocolo**: comandos de operação e 3 comandos de edição de VC (`vc.set_geometry`, `vc.set_caption`, `vc.set_function`) existem; falta todo o resto do contrato de edição (add/delete/duplicate/style/pages/z-order/grid/key/appearance) e faltam modos do GM. Eventos de widget só saem **em reação a comando** — não há push periódico, então Monitoring/páginas mudadas por tick não chegam à UI (`apps/cli/src/lib.rs:202-214`).
8. **XML**: a VC é preservada opaca e byte-estável (`packages/engine/src/workspace.rs:9-18, 117-138, 339-345`); as edições mutam o `Element` no lugar. O round-trip é canônico (indentação de 1 espaço, comentários/whitespace descartados), não preserva formatação (`packages/engine/src/xml.rs:61-98, 143-189`).
9. **Testes**: há boa cobertura de operação no engine (V1–V7, GM, páginas, Design/Operate) e de render do corpus (24 widgets); não há teste de Submaster, Blackout/StopAll por botão, tap/mult/div/reset, páginas na UI, edição além de geometry/caption/function, nem de nenhum dos 7 tipos ausentes.
10. O destino (biblioteca M2 + canvas + inspetor M3 + toolbar) exige **muito mais contrato do que o atual**: a lacuna maior não é desenhar os tipos, é o **modelo de edição e de propriedades** (tickets 07/09/10/13).

---

## 1. UI hoje

### 1.1 Composição da aba

`ui/src/App.tsx:56-105` — o header global tem marca, abas (VC/Simple Desk/Monitor/Editores), status da conexão, nome do projeto, Design/Operate, Blackout, Panic e um slider de GM 0–255. **Não há toolbar de edição, biblioteca, inspetor, dock de GM separado, seletor de página, load/save, fade-and-stop-all nem modo foco** (`App.tsx:86-104`; `rg` por `load_project`/`save_project` na UI só acha o tipo em `protocol.ts:157-158`).

`ui/src/screens/VirtualConsole.tsx:86-107` — a aba é: um botão local "editar VC" no canto (`:88-92`) e um `.canvas` com tamanho do `<Properties><Size>` (`:93-104`). O `.vc` centraliza e esconde overflow (`ui/src/styles.css:43-47`).

### 1.2 Layout e escala

- `scale` é calculado em `:17-27` (`min(width/canvas.w, height/canvas.h)`) mas **não é aplicado**: o canvas usa `transform: scale(100%)` fixo (`:98`). O `scale` só serve para converter o delta do arraste (`:54-55, 65-66`). Em janela menor que 1920×1080 o canvas é cortado pelo `overflow: hidden` do `.vc`; não há zoom/pan/fit.
- A árvore é reconstruída por `parent` (`:29-37`) e renderizada recursivamente (`:39-59`). A ordem de pintura é a ordem do array (ordem do XML), sem `z-index`.
- Frames são `position: absolute` dentro do canvas; filhos são absolutos dentro do frame (`styles.css:48-53`). `FrameStyle` vira classe `sunken|raised|none` (`VirtualConsole.tsx:144`; `styles.css:49-51`).

### 1.3 Widgets renderizados

| Renderer | Linhas | O que desenha | Lacunas visíveis |
|---|---|---|---|
| `frame`/`soloframe` | `:140-152` | caixa, borda por estilo, header se `show_header`, filhos | sem página (renderiza todos os filhos), sem enable/disable, sem colapso, sem página atual |
| `button` | `:182-217` | `<button>` com legenda, classes `value-inactive|monitor|active`, `background` | sem ícone, sem estado disabled/flash distinto, sem `Intensity`, sem cantos/estilo |
| `slider` | `:219-247` | `<input type=range 0..255>` vertical + valor + legenda | ignora `widget_style` (knob), `inverted`, `low_limit/high_limit`; modo Submaster mostra 0; GlobalTransition mostra 0 (ver §1.4) |
| `speeddial` | `:249-286` | valor `ms`, `×factor`, range 0..10000, botões de preset | sem min/max do `<AbsoluteValue>`, sem tap/mult/div/reset, sem `Value` do preset (só id/nome/factor), sem mais de uma função |
| `label` | `:159-160` | texto centralizado | sem aparência (foreground/font) |
| outros | `:161-166` | caixa tracejada `.other` com a legenda | todos os 7 tipos ausentes + desconhecidos |

Não há render de: CueList, XYPad, Animation, Clock, AudioTriggers, Button Matrix, Slider Matrix e GM como widget (o GM é slider no header, `App.tsx:95-104`).

### 1.4 Interações de operação

- **Botão**: `pointerdown` → `widget.press`; `pointerup`/`pointerleave` → `widget.release` (`:204-211`). O estado vem de `state.buttons` (0/127/255, `:195-196`; `store.ts:29`).
- **Slider**: `input` → `widget.set_value` 0–255 (`:235-242`). O valor exibido vem de `state.sliders[id]`, que o engine devolve **0 para Submaster e GlobalTransition** (`packages/protocol/src/dispatch.rs:895-901`), então esses dois modos ficam travados em 0 na tela mesmo operando.
- **SpeedDial**: range → `widget.set_value` em ms (`:269-276`); botões de preset → `widget.preset` (`:277-283`). Não há botão de tap, mult, div, reset (embora o comando exista para tap/apply, `protocol.ts:151`).
- **Frame**: **nenhuma interação** — `frame.set_page/next/prev` existem no schema (`packages/protocol/src/schema.rs:35-40`) mas a UI nunca envia, e o `state.frames` (`store.ts:32, 165-166`) nunca é lido.
- **Design/Operate**: a UI só troca o modo global (`App.tsx:72-85`); a tela da VC **não reage ao modo** — o toggle "editar VC" é estado local independente (`VirtualConsole.tsx:14`), e em Play/Operate continua possível entrar em edição. Tensão já registrada no ticket 06.
- **Teclado**: nenhum handler; `key` do widget chega em `WidgetInfo.key` mas não é usado (`layout.rs:43-44`; nenhuma referência na UI).

### 1.5 Modo de edição (o que existe)

`editing` local (`VirtualConsole.tsx:14`), ligado pelo botão `:88-92`:

- **Arrastar**: `pointerdown` no widget inicia `drag` (`:48-57`), `pointermove` no container envia `vc.set_geometry {id,x,y,width,height}` **a cada movimento** (`:61-77`), sem throttle nem commit no release. Não há resize, guias, grid, snap, Alt, nudge, seleção múltipla nem rubber band.
- **Renomear**: duplo clique → `prompt()` → `vc.set_caption` (`:131-137`; `VCContextMenu.tsx:45-50`).
- **Sem** criação, remoção, duplicação, cópia/colar, z-order, alinhamento, distribuição, mesmo tamanho, undo/redo, páginas, estilo, função, tecla, ícone.
- Ao arrastar um widget de um Frame, o `parent` não muda (não há reparent); `vc.set_geometry` só escreve `WindowState`.

### 1.6 Menu de contexto

`ui/src/ContextMenus/VCContextMenu.tsx` monta o Edit menu do fork + submenus custom, porém **quase tudo `disabled`**:

- Desfazer/Refazer, Recortar/Copiar/Colar/Apagar, Propriedades — `:54-62`.
- Renomear — único item habilitado com widget (`:63-65`).
- Fundo/Primeiro plano/Fonte/Moldura/Ordem de sobreposição/Alinhar/Tamanho/grade/foco/Exibir — `:67-110`.
- Adicionar (14 itens) — `:112-122`; aparece só quando o widget aceita filhos (`allow_children`, `:115`).
- Ícone — `:123-126`, só para botão.
- O menu só abre em modo edição (`VirtualConsole.tsx:101`), com `props.widget` = widget clicado ou `null` no fundo (`:79-84`; `contextMenusTypes.ts:3-6`).

### 1.7 Estado no store

`store.ts:17-42` guarda: modo, blackout, GM, `globalTransitionMs`, projeto (path/dirty), canvas, widgets, funções, `buttons/sliders/dials/frames`, `running`, canais, estados de editores, fixtures/patch/defs. Redução em `:94-189`.

- `frames` e `globalTransitionMs` são **estado morto** hoje: nenhum componente lê (`rg` na UI).
- `projectDirty` é exibido no header (`App.tsx:67-70`), mas não há botão de salvar.
- `state.mode` só é usado no header; a VC não filtra por modo.

### 1.8 Campos do `WidgetInfo` que a UI ignora

`foreground`, `font`, `inverted`, `low_limit`, `high_limit`, `pages`, `page`, `disabled`, `allow_children` (só o menu usa), `show_header` (frame usa), `widget_style`, `visible` (usa), `key`. Ou seja: o protocolo já entrega mais do que a tela desenha — mas ainda **muito menos** do que o inspetor do ticket 03 vai precisar.

---

## 2. Protocolo

### 2.1 Comandos existentes

`packages/protocol/src/schema.rs:18-187` (união TS equivalente em `ui/src/protocol.ts:143-189`).

| Domínio | Comandos | Estado |
|---|---|---|
| Funções | `function.set_status`, `function.delete`, `function.rename`, `function.set_speed` | ✅ (paused → erro) |
| VC operação | `widget.press`, `widget.release`, `widget.set_value`, `widget.preset`, `widget.speed_dial`, `frame.set_page`, `frame.next_page`, `frame.prev_page` | ✅ no engine; UI só usa press/release/set_value/preset |
| VC edição | `vc.set_geometry`, `vc.set_caption`, `vc.set_function` | 🟡 só estes três |
| Engine | `engine.blackout`, `engine.stop_all`, `engine.fade_and_stop_all`, `engine.set`, `engine.load_project`, `engine.save_project` | ✅ engine; UI não usa fade-and-stop-all/load/save |
| GM | `grandmaster.set` | 🟡 valor sim; **sem comando para `ChannelMode`/`ValueMode`** |
| Queries | `query.state`, `query.widgets`, `query.functions`, `query.channels`, `query.scene`, `query.rgbmatrix`, `query.fixtures`, `query.patch`, `query.fixture_defs` | ✅ |
| Outros | simpledesk, fixtures/patch, scene/rgbmatrix, dmxdump | fora do escopo do VC |

**Drift Rust ↔ TS**: `ui/src/protocol.ts:143-189` não declara `engine.fade_and_stop_all`, `frame.next_page` nem `frame.prev_page` (existem no Rust em `schema.rs:37-40, 47-48`).

### 2.2 Eventos existentes

`schema.rs:281-389` / `protocol.ts:121-141`:

- `welcome`, `ack`, `error`
- `state` (snapshot completo: modo, blackout, GM, `global_transition_ms`, universos, running, buttons/sliders/speed_dials/frames, projeto)
- `engine.state` (modo, blackout, GM, `global_transition_ms`)
- `widgets.list`, `functions.list`, `function.state`
- `widget.button` (0/127/255), `widget.slider`, `widget.speed_dial`, `widget.frame`
- `channels.values`, `project.state`, `scene.state`, `rgbmatrix.state`, `rgbmatrix.map`, `fixtures.list`, `patch.list`, `fixture_defs.list`

**Divergências vs f11 §7** (fatos, decisão fica para o ticket 07):

- f11 pede `widget.state {id, …}`; o implementado usa **quatro eventos separados** por tipo.
- Não há evento de **modo do GM** (`gm_channel_mode`/`gm_value_mode`) em `engine.state` nem em `state`.
- Eventos de widget são emitidos **só como resposta ao comando** (`dispatch.rs:183-298`); não há broadcast periódico de estado. Mudança de estado por tick (Monitoring, função iniciada por outro widget/chaser) não chega à UI até o próximo `query.state` ou press. O único stream periódico é `channels.values` (`apps/cli/src/lib.rs:227-241`).
- `engine.set` emite `FunctionState { running: true }` para todas as funções rodando (`dispatch.rs:327-329`), mas não emite `running: false` ao voltar para Design (Design não para funções, f11 §1.3).

### 2.3 `WidgetInfo` (campos e lacunas)

`packages/protocol/src/layout.rs:10-47`:

```
id, kind, caption, parent, x, y, width, height, visible,
frame_style, background, foreground, font,
action, function, slider_mode, widget_style, inverted,
low_limit, high_limit, pages, page, disabled,
allow_children, show_header, key, presets[id,name,factor]
```

Não há:

- Botão: `flash_overrides` (Override), `flash_force_ltp` (ForceLTP), `stop_all_fade`, `intensity_adjust`/`startup_intensity`, ícone.
- Slider: `value`/`playback_value` (só evento), `click_and_go_type`, `value_display_style`, `monitor`, `override_reset`, `level_channels` (pares fixture/canal).
- SpeedDial: `min/max` do `<AbsoluteValue>`, `visibility`, `presets[].value`, **lista de funções controladas** (o campo `function` é só a primeira), multiplicadores por atributo.
- Frame: `pages_loop`, `current_page` como estado inicial separado, page shortcuts, `page` **por widget** (só existe a página do frame), `show_enable_button`, `collapsed`, `allow_resize`, `enable_source`.
- Todos: `z`/ordem explícita, `input`, feedback, `icon`, aparência detalhada (background image, font), `multipage` de fato (corpus não tem).

`kind` mapeia só 7 valores; o resto vira `"other"` (`layout.rs:108-117`).

### 2.4 Leitura do XML pelo layout

`layout.rs:64-101` lê `<Properties><Size>`, o frame raiz sem `ID` como nível 0, e widgets diretos na raiz. `parse_widget` (`:103-230`) recorre só em `frame|soloframe` (`:220-229`). É a base reaproveitável para o inspetor/biblioteca, mas é **somente leitura e sem tipos**.

---

## 3. Engine — operação

### 3.1 Modelo

`packages/engine/src/vc.rs`:

- `ButtonAction {Toggle, Flash, Blackout, StopAll}` (`:12-18`), `ButtonState {Inactive, Monitoring, Active}` (`:22-27`), `VcButton` (`:29-38`).
- `SliderMode::{Level{low,high,value,channels}, Playback{function}, Submaster, GlobalTransition}` (`:41-56`); `VcSlider` com `intensity`, `playback_value`, contadores (`:58-72`).
- `VcFrame {id, pages, current_page}` (`:85-90`).
- `VcSpeedDial` com `value` (ms), `factor`, presets e funções (`:111-121`); `SPEED_MULTIPLIERS` (`:92-94`).
- `VirtualConsole { buttons, sliders, speed_dials, frames, labels: usize }` (`:139-146`).
- `from_element/walk` (`:148-185`): **Frame/SoloFrame → mesma `VcFrame`**; Button, Slider, SpeedDial; Label só conta; **todo o resto é ignorado** (`:183`).

### 3.2 O que opera

`packages/engine/src/mastertimer.rs`:

| Operação | Ref | Estado |
|---|---|---|
| Level escreve canais (fader próprio, fade 0, clamp Low/High, LTP AutoRemove) | `vc.rs:244-299`; `mastertimer.rs:669-672` | ✅ |
| Playback: start/stop + intensidade (contador de 5) | `mastertimer.rs:648-668` | ✅ (parse do XML quebrado, §3.4) |
| GlobalTransition: `ms = value*5000/255` no `Doc` | `mastertimer.rs:730-743` | ✅ (mas a UI mostra 0) |
| Toggle/Flash de botão | `mastertimer.rs:746-813` | ✅ com divergências (§3.3) |
| Estados do botão por tick | `mastertimer.rs:695-723` | 🟡 |
| SpeedDial set/preset/apply | `mastertimer.rs:818-921` | ✅; `tap` é no-op (`:853-854`), mult/div/reset → erro (`dispatch.rs:255-257`) |
| Páginas | `mastertimer.rs:1073-1078` | 🟡 só guarda o número |
| GM valor | `mastertimer.rs:1029-1035` | ✅ |
| GM modos | `mastertimer.rs:1037-1048` | 🟡 API existe, **nenhum comando/load chama** |
| Blackout / stop_all / fade_and_stop_all | `mastertimer.rs:1052-1071` | ✅ no engine |
| Submaster | `vc.rs:237`; `mastertimer.rs:651-668` | ❌ inerte (teste em `:1397-1412` assume isso) |

### 3.3 Divergências de operação vs f11

Fatos que afetam o aceite (não são decisão de produto):

1. **Submaster não propaga intensidade**: `intensity` nasce 1.0 e nunca muda (`vc.rs:401`); não existe `adjustIntensity` em Frame nem ligação slider→pai. f11 §2 exige que o Submaster ajuste filhos diretos/recursivos.
2. **Botão Blackout/StopAll é inerte**: `vc_press` casa as ações e não faz nada (`mastertimer.rs:786-787`, comentário "fatia 2b"). O `widget.press` devolve estado 0 e a UI não vê efeito.
3. **Toggle em Monitoring para a função**: `vc_press` testa `is_running` e para; o fork só para se o estado for `Active` e não for `startedAsChild` (f11 §3.1/§3.4). Não há noção de `startedAsChild`.
4. **Flash de cena já rodando cria segunda instância**: `start_flash` clona o template e empurra em `flashing` sem checar `is_running` (`mastertimer.rs:440-475`). No fork, o flash de uma cena já rodando usa o fader existente e **não** cria fader de flash (f11 §3.2).
5. **SoloFrame não tem exclusividade**: `parse_frame` é idêntico para `Frame` e `SoloFrame` (`vc.rs:409-425`); não há `notifyFunctionStarting`.
6. **Páginas não filtram input**: `vc_set_page` só grava `current_page` (`mastertimer.rs:1073-1078`); qualquer widget de qualquer página aceita `widget.press` pelo id. O fork desabilita/esconde os das outras páginas (f11 §1.4).
7. **`Disabled` e `Visible` não existem no runtime**: `vc.rs` não lê nenhum dos dois; um widget oculto/desabilitado continua operável por id.
8. **`PagesLoop` não é lido**: `frame.next_page` sempre dá a volta (`dispatch.rs:275-298`).
9. **Fade-and-stop-all**: implementado como no fork (`mastertimer.rs:1064-1071`), inclusive o quirk do `postRun` documentado em f11 §6; não verificado no oráculo.

### 3.4 Bugs de parsing contra o XML real (importante)

O QLC grava a função do **SpeedDial** e do **Slider Playback** como **texto**:

- `<SpeedDial …><Function FadeIn="0" FadeOut="0" Duration="6">4</Function>` (`packages/engine/testdata/Legacy.qxw:499`; idem `:567`, `:610`).
- `<Playback><Function>4294967295</Function></Playback>` (`Legacy.qxw:536-538`; idem `NewProject.autosave.qxw:69-70`).

O engine lê **somente** `ID="…"`:

- `parse_speed_dial`: `function.attr("ID")?.parse()` (`packages/engine/src/vc.rs:449-468`).
- `parse_slider` (Playback): `function.attr("ID")` (`packages/engine/src/vc.rs:388-395`).

Consequência: no `Legacy.qxw`, o dial 9 fica com `functions: []` e o slider Playback fica com `u32::MAX` — `apply_speed_dial` não faz nada e o slider não controla função. Os testes V2/V5 passam porque usam XML sintético com `ID` (`mastertimer.rs:1419`, `dispatch.rs:1026`). O `layout.rs` já aceita as duas formas (`:176-186`), então a UI mostra a função que o engine não opera. `vc_set_function` grava **texto** no Playback (`edit.rs:904-913`), mantendo a inconsistência após reload (só o runtime em memória é atualizado por `vc_set_widget_function`, `mastertimer.rs:971-987`).

---

## 4. Engine — edição e XML

### 4.1 Workspace

- `Workspace` guarda `virtual_console: Option<Element>` **opaco** (`workspace.rs:9-18`); o load copia o elemento cru (`:100`) e o save o devolve na mesma posição, depois do `<Engine>` (`:117-138`).
- Round-trip: teste de segunda escrita byte-estável em `Legacy.qxw`, `test-patch.qxw` e `NewProject.autosave.qxw` (`workspace.rs:338-345`).
- `xml.rs` preserva ordem de atributos/filhos, mas **normaliza**: indentação de 1 espaço, tags vazias autofechadas, whitespace puro descartado, comentários/CDATA tratados como texto ou ignorados (`xml.rs:7-20, 61-98, 143-189`). Não há preservação de formatação original.

### 4.2 `edit.rs` — só três mutações de VC

`packages/engine/src/edit.rs:780-938`:

| Função | Ref | O que faz |
|---|---|---|
| `widget_mut` | `:782-797` | acha qualquer elemento com `ID` dentro da VC |
| `window_state_mut` | `:799-817` | acha/cria `<WindowState>` (insere no índice 0, antes de `<Appearance>` se faltar) |
| `vc_set_geometry` | `:820-839` | grava `X/Y/Width/Height`, largura/altura mínimas 8 |
| `vc_set_caption` | `:841-849` | grava `Caption` sem validação |
| `vc_set_function` | `:852-930` | valida a função; botão `<Function ID>`, slider `<Playback><Function>texto</Function>`, SpeedDial `<Function ID>` (só a primeira) |

O host aplica e devolve `widgets.list` (`apps/cli/src/lib.rs:460-491, 788-801`); `VcSetFunction` também atualiza o runtime em memória (`lib.rs:482-488`). `MasterTimer::reload_vc` existe (`mastertimer.rs:966-969`) mas **não tem chamador** — não há add/delete hoje.

Teste: `edit.rs:1225-1257` cobre geometry/caption/function do botão e do slider Playback.

### 4.3 O que não existe no modelo de edição

- Criar/apagar/duplicar widget; alocar ID; defaults por tipo.
- Copiar/colar; agrupar/desagrupar; reparent.
- Aparência (cores, fonte, fundo, moldura), ícone, `WidgetStyle` (knob), `InvertedAppearance`.
- Modo do slider, Low/High, canais Level, função do SpeedDial (múltiplas), presets, min/max.
- Ação do botão, Override/ForceLTP, Intensity/Adjust, StopAll fade, tecla, input/feedback.
- Multipage (PagesNum/CurrentPage/PagesLoop/Page por widget), enable/disable, `EnableSource`.
- z-order, grid/snap/VC settings (`<Grid>`, `<GrandMaster>`), dirty por operação (só `set_project_dirty(true)` genérico).
- Undo/redo/clipboard (ticket 13).
- Nenhum comando `vc.add/delete/duplicate`.

---

## 5. Testes e fixtures existentes

### 5.1 Rust

| Arquivo | Cobertura |
|---|---|
| `packages/protocol/src/layout.rs:247-292` | `parses_legacy_vc_tree`: 24 widgets (18 button, 3 dial, 2 frame, 1 slider), frame 0, botão 1 (flash/função 15), dial 9 (6 presets, 2x=factor 2), slider 10 (GlobalTransition, 0–255), geometria > 0 |
| `packages/engine/src/mastertimer.rs:1110-1660` | V1 Level clamp/escrita (`:1263`), V2 Playback (`:1295`), V3 flash LTP/HTP (`:1337`), V4 toggle (`:1244`), V5 SpeedDial Factor (`:1416`), V6a blackout (`:1450`), V6b GM Reduce/Limit (`:1469`), V6c páginas + fade-and-stop (`:1493`), V7 GlobalTransition (`:1316`), estados do botão (`:1376`), no-function/Submaster inertes (`:1399`), Design/Operate (`:1516`) |
| `packages/protocol/src/dispatch.rs:963-1473` | press/release + eventos, set_value slider/dial, queries, modo, edição (requests), fixtures |
| `packages/engine/src/edit.rs:940-1258` | scene values/create/delete/rename, RGBMatrix, fixtures, **VC geometry/caption/function** |
| `packages/engine/src/workspace.rs:296-390` | load do corpus, segunda escrita byte-estável, overlap, migração, elementos desconhecidos |
| `packages/engine/src/xml.rs:217-245` | round-trip estável, autofechamento |

### 5.2 UI (Vitest + jsdom)

| Arquivo | Cobertura |
|---|---|
| `ui/src/screens/VirtualConsole.test.tsx` | render frame/button/slider/dial/fallback; press/release; preset; set_value; menu de contexto + renomear (4 testes) |
| `ui/src/screens/screens.test.tsx:44-67` | render do corpus real (`legacy-layout.json`): 18 botões, 2 frames, 3 dials, 1 slider, 10 presets, estado active |
| `ui/src/store.test.ts` | redução de `state`, eventos de widget, layout, canais |

### 5.3 Fixtures

- `ui/src/fixtures/legacy-layout.json` — 24 widgets extraídos do `Legacy.qxw` (18 button, 3 speeddial, 2 frame, 1 slider), usado só por `screens.test.tsx:4, 21-26`.
- `packages/engine/testdata/Legacy.qxw` — VC em `:350-738`: 2 frames, 18 botões, 3 dials, 1 slider; `<Properties>` com Size/Grid/GrandMaster em `:731-736`.
- `packages/engine/testdata/NewProject.autosave.qxw` — slider Playback real com função textual (`:58-70`).
- Nenhum fixture com CueList, XYPad, Animation, Clock, AudioTriggers, matrizes ou Label; **Label também não tem teste**.

### 5.4 O que não tem teste

Submaster; botão Blackout/StopAll; `tap/mult/div/reset`; render de páginas/disabled; operação com o XML real do dial 9/slider Playback; drag/resize/seleção/undo/add/delete; teclado; blackout por botão; GM modos vindos do XML; os 7 tipos ausentes; edição de estilo/páginas/z-order.

---

## 6. Matriz de lacunas — 14 tipos

Colunas: **Render** (UI) · **Opera** (engine) · **Edita** (comando → `edit.rs`) · **Dados** (`WidgetInfo`) · **Teste**.

| # | Tipo | Render | Opera | Edita | Dados | Teste | Falta para o destino |
|---|---|---|---|---|---|---|---|
| 1 | **Button** | ✅ `VirtualConsole.tsx:182-217` | 🟡 Toggle/Flash ✅; Blackout/StopAll ❌ (`mastertimer.rs:786-787`); Monitoring/startedAsChild 🟡 | 🟡 caption/geometry/function (`edit.rs:841-930`) | 🟡 sem Override/ForceLTP/StopAll/intensity/icon | 🟡 V3/V4; sem Blackout/StopAll | ação, flags de flash, intensity, ícone, key, disabled, propriedades completas (ticket 03/10) |
| 2 | **Slider** | 🟡 `:219-247` (sempre horizontal, sem knob/inverted/limites) | 🟡 Level/Playback/GlobalTransition ✅; **Submaster ❌**; parse do Playback real quebrado (§3.4) | 🟡 caption/geometry/function | 🟡 sem valor, canais Level, monitor/override, click-and-go | 🟡 V1/V2/V7; sem Submaster | modo, Low/High, canais, Submaster, estilos, valores, inspector |
| 3 | **SpeedDial** | 🟡 `:249-286` (ms/factor/presets; sem tap/mult/div/reset, min/max) | 🟡 set/preset ✅; **tap no-op**, mult/div/reset erro; parse do corpus quebrado (§3.4) | ❌ (só `vc.set_function`, que não atualiza o runtime do dial) | 🟡 1 função só, sem `value` do preset nem min/max | 🟡 V5 sintético; não cobre corpus | múltiplas funções/multiplicadores, factor UI, tap, presets com valor, min/max, `visibility` |
| 4 | **Frame** | 🟡 `:140-152` (sem páginas, sem enable) | 🟡 páginas só armazenadas; sem filtro de input | 🟡 caption/geometry; **sem add child** | 🟡 `pages/page` sem loop/shortcuts/`show_enable_button` | 🟡 V6c só engine | páginas reais na UI, enable/disable, add child, colapso, resize |
| 5 | **SoloFrame** | 🟡 igual a Frame (`:141`) | ❌ sem exclusividade (`vc.rs:159`) | 🟡 igual a Frame | 🟡 idem | ❌ | exclusividade solo no engine + estado visual |
| 6 | **Label** | ✅ `:159-160` | ➖ (só contagem, `vc.rs:182`) | 🟡 caption/geometry | 🟡 sem aparência | ❌ | aparência/fonte, edição de texto inline |
| 7 | **CueList** | ❌ fallback `:161-166` | ❌ (`vc.rs:183`) | ❌ | ❌ `kind:"other"` | ❌ | engine de cue stack (F3) + UI (ticket 15) |
| 8 | **XYPad** | ❌ | ❌ | ❌ | ❌ | ❌ | EFX/XY (F3/F4) + UI (ticket 15) |
| 9 | **Animation** (`vcmatrix`) | ❌ | ❌ | ❌ | ❌ | ❌ | decisão: em cima do RGBMatrix (ticket 15) |
| 10 | **Clock** | ❌ | ❌ | ❌ | ❌ | ❌ | decidir se é só UI (ticket 15) |
| 11 | **AudioTriggers** | ❌ | ❌ | ❌ | ❌ | ❌ | áudio (F4) (ticket 15) |
| 12 | **Button Matrix** | ❌ | ❌ | ❌ | ❌ | ❌ | decidir matriz como frame de botões (ticket 15) |
| 13 | **Slider Matrix** | ❌ | ❌ | ❌ | ❌ | ❌ | idem |
| 14 | **Grand Master** (dock) | 🟡 slider no header (`App.tsx:95-104`), sem dock | 🟡 valor ✅; **modos ❌** (não lidos do XML nem comandados) | ❌ | 🟡 `grandmaster` + `global_transition_ms` no state | 🟡 V6b só valor | dock/visibilidade, ValueMode/ChannelMode/SliderMode, ler `<GrandMaster>` no load |

Contagem do corpus: 18 botões + 3 dials + 1 slider + 2 frames = 24 (`layout.rs:254-292`); **0** dos outros 10 tipos (Label, CueList, XYPad, Animation, Clock, AudioTriggers, matrizes, SoloFrame).

---

## 7. Matriz — modelo de edição (checklist dos tickets 02–04)

| Item do checklist | Estado no Open Lights | Ref |
|---|---|---|
| Composição da aba (toolbar, canvas, GM dock, ações) | 🟡 canvas + header global; sem toolbar/biblioteca/inspetor/dock | `App.tsx:56-105`; `VirtualConsole.tsx:86-107` |
| Design vs Operate vs live edit | 🟡 modo global; toggle de edição local independente | `App.tsx:72-85`; `VirtualConsole.tsx:14, 89` |
| Modo foco F11 | ❌ | — |
| Zoom/pan/fit/scroll | ❌; `scale` calculado e não aplicado | `VirtualConsole.tsx:17-27, 98` |
| Menu de contexto (Edit/Add/Icon), enablement | 🟡 estrutura toda, quase tudo `disabled` | `VCContextMenu.tsx:52-127` |
| VC settings (`<Properties>`, Grid, GM) | ❌ só `<Size>` é lido | `layout.rs:71-76` |
| Páginas de Frame + page shortcuts | ❌ UI; engine só guarda número | `mastertimer.rs:1073-1078` |
| Exclusividade de SoloFrame | ❌ | `vc.rs:159` |
| Criação/remoção/duplicação/IDs | ❌ | — |
| Seleção single/multi/rubber band | ❌; só o alvo do clique | `VirtualConsole.tsx:79-84` |
| Arraste | ✅ com `vc.set_geometry` a cada move | `:48-77` |
| Resize | ❌ | — |
| Guias/grid/snap/Alt | ❌ | — |
| Nudge (setas/Shift) | ❌ | — |
| Alinhar/distribuir/mesmo tamanho | ❌ (itens `disabled`) | `VCContextMenu.tsx:89-102` |
| z-order/stacking | ❌; ordem = ordem do XML | `VirtualConsole.tsx:29-59` |
| Clipboard (copy/paste/duplicate) | ❌ | — |
| Undo/redo (limite 100, hide/restore) | ❌ | — |
| Live edit / dirty / save | 🟡 dirty genérico; UI sem load/save | `lib.rs:460-491`; `App.tsx:67-70` |
| Representação XML completa da VC | 🟡 opaca preservada; sem modelo tipado | `workspace.rs:9-18`; `xml.rs:61-98` |
| Defaults por tipo | ❌ (não há create) | — |
| Bindings de teclado (`Key`) | ❌ dado trafega, ninguém usa | `layout.rs:43-44` |
| Propriedades por widget (abas Widget/Função/Entrada/Aparência/Tecla) | ❌ | — |

---

## 8. Decisões abertas (não decididas aqui)

1. **Granularidade dos eventos**: manter `widget.button/slider/speed_dial/frame` ou consolidar em `widget.state` (f11 §7)? E qual a taxa de push de estado (hoje só reativo)?
2. **Modos do GM**: comandos separados (`engine.set {grandmaster_channel_mode…}`) ou um `grandmaster.set {value, channel_mode, value_mode}`? Ler `<GrandMaster>` no load? Onde o `SliderMode` (Normal/Inverted) fica (UI)?
3. **Disable/página no runtime**: `widget.press` por id deve ser rejeitado quando o widget está em outra página/disabled (como o fork), ou o filtro fica só na UI?
4. **Submaster**: porta a semântica de intensidade dos filhos (f11 §2) ou fica fora até o engine de frames?
5. **Modelo de `WidgetInfo`**: continuar num struct plano ou partir para payload tipado por `kind` (o inspetor do ticket 10 e o contrato do 07 dependem disso).
6. **Edição**: comandos semânticos por campo (`vc.set_*`) vs patch de documento; add/delete/duplicate com ID alocado no engine; atomicidade na borda do tick (ticket 07).
7. **z-order**: ordem do XML como fonte da verdade ou campo `z` explícito?
8. **Undo**: dono (engine/documento vs UI) e semântica de hide/restore do fork (ticket 13).
9. **Páginas**: representação de `Page` por widget e `PagesLoop`; filtro na UI vs engine (tickets 03/07/11).
10. **Tipo "Knob"**: tag própria (`WidgetStyle`) vs widget comum; idem matrizes (ticket 07/15).
11. **CueList/XYPad/Animation/Clock/AudioTriggers/Matrix**: quais entram por UI-only e quais esperam engine F3/F4 (ticket 15).
12. **Parse do XML real**: corrigir SpeedDial/Playback para aceitar texto é pré-requisito de aceite no `Legacy.qxw`; decidir se o parser aceita as duas formas (como `layout.rs`) ou só a do fork.

---

## 9. Fontes

- UI: `ui/src/screens/VirtualConsole.tsx`; `ui/src/App.tsx`; `ui/src/store.ts`; `ui/src/protocol.ts`; `ui/src/ContextMenus/{VCContextMenu.tsx,ContextMenuRenderer.tsx,openContextMenu.tsx,contextMenusTypes.ts}`; `ui/src/styles.css`.
- Protocolo: `packages/protocol/src/schema.rs`, `layout.rs`, `dispatch.rs`.
- Engine: `packages/engine/src/vc.rs`, `mastertimer.rs`, `edit.rs`, `workspace.rs`, `xml.rs`.
- Host: `apps/cli/src/lib.rs`.
- Testes/fixtures: `packages/protocol/src/layout.rs` (teste), `packages/engine/src/mastertimer.rs` (testes), `packages/engine/src/edit.rs` (testes), `packages/engine/src/workspace.rs` (testes), `ui/src/screens/VirtualConsole.test.tsx`, `ui/src/screens/screens.test.tsx`, `ui/src/store.test.ts`, `ui/src/fixtures/legacy-layout.json`, `packages/engine/testdata/{Legacy.qxw,NewProject.autosave.qxw}`.
- Decisões: `.scratch/construcao/notes/f11-semantica-vc.md` (operação), `.scratch/web-version/research/06-protocolo-ui-engine.md`, `SPEC.md`, `docs/plano-de-construcao.md`, tickets 02–04 e 06–17.