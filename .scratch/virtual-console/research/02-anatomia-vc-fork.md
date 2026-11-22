# 02 — Anatomia e interações da tela VC no fork

> Ticket: [02-anatomia-vc-fork.md](../issues/02-anatomia-vc-fork.md) · Data: 2026-11-17 · Status: fatos levantados
>
> **Fonte**: fork `qlcplus-LEGACY` em `/Users/ericbafa/www/qlcplus-LEGACY`, **árvore de trabalho** (HEAD `93dbe6f7c` + M1/M1.5 não commitados). Só leitura; nada foi executado nem modificado. Linhas citadas são da working tree.
>
> **Legenda**:
> - `[pré-M1]` = já existe no HEAD (código herdado do QLC+ 4.x / fork anterior ao redesenho).
> - `[M1]` / `[M1.5]` = só existe na working tree, não commitado; corresponde aos itens fechados de `docs/VC-REDESIGN-TODO.md:21-48`.
> - `[M2]` / `[M3]` = planejado e **não implementado** (`docs/VC-REDESIGN-TODO.md:50-67`).
>
> **Escopo**: a aba Virtual Console como tela (composição, modos, foco, zoom, menu, settings, páginas, seleção/arraste, defaults visuais). Semântica de operação/engine já está em `.scratch/construcao/notes/f11-semantica-vc.md` e não é repetida; aqui só o que a tela mostra e faz.

---

## 0. Gist

1. A aba VC é um `QWidget` montado por código (não há `.ui`): layout horizontal = **dock do GM à esquerda** + coluna (toolbar no topo + `QGraphicsView` com o workspace). `virtualconsole.cpp:369-382`, `:874-876`, `:2353-2366`, `:2525-2543`.
2. O canvas é um `QGraphicsView`/`QGraphicsScene` com um único `QGraphicsProxyWidget` que embute o frame raiz (workspace de 1920×1080 por default). `virtualconsole.cpp:2525-2543`, `:2402-2415`.
3. **Toolbar** só existe em Design e em live edit; em Operate ela é escondida (`disableEdit()`), junto com todos os atalhos de edição. `virtualconsole.cpp:2709-2818`.
4. **Live edit** (`toggleLiveEdit`) só vale em Operate, mostra a toolbar e faz `VCWidget::mode()` devolver `Design` — o widget edita em vez de operar; widgets são avisados via `setLiveEdit`. `virtualconsole.cpp:2674-2702`, `vcwidget.cpp:1208-1248`.
5. **Modo foco (F11)** esconde toolbar + dock do GM + tab bar do app, entra em fullscreen e restaura no toggle; sair da aba VC também desliga. `virtualconsole.cpp:748-751, 1672-1724, 2645-2654`.
6. **Zoom/pan/fit** (M1) são `scale(1.25)`/`scale(0.8)`, `resetTransform` e `fitInView(proxy)`; pan é `ScrollHandDrag` + scrollbars. Sem clamp, sem re-fit automático, sem `%` na tela. `virtualconsole.cpp:1726-1748, 2535`.
7. **Menu de contexto** é o próprio Edit menu da VC (não um menu curto): o widget só chama `invokeMenu` → `vc->editMenu()->exec()`. `vcwidget.cpp:1254-1264`, `:1601`.
8. **Enablement** é recalculado por `updateActions()` a cada mudança de seleção: sem seleção só Add, aparência e Paste valem; com seleção valem cut/copy/delete/rename/properties + frame/stacking, e Align/Size só com >1. `virtualconsole.cpp:967-1033`.
9. **VC settings** têm 3 abas (General, Widgets, Grand Master) e afetam: tamanho do workspace, grade (X/Y/visível/snap, default 10 px no M1), visibilidade e modos do GM, e **defaults de tamanho de novos widgets** (guardados em `QSettings`, não no `.qxw`). `vcpropertieseditor.cpp:56-208`, `virtualconsole.cpp:1372-1404`, `vcproperties.cpp:34-46`.
10. **Frame/SoloFrame**: header com collapse + label + enable; em multipage, botões prev/next + combo de páginas; páginas escondem/desabilitam filhos das outras páginas e **não param funções**; solo exclusivo é por `functionStarting` entre descendentes do solo mais próximo. `vcframe.cpp:303-472, 587-647, 747-766`, `vcsoloframe.cpp:107-179`.
11. **Seleção/arraste** (Design): clique seleciona, Shift alterna, botão direito seleciona; arraste move **só o widget pressionado**, resize pela alça de 10 px no canto; snap de grade (Alt ignora) e guias inteligentes (tolerância 6 px). `vcwidget.cpp:1552-1755, 1363-1484`, `virtualconsole.cpp:1968-1991`.
12. **M2 (biblioteca) e M3 (inspetor) não existem no fork** — nem código, nem dock. A tela atual não tem biblioteca à esquerda nem inspetor à direita. `docs/VC-REDESIGN-TODO.md:50-67`.

---

## Inventário

### 1. Composição da aba

#### 1.1 Estrutura de widgets

| Peça | Implementação | Ref |
|---|---|---|
| Aba no app | `m_tab->addTab(new VirtualConsole(m_tab, m_doc), tr("Virtual Console"))` num `QTabWidget` | `app.cpp:270-271` |
| Layout raiz | `QHBoxLayout` (margens 1, spacing 1) | `virtualconsole.cpp:369-371` |
| Dock do GM | `VCDockArea` adicionado ao layout **antes** da coluna do conteúdo → fica à **esquerda** do canvas; `QSizePolicy::Maximum` (≈40 px) | `virtualconsole.cpp:378, 2353-2366`; `vcdockarea.cpp:28-39` |
| Coluna de conteúdo | `QVBoxLayout` = toolbar (topo) + `QGraphicsView` | `virtualconsole.cpp:379-380, 874-876, 2525-2543` |
| Canvas | `QGraphicsScene` + `QGraphicsView` + 1 `QGraphicsProxyWidget` com o frame raiz | `virtualconsole.cpp:2529-2541, 2402-2415` |
| Workspace | `VCFrame` raiz ("bottom frame"), tamanho = VC settings (default 1920×1080), fixo | `virtualconsole.cpp:2402-2408`; `vcproperties.cpp:35` |
| Container do undo | `m_undoHolder` = `VCFrame` invisível que segura widgets "apagados" | `virtualconsole.cpp:375-376, 1842-1854` |

Observações:
- O frame raiz **não tem header** (criado com `canCollapse=false`) e não pode ser selecionado nem ter propriedades editadas. `vcframe.cpp:65-99, 1503-1516, 1000-1010`.
- O dock do GM é o único painel lateral; não há biblioteca, inspetor, abas internas, minimapa ou painel de validação. Confirmado por ausência de `QDockWidget`/inspetor em `ui/src/virtualconsole/` e pelo TODO M2/M3 (`docs/VC-REDESIGN-TODO.md:50-67`).
- O canvas é centralizado no viewport (`setAlignment(Qt::AlignCenter)`) e o fundo externo é `palette().window()`. `virtualconsole.cpp:2531, 2537`.

#### 1.2 Toolbar — ordem, grupos e ícones (ordem real)

Definida em `virtualconsole.cpp:873-937`. Ícone 26×26 (`:875`). Sem tooltips explícitos: o texto da ação é o tooltip padrão do `QToolBar` (nenhum `setToolTip` nas ações da toolbar; `grep setToolTip virtualconsole.cpp` = 0).

| # | Grupo | Ação (texto) | Ícone | Atalho (Design/live edit) | Origem |
|---|---|---|---|---|---|
| 1 | Add | New Button | `:/button.png` | `Ctrl+Shift+B` | pré-M1 |
| 2 | Add | New Button Matrix | `:/buttonmatrix.png` | `Ctrl+Shift+M` | pré-M1 |
| 3 | Add | New Slider | `:/slider.png` | `Ctrl+Shift+S` | pré-M1 |
| 4 | Add | New Slider Matrix | `:/slidermatrix.png` | `Ctrl+Shift+I` | pré-M1 |
| 5 | Add | New Knob | `:/knob.png` | `Ctrl+Shift+K` | pré-M1 |
| 6 | Add | New Speed Dial | `:/speed.png` | `Ctrl+Shift+D` | pré-M1 |
| 7 | Add | New XY pad | `:/xypad.png` | `Ctrl+Shift+X` | pré-M1 |
| 8 | Add | New Cue list | `:/cuelist.png` | `Ctrl+Shift+C` | pré-M1 |
| 9 | Add | New Animation | `:/animation.png` | `Ctrl+Shift+R` | pré-M1 |
| 10 | Add | New Frame | `:/frame.png` | `Ctrl+Shift+F` | pré-M1 |
| 11 | Add | New Solo frame | `:/soloframe.png` | `Ctrl+Shift+O` | pré-M1 |
| 12 | Add | New Label | `:/label.png` | `Ctrl+Shift+L` | pré-M1 |
| 13 | Add | New Audio Triggers | `:/audioinput.png` | `Ctrl+Shift+A` | pré-M1 |
| 14 | Add | New Clock | `:/clock.png` | `Ctrl+Shift+T` | pré-M1 |
| — | separador | | | | `:892` |
| 15 | Histórico | Undo | `:/undo.png` | `Ctrl+Z` (`QKeySequence::Undo`) | **M1.5** |
| 16 | Histórico | Redo | `:/forward.png` | `Ctrl+Shift+Z`/`Ctrl+Y` (`QKeySequence::Redo`) | **M1.5** |
| — | separador | | | | `:895` |
| 17 | Clipboard | Cut | `:/editcut.png` | `Ctrl+X` | pré-M1 |
| 18 | Clipboard | Copy | `:/editcopy.png` | `Ctrl+C` | pré-M1 |
| 19 | Clipboard | Paste | `:/editpaste.png` | `Ctrl+V` | pré-M1 |
| — | separador | | | | `:899` |
| 20 | Edit | Delete | `:/editdelete.png` | `Del` | pré-M1 |
| — | separador | | | | `:901` |
| 21 | Edit | Widget Properties | `:/edit.png` | `Ctrl+E` | pré-M1 |
| 22 | Edit | Rename Widget | `:/editclear.png` | — | pré-M1 |
| — | separador | | | | `:904` |
| 23 | Z-order | Bring to front | `:/up.png` | `Shift+Up` | pré-M1 |
| 24 | Z-order | Send to back | `:/down.png` | `Shift+Down` | pré-M1 |
| — | separador | | | | `:907` |
| 25 | Layout | **Layout** (ação com menu) | `:/grid.png` | — | **M1.5** |
| — | separador | | | | `:928` |
| 26 | Aparência | Background Color | `:/color.png` | `Shift+B` | pré-M1 |
| 27 | Aparência | Background Image | `:/image.png` | `Shift+I` | pré-M1 |
| 28 | Aparência | Font Colour | `:/fontcolor.png` | `Shift+F` | pré-M1 |
| 29 | Aparência | Font | `:/fonts.png` | `Shift+O` | pré-M1 |
| — | separador | | | | `:933` |
| 30 | Ferramentas | VC Fixture Widget Wizard | `:/wizard.png` | — | pré-M1 |
| 31 | Ferramentas | Virtual Console Settings | `:/configure.png` | — | pré-M1 |
| 32 | Foco | Focus mode (checkable) | `:/fullscreen.png` | `F11` | **M1** |

- O menu do botão **Layout** (M1.5) contém: `Align ▸` (8 ações), `Size ▸` (3 ações), separador, `Snap all positions to grid`, `View ▸` (zoom in/out/100%/fit). `virtualconsole.cpp:909-926`.
- Ações sem ícone (Zoom in/out/100%/Fit, Align*, Size*, Snap all) aparecem só como texto quando expostas em menus; Snap all usa `:/grid.png`. `virtualconsole.cpp:745-767`.
- Cada matriz é criada por um diálogo próprio; a ação de UI é uma só. `virtualconsole.cpp:546-547, 1116-1253`.

#### 1.3 Menus

**Add** (`virtualconsole.cpp:773-791`) — mesmos 14 itens, agrupados por separadores: (Button, Button Matrix) · (Slider, Slider Matrix, Knob, Speed Dial) · (XY pad, Cue list, Animation, Audio Triggers) · (Frame, Solo Frame, Label, Clock).

**Edit** (`virtualconsole.cpp:794-871`), na ordem:

```
Undo, Redo | Cut, Copy, Paste, Delete | Widget Properties, Rename Widget |
Background ▸ (Color, Image, Default) | Foreground ▸ (Font Colour, Default) |
F&ont ▸ (Font, Default) | F&rame ▸ (Sunken, Raised, None) |
Stacking order ▸ (Bring to front, Send to back) |
Align ▸ (8) | Size ▸ (Same width/height/size as last selected) |
Snap all positions to grid | Focus mode | View ▸ (Zoom in/out/100%/Fit) |
separador | <custom menu>
```

- Os itens `Undo/Redo/Snap all/Focus/View/Align/Size` são **novos no M1/M1.5**; o resto é pré-M1.
- O menu **custom** é anexado no fim do Edit menu: do último widget selecionado, ou do frame raiz se não há seleção. `virtualconsole.cpp:939-965`.
- Menus custom existentes: **Button → submenu "Icon"** (Choose…, None; `vcbutton.cpp:883-891`, atalhos `Shift+C`, `Shift+Alt+C` em `:92-98`) e **Frame/SoloFrame → submenu "Add"** (cópia do Add menu, só se `allowChildren()`). `vcframe.cpp:1479-1497`.
- Não há "Tools" nem "View" no topo: tudo mora no Edit menu e na toolbar (`m_toolsMenu` declarado no header, mas nunca criado — `virtualconsole.h:181` vs uso em `virtualconsole.cpp`). Não há menu de contexto enxuto; veja §4.

#### 1.4 Atalhos completos (Design / live edit)

Fonte única: `enableEdit()` `virtualconsole.cpp:2722-2756`; em Operate todos são zerados em `disableEdit()` `:2775-2809`.

| Grupo | Atalhos |
|---|---|
| Undo/Redo | `Ctrl+Z`, `Ctrl+Shift+Z`/`Ctrl+Y` (`:535-540`) |
| Add | `Ctrl+Shift+B/M/S/I/K/D/X/C/R/F/O/L/A/T` (ordem da tabela §1.2) |
| Clipboard | `Ctrl+X`, `Ctrl+C`, `Ctrl+V`, `Del`, `Ctrl+E` (propriedades) |
| Aparência | `Shift+B`, `Shift+I`, `Shift+Alt+B`, `Shift+F`, `Shift+Alt+F`, `Shift+O`, `Shift+Alt+O`, `Shift+S`, `Shift+R`, `Shift+Alt+S` |
| Z-order | `Shift+Up`, `Shift+Down` |
| Foco | `F11` |
| Zoom | `Ctrl++` / `Ctrl+-` (`QKeySequence::ZoomIn/Out`), `Ctrl+0`, `Ctrl+Shift+0` |

Notas:
- Renomear (`m_editRenameAction`) **não tem atalho**. `virtualconsole.cpp:630-631`.
- Os atalhos são `QAction::setShortcut` (contexto `WindowShortcut`), não `QShortcut` local do canvas.
- Setas do teclado **não** são atalho de ação: são nudge tratado em `keyPressEvent`/`eventFilter` (Design, com seleção). `virtualconsole.cpp:2557-2604, 2620-2629`.
- Teclas de widget (campo `Key` do XML): em **Operate** o `eventFilter` do view repassa press/release para `keyPressEvent` → `keyPressed`/`keyReleased`, e cada widget compara com sua sequência. Em **Design/live edit** o filtro só repassa as **setas** (nudge); as demais teclas dependem da propagação Qt a partir do view e os handlers se protegem sozinhos (Button: `acceptsInput()` é falso em Design → não dispara; Slider: guarda só `isEnabled()`, sem checagem de modo — flash/reset podem disparar se a tecla chegar). `virtualconsole.cpp:2606-2643`, `vcbutton.cpp:507-523`, `vcslider.cpp:915-930`.

---

### 2. Design vs Operate vs live edit

#### 2.1 O que muda por modo

| Item | Design | Operate | Live edit (Operate + toggle) |
|---|---|---|---|
| Toolbar da VC | visível | **escondida** | visível |
| Atalhos de edição | ativos | **zerados** | ativos |
| Ações Add/Edit/Aparência/Frame/Stacking/Wizard/Settings | habilitadas (Add/Edit/aparência/frame/stacking por seleção; Wizard/Settings sempre) | **desabilitadas** | habilitadas (mesma regra) |
| Undo stack | ativo | **inativo** | ativo |
| Grade do workspace | desenhada | não desenhada | desenhada |
| Moldura de seleção + alça de resize | sim | não | sim |
| Clique no widget | seleciona/arrasta | opera (press/flash/etc.) | seleciona/arrasta |
| Duplo clique | abre propriedades | repassa ao widget | abre propriedades |
| Botão direito | menu de contexto | sem menu (só o Clock usa o botão direito: reset) | menu de contexto |
| Teclas de widget (campo `Key`) | sem forward explícito no filtro (só setas p/ nudge); handlers se protegem | entregues pelo view ao handler | idem Design (`acceptsInput()` falso) |
| Dock do GM | visível | visível (se `GrandMaster Visible`) | visível |
| Header de frame (collapse/enable/páginas) | visível e clicável | visível e clicável | visível e clicável |

Fontes: `disableEdit()`/`enableEdit()` `virtualconsole.cpp:2709-2818`; grade `vcframe.cpp:1532-1557`; seleção `vcwidget.cpp:1522-1549`; modo do widget `vcwidget.cpp:1242-1248`; stack `virtualconsole.cpp:2822-2824, 2700-2701`; Clock `vcclock.cpp:584-595`.

Detalhes:
- `VCWidget::mode()` devolve `Design` quando `m_liveEdit == true`; é assim que o mesmo código de edição responde em live edit (`vcwidget.cpp:1242-1248`).
- Em live edit o widget desabilita sua UI operacional: `VCWidget::setLiveEdit` → `enableWidgetUI(!liveEdit)`; frames atualizam submaster, sliders não aceitam arraste, etc. `vcwidget.cpp:1208-1222`, `vcframe.cpp:143-157`.
- `toggleLiveEdit` **só pode ser chamado em Operate** (`Q_ASSERT`), avisa todos os widgets e o frame raiz, e ativa o undo stack. `virtualconsole.cpp:2674-2702`.
- Ao voltar de Operate para Design com live edit ligado, os widgets recebem `cancelLiveEdit()` e as ferramentas **não** são reabilitadas (já estavam). `virtualconsole.cpp:2833-2851`.
- Ao trocar para Design pelo app, o live edit é desmarcado antes (`app.cpp:624`) e a ação "Toggle Virtual Console Live edit" só fica habilitada em Operate (`app.cpp:636-657, 690-691`).
- `setDisableState` só aplica `setEnabled` em `mode()==Operate`; em Design o flag é gravado mas a UI não é desabilitada (`vcwidget.cpp:188-198`). Consequência: ligar/desligar o enable de um frame em **live edit** muda o flag sem cinza imediata.
- `acceptsInput()` = `mode()!=Design && isEnabled() && !isDisabled()` — inputs externos morrem em Design e em live edit. `vcwidget.cpp:583-589`.

#### 2.2 Troca de modo

`slotModeChanged` (`virtualconsole.cpp:2820-2853`):
1. `m_undoStack->setActive(mode == Design || m_liveEdit)`.
2. Operate → `disableEdit()` (foca o conteúdo para as teclas funcionarem, `:2814-2817`).
3. Design → se live edit, cancela live edit nos widgets; senão `enableEdit()`.

Os frames reagem em `VCFrame::slotModeChanged` (reaplica disable, página atual, submaster) e o solo reconecta os filhos só em Operate. `vcframe.cpp:649-661`, `vcsoloframe.cpp:129-144`.

---

### 3. Modo foco (F11), zoom/pan/fit e scroll

#### 3.1 Foco

- Ação **checkable**, `F11`, ícone `:/fullscreen.png`, no fim da toolbar e no Edit menu. `virtualconsole.cpp:748-751, 858, 936`.
- Ligar (`slotFocusMode(true)`, `:1672-1705`):
  - guarda `windowState`, visibilidade da toolbar e do dock;
  - esconde toolbar e `VCDockArea`;
  - sobe a árvore de pais até achar um `QTabWidget` e guarda/esconde a **tab bar** do app;
  - `window()->showFullScreen()`.
- Desligar (`:1706-1723`): `showNormal()` (ou `showMaximized` se era o estado anterior); restaura toolbar, dock e tab bar **conforme o que estava visível antes**.
- `hideEvent` da VC desliga o foco quando a aba sai de vista. `virtualconsole.cpp:2645-2654`.
- O foco **não** muda zoom, não esconde o canvas, não esconde o header de frames e não desabilita edição. Também não é persistido.
- Interação com Operate: `disableEdit()` esconde a toolbar; ao sair do foco, a restauração usa o estado capturado antes do foco (pode reexibir a toolbar em Operate — caso de borda não tratado).

#### 3.2 Zoom, pan e fit (M1)

- View: `setDragMode(ScrollHandDrag)` (arrastar o fundo com o botão esquerdo = pan), `FullViewportUpdate`, antialiasing + `SmoothPixmapTransform`, sem frame. `virtualconsole.cpp:2529-2539`.
- Ações (Edit ▸ View e Layout ▸ View): Zoom in/out, Zoom 100%, Fit to view. `virtualconsole.cpp:753-767, 860-866, 918-922`.
- Comportamento: `scale(1.25,1.25)`, `scale(0.8,0.8)`, `resetTransform()`, `fitInView(m_proxy, Qt::KeepAspectRatio)`. **M1**. `virtualconsole.cpp:1726-1748`.
- Sem limite de zoom, sem percentual exibido, sem zoom por roda do mouse, sem re-fit ao redimensionar a janela, sem "fit" no boot.
- O `sceneRect` acompanha o tamanho do workspace (`updateSceneRect`, `:1750-1757`), então o scroll range é o canvas inteiro; o proxy é redimensionado no reset/settings. `virtualconsole.cpp:2405-2415`.
- Scroll: scrollbars padrão do `QGraphicsView` (AsNeeded) — não há configuração explícita; o pan por arraste é o caminho previsto no M1.5 (`docs/VC-REDESIGN-TODO.md:45-46`).
- No boot a view é centrada na origem (`centerOn(0,0)`), o que na prática mostra o canto superior esquerdo. `virtualconsole.cpp:2415`.
- Pré-M1 era `QScrollArea` com `setWidgetResizable(false)` e `AlignCenter`, sem zoom/pan/fit. `git show HEAD:ui/src/virtualconsole/virtualconsole.cpp` (`initContents`/`resetContents`).

---

### 4. Menu de contexto e enablement por seleção

#### 4.1 Como o menu aparece

- Botão direito no widget (Design/live edit) → `VCWidget::mousePressEvent` seleciona (se ainda não selecionado), grava `m_mousePressPoint` e chama `invokeMenu(mapToGlobal(pos))`. `vcwidget.cpp:1595-1602`.
- `invokeMenu` simplesmente executa `VirtualConsole::editMenu()` na posição global — ou seja, **o menu inteiro**, não um subconjunto. `vcwidget.cpp:1254-1264`.
- O menu custom do último selecionado (Icon/Add) já está anexado ao Edit menu por `updateCustomMenu()`, que roda em `setWidgetSelected`/`clearWidgetSelection`. `virtualconsole.cpp:939-965, 453-509`.
- Botão direito no canvas vazio: o frame raiz não é selecionável e limpa a seleção; o menu exibido é o Edit menu com o submenu **Add** do frame raiz no fim. `vcframe.cpp:1503-1516`, `virtualconsole.cpp:957-964`.
- Em Operate não há menu: `mousePressEvent` retorna cedo; exceção é o Clock (botão direito = reset do timer). `vcwidget.cpp:1556-1560`, `vcclock.cpp:584-595`.

#### 4.2 Regras de enablement (`updateActions`, `virtualconsole.cpp:967-1033`)

| Ação / grupo | Sem seleção | 1 selecionado | ≥2 selecionados |
|---|---|---|---|
| Add (14) | habilitado | habilitado **se o último selecionado aceita filhos**; senão não é mexido (ver quirk) | idem |
| Cut / Copy / Delete / Rename / Properties | desabilitado | habilitado | habilitado |
| Paste | habilitado se clipboard ≠ vazio | habilitado se clipboard ≠ vazio **e** o último aceita filhos | idem |
| Background / Foreground / Font | habilitado (age no workspace) | habilitado | habilitado |
| Frame style / Stacking order | desabilitado | habilitado | habilitado |
| Align (8) / Size (3) | desabilitado | desabilitado | habilitado |
| Undo / Redo | conforme stack (ativo só em Design/live edit) | idem | idem |
| Snap all / Focus / Zoom / Settings / Wizard | sem gating por seleção (Settings/Wizard desabilitados em Operate) | idem | idem |

- **Quirk**: no ramo "com seleção", o `m_addActionGroup` só é habilitado quando o último selecionado aceita filhos; não é desabilitado no caso contrário (`virtualconsole.cpp:1012-1028`). Na prática ele costuma permanecer habilitado desde o estado "sem seleção".
- **Frame style** é aplicado a qualquer widget (não só frames): `KVCFrameStyleSunken/Raised/None` viram borda desenhada em `VCWidget::paintEvent`. `virtualconsole.cpp:2308-2342`, `vcwidget.cpp:1511-1527`.
- **Align/Size** usam o **último selecionado** como referência de tamanho; alinhamento usa o bounding box do grupo, por pai. `virtualconsole.cpp:1993-2111`.
- **Paste** escolhe o pai por `closestParent()`: último selecionado que aceita filhos, subindo a hierarquia; sem seleção = frame raiz. `virtualconsole.cpp:1039-1056`.
- **Delete** pergunta confirmação (`QMessageBox`) e **limpa o undo stack antes** de empilhar o comando de delete. `virtualconsole.cpp:1549-1607`.

---

### 5. VC settings (`vcproperties`)

Diálogo `VCPropertiesEditor` (3 abas), aplicado em `VirtualConsole::slotToolsSettings` (`virtualconsole.cpp:1372-1404`). Arquivo `.ui`: `vcproperties.ui`; defaults em `vcproperties.cpp:34-46`.

#### 5.1 Campos e efeitos

| Aba | Campo | Range/default | Efeito | Ref |
|---|---|---|---|---|
| General | Virtual Console Width / Height | 1–9999; default **1920×1080** | redimensiona o frame raiz e o `sceneRect`; persiste em `<Properties><Size>` | `vcproperties.ui:47-107`; `vcproperties.cpp:35, 208-226`; `virtualconsole.cpp:1378-1380` |
| General | Grid cell width / height | 1–1000; default **10×10** | grade desenhada e snap; persiste em `<Grid X Y>` | `vcproperties.ui:114-165`; `vcproperties.cpp:36, 227-255` |
| General | Show grid | default on | desenha a grade no workspace (só Design) | `vcproperties.cpp:37, 246-248`; `vcframe.cpp:1540` |
| General | Snap to grid | default on | snap de arraste/resize; persiste em `<Grid Snap>` | `vcproperties.cpp:38, 250-252` |
| Widgets | Button size | default 50×50 | default de novo Button | `vcpropertieseditor.cpp:78-89` |
| Widgets | Button status style | Border / LED | default de novo Button | `:91-93` |
| Widgets | Slider size | 60×200 | default de novo Slider/Knob (knob sobrescreve p/ 60×90) | `:95-106`; `virtualconsole.cpp:1261-1264` |
| Widgets | Speed dial size / value | 200×**175** / 0 ms | default de novo Speed Dial (widget usa **200×180** — ver quirk) | `:108-125`; `vcspeeddial.cpp:47` |
| Widgets | XY Pad size | 230×230 | default de novo XY Pad | `:131-142` |
| Widgets | Cue list size | 300×220 | default de novo Cue list | `:144-155` |
| Widgets | Frame / Solo frame size | 200×200 | default de novo Frame/SoloFrame | `:157-181` |
| Widgets | Audio triggers size | 200×200 (widget default 300×200) | default de novo Audio Triggers | `:183-194`; `vcaudiotriggers.cpp:43` |
| Widgets | Animation size | 160×120 | default de novo Animation | `:196-207` |
| Grand Master | Visible | default on | mostra/esconde o slider do GM no dock | `virtualconsole.cpp:1383-1387`; `vcdockarea.cpp:45-52` |
| Grand Master | Channels: Intensity / All channels | default Intensity | `GrandMaster::ChannelMode` no engine | `virtualconsole.cpp:1381`; `vcproperties.cpp:39-40` |
| Grand Master | Values: Reduce / Limit | default Reduce | `GrandMaster::ValueMode` no engine | idem |
| Grand Master | Slider movement: Normal / Inverted | default Normal | só aparência do slider do dock | `virtualconsole.cpp:1386`; `vcdockarea.cpp:54-61` |
| Grand Master | External input: Auto Detect / Choose… / Universe / Channel | vazio | input source do GM (fora do v1) | `vcpropertieseditor.cpp:401-453`; `vcproperties.ui:770-855` |

#### 5.2 Persistência e efeitos colaterais

- `<Properties><Size>`, `<Grid X Y Visible Snap>` e `<GrandMaster Visible ChannelMode ValueMode SliderMode (+ <Input>)>` vão para o `.qxw`; **os defaults de widgets não** — vão para `QSettings` (`virtualconsole.cpp:1389-1400`).
- Aceitar o diálogo aplica GM e tamanho **na hora**; tamanhos default só valem para widgets criados depois.
- O grid pré-M1 era um único campo quadrado, default **20 px**; o M1 separou X/Y, default **10 px** e manteve o desenho da grade (que já existia). `git show HEAD:...vcproperties.h` e `vcproperties.ui`.
- Quirk: o editor mostra 200×**175** como default do Speed Dial, mas `VCSpeedDial::defaultSize` é 200×**180** (`vcspeeddial.cpp:47`, mudado no M1); abrir e aceitar VC settings passa a criar dials de 175. Idem Audio Triggers: editor 200×200 vs construtor 300×200.
- Quirk: mudar a página de um frame marca o documento como modificado (`vcframe.cpp:643`) — trocar página em Operate "suja" o projeto.

---

### 6. Frame e SoloFrame — páginas, controles e exclusividade

#### 6.1 Header e controles visíveis

- `createHeader()` (só quando `canCollapse=true`, ou seja, frames criados pelo usuário): `QToolButton` collapse 32×32 (`:/expand.png`, checkable), `QLabel` com gradiente cinza, `QToolButton` enable 32×32 (`:/check.png`, checkable, checked = habilitado). `vcframe.cpp:303-368`.
- Label mostra `caption` ou `caption - <nome da página>`; se caption vazio, só o nome da página. `vcframe.cpp:159-182`.
- Collapse: guarda w/h, esconde prev/next, `resize(200, 40)`; expandir restaura. `vcframe.cpp:271-296`.
- Enable: alterna `disableState` do frame e de todos os descendentes; ao reabilitar, reaplica `intensity()`. `vcframe.cpp:121-141, 298-301`.
- Em **multipage**: botão prev (`:/back.png`), `QComboBox` de páginas (altura fixa 32, largura máx. 100, texto vermelho em fundo preto) e botão next (`:/forward.png`), inseridos no header. `vcframe.cpp:374-451`.
- `show header` e `show enable button` são propriedades (checkbox no diálogo). Multipage desabilita o checkbox "show header" (não se pode esconder). `vcframeproperties.cpp:45-56`.
- SoloFrame: mesmo header, mas o label usa gradiente vermelho. `vcsoloframe.cpp:51-58`.

#### 6.2 Páginas — configuração e comportamento

- Configuração em Frame Properties ▸ Pages: "Enable" (multipage), "Number of pages", "Pages circular scrolling", "Clone first page widgets", input/key de enable, input/key de previous/next, e por página: nome + input + key. `vcframeproperties.cpp:64-137, 186-252`; `vcframeproperties.ui:139-227`.
- `VCFramePageShortcut`: nome default `Page: N`, input source e `QKeySequence` (strip de Ctrl). `vcframepageshortcut.cpp:28-51, 53-118`.
- Trocar página (`slotSetPage`): para cada filho no `m_pagesMap`, página atual → `setEnabled(true) + show() + updateFeedback()`; demais → `setEnabled(false) + hide()`; atualiza combo/label, marca doc modificado, emite `pageChanged` e `updateFeedback()`. **Não para funções.** `vcframe.cpp:613-647`.
- `slotNextPage`/`slotPreviousPage` respeitam `PagesLoop`. `vcframe.cpp:587-611`.
- Clone first page (na aplicação das propriedades): copia cada filho da página 0 para as demais páginas, remapeia input sources por página e adiciona ao page map; se o clone é um frame multipage, não remapeia netos. `vcframe.cpp:922-970`.
- Desligar multipage apaga os widgets de páginas > 0 e reabilita os da página 0. `vcframe.cpp:971-994`.
- Atalhos de teclado do frame comparados em `slotKeyPressed`: enable, previous, next, page shortcuts — só chegam em Operate (ver §1.4). `vcframe.cpp:747-766`.
- XML: `<Multipage PagesNum CurrentPage>`, `<Next>`, `<Previous>`, `<PagesLoop>`, `<Page ID Name>` por shortcut; `<Disabled>`, `<Enable>`, `<Collapsed>`, `<ShowHeader>`, `<ShowEnableButton>`, `<AllowChildren>`, `<AllowResize>`. `vcframe.cpp:1304-1313, 1321-1429`.

#### 6.3 Exclusividade do SoloFrame

- Um `VCSoloFrame` conecta o sinal `functionStarting` dos descendentes cujo **solo mais próximo** é ele mesmo; conexão só em Operate e desconectada em live edit. `vcsoloframe.cpp:107-160`.
- Ao iniciar uma função num filho, todos os outros filhos recebem `notifyFunctionStarting(fid, mixing ? intensity : 1.0, excludeMonitored)` → botões Toggle param sua função, sliders Playback reposicionam/param. `vcsoloframe.cpp:162-179`; `vcbutton.cpp:714-781`; `vcslider.cpp:1037-1067`.
- Opções: "Mix sliders in playback mode" (mixing) e "Exclude Monitored Functions" (não para funções em Monitoring). `vcsoloframeproperties.cpp:29-60`; `vcsoloframe.cpp:194-212`.
- O solo é **por frame**, não global; frames aninhados usam o mais próximo. `vcsoloframe.cpp:146-160`.
- Visual: contorno vermelho sólido em Operate e tracejado quando selecionado em Design + alça de resize. `vcsoloframe.cpp:227-268`.

---

### 7. Seleção, arraste, resize e guias (comportamento visível)

#### 7.1 Seleção

- Clique esquerdo: se o widget já está selecionado, mantém a seleção; senão limpa e seleciona só ele. `Shift+clique` alterna. Botão direito também seleciona se ainda não estava. `vcwidget.cpp:1605-1640`.
- Frame raiz nunca é selecionado: clique no canvas limpa a seleção. `vcframe.cpp:1503-1516`.
- Seleção é uma lista ordenada; o **último** selecionado define menu custom, pai de paste e referência de Size. `virtualconsole.cpp:453-473, 939-965, 2024`.
- Visual: retângulo tracejado azul (pen `Qt::DashLine`, largura 0) + ícone `:/resize.png` 16×16 no canto inferior direito **se `allowResize()`** — só em Design/live edit. `vcwidget.cpp:1531-1549`.
- Não há rubber-band, Ctrl+clique, seleção por camada, "select all" nem destaque de hover.

#### 7.2 Arraste e resize

- Press esquerdo/meio: se o clique cai nos últimos 10 px (x e y) e `allowResize()`, entra em resize (`SizeFDiagCursor`); senão grava o ponto de press e usa `ClosedHandCursor`. `vcwidget.cpp:1577-1594`.
- `mouseMoveEvent` (Design): resize = `resize(QSize(p.x-x, p.y-y), snap)`; move = `move(pos, snap)`. `vcwidget.cpp:1697-1755`.
- `snap` = verdadeiro **exceto** com `Alt` pressionado; Alt também desliga as guias. `vcwidget.cpp:1702`.
- Snap de grade só em movimento/resize **interativo**; posições programáticas (load, paste, alinhamento, criação) não são snapadas. `vcwidget.cpp:1280-1313, 1315-1352`; testes em `ui/test/vcwidget/vcwidget_test.cpp:838-944`.
- Movimento é limitado ao pai (`0..parent.size - widget.size`). `vcwidget.cpp:1336-1347`.
- Resize interativo respeita um mínimo de conteúdo (`minimumSizeHint` ∪ `layout()->minimumSize()`), e o snap arredonda para baixo no múltiplo da grade. `vcwidget.cpp:1302-1309, 1354-1361`.
- O resize pode ultrapassar o pai (sem clamp no resize). `ui/test/vcwidget/vcwidget_test.cpp:858-866`.
- **Arrastar um widget de uma multi-seleção move só ele**; o comando de undo registra só ele. Nudge por setas, ao contrário, move **todos** os selecionados. `vcwidget.cpp:1727-1741`, `virtualconsole.cpp:2578-2599`.
- Ao soltar, se a geometria mudou, empilha um comando de undo ("Move widget"/"Resize widget"). `vcwidget.cpp:1642-1679`.

#### 7.3 Guias inteligentes (M1)

- Tolerância **6 px**; compara bordas esquerda/centro/direita e topo/centro/base do retângulo arrastado com as dos **irmãos diretos visíveis** (mesmo pai). `vcwidget.cpp:54, 1363-1423`.
- No resize, só compara **borda direita e base** (não esquerda/topo). Limitação conhecida. `vcwidget.cpp:1425-1484`.
- Aplicadas **depois** do snap de grade (a guia vence o grid). `vcwidget.cpp:1733-1742`.
- Desenho: `VCGuideOverlay` transparente, mouse-through, linhas de 1 px na cor `rgb(76,201,240)`, na extensão inteira do pai (vertical/horizontal). `virtualconsole.cpp:216-252, 1968-1985`.
- As guias aparecem durante o arraste/resize, somem ao soltar, ao iniciar outro press, ao apertar Alt, e ao sair do widget. `vcwidget.cpp:1573-1575, 1644-1648, 1718-1723, 1741-1746`.
- O overlay é filho do frame raiz e é sempre elevado acima dos widgets. `virtualconsole.cpp:1981-1984`.

#### 7.4 Nudge, alinhamento, distribuição, snap all

- Setas (Design, com seleção): 1 px; `Shift` = uma célula da grade (largura). Move todos os selecionados, undo por comando "Nudge widgets". `virtualconsole.cpp:2557-2604`.
- Convertido no `eventFilter` do view para funcionar com foco no canvas. `virtualconsole.cpp:2620-2629`.
- Align: left/hcenter/right/top/vcenter/bottom; Distribute: horizontal/vertical (exige ≥3 no grupo do pai); Size: same width/height/size (referência = último selecionado). Agrupa por pai. `virtualconsole.cpp:1993-2111`.
- Snap all: liga temporariamente o snap, move cada widget do `m_widgetsMap` (inclusive netos) e empilha um único comando; restaura o snap anterior. `virtualconsole.cpp:1759-1787`.
- Z-order: `raise()`/`lower()` para cada selecionado; sem undo. `virtualconsole.cpp:2276-2302`.

#### 7.5 Undo/redo (M1/M1.5)

| Operação | Undo? | Mecanismo | Ref |
|---|---|---|---|
| Mover/redimensionar (arraste, nudge, alinhar, distribuir, size, snap all) | sim | `VCLayoutCommand` (antes/depois por widget) | `virtualconsole.cpp:77-112, 1789-1798, 1993-2111` |
| Renomear | sim | `VCCaptionCommand` | `:115-145, 1637-1657` |
| Adicionar | sim | `VCWidgetVisibilityCommand` (esconde/mostra, não recria) | `:148-181, 2500-2514` |
| Deletar | sim, mas **limpa o histórico antes** | idem + macro | `:1549-1607` |
| Propriedades de widget simples | sim | snapshots via `createCopy` (`VCWidgetStateCommand`) | `:183-214, 1919-1966` |
| Propriedades de **Frame/SoloFrame** | **não** | cai no diálogo direto (item aberto do M1.5) | `:1924-1930`; `docs/VC-REDESIGN-TODO.md:44` |
| Z-order, aparência aplicada direto, settings | não | — | — |
| Limite | 100 passos | `setUndoLimit(100)` | `:534` |
| Invalidação | qualquer widget destruído limpa o stack; `clearUndoHolder()` apaga o lixo ao deletar/carregar | `:1800-1809, 1842-1854, 2377-2384` |

---

### 8. Defaults e estados visuais por tipo (só o que a tela desenha)

Tipos reais no código: `VCWidget::WidgetType` tem 11 tipos + `Unknown` (`vcwidget.h:124-138`); **Button Matrix** e **Slider Matrix** não são classes — são um Frame (header escondido, `allowResize=false`, `allowChildren=false`) com N Button/Slider filhos (`virtualconsole.cpp:1116-1253`); **Knob** é `VCSlider` com `WKnob` (`virtualconsole.cpp:1261-1264`).

| Tipo | Tamanho default | Caption inicial | Estilo base | O que desenhar | Ref |
|---|---|---|---|---|---|
| Button | 50×50 | `Button <id>` ao ganhar ID | frame None | botão (raised/sunken), ícone opcional, caption central com word-wrap, emblema `:/flash.png` se action=Flash, LED ou borda de estado | `vcbutton.cpp:64, 81-135, 1054-1181` |
| Button Matrix | diálogo: 5×5 botões de 50 px; frame = N×50 + 2×pad | (frame sem header) | Frame + N Buttons | grade de botões dentro de frame sem header | `addvcbuttonmatrix.cpp:55-74`; `virtualconsole.cpp:1122-1186` |
| Slider | 60×200 | `Slider <id>` | Sunken | label topo (valor `000`–`255` ou `%`), trilho vertical (groove 28 px, largura máx. 80), label base (caption), botão reset (Level+monitor), botão flash (Playback+flash) | `vcslider.cpp:66, 114-206, 1345-1364`; `virtualconsole.cpp:1362-1364` |
| Slider Matrix | diálogo: 1 slider 60×100 | — | Frame + N Sliders | fileira de sliders em frame sem header | `addvcslidermatrix.cpp:32-34`; `virtualconsole.cpp:1199-1253` |
| Knob | 60×90 | `Knob <id>` | Sunken | slider em estilo knob (sem trilho), label de valor e caption | `virtualconsole.cpp:1261-1265`; `vcslider.cpp:1451-1533` |
| Speed Dial | 200×180 | `Duration` | Sunken | dial + label de valor, botões preset (32 px), mult/div/reset, checkbox de infinito, label `×factor` | `vcspeeddial.cpp:47, 76-200, 405-463` |
| XY Pad | 230×230 | `XY Pad` | Sunken | área 2D + sliders V/H (0–256) + labels de valor + presets (FlowLayout) | `vcxypad.cpp:120-190` |
| Cue List | 300×220 | `Cue list` | Sunken | árvore de cues + barra de progresso + botões (crossfade, play, stop, prev, next) + side fader | `vccuelist.cpp:160-258` |
| Frame | 200×200 | vazio (sem caption) | Sunken | header (collapse, label gradiente cinza, enable) + borda + filhos; em multipage, prev/combo/next | `vcframe.cpp:58, 84-99, 303-451` |
| Solo Frame | 200×200 | vazio | Sunken + contorno vermelho | idem, label gradiente vermelho, contorno vermelho | `vcsoloframe.cpp:40-68, 227-268` |
| Label | 100×30 | `Label` | None | texto centralizado com word-wrap; "desabilitado" só apaga o texto quando em Operate e disabled | `vclabel.cpp:43, 146-158` |
| Audio Triggers | 300×200 (construtor) | vazio | Sunken | botão enable 32 px + label gradiente verde + espectro (`AudioTriggerWidget`) + slider de volume 32 px | `vcaudiotriggers.cpp:43, 55-155` |
| Clock | 150×50 | vazio | None | hora atual (`HH:mm:ss`) ou contagem, centralizada, fonte bold 28 px | `vcclock.cpp:45-70, 555-582` |
| Animation | 160×120 | `Animation <id>` ao ganhar ID | Sunken | slider de intensidade 32 px + 5 botões de cor 48 px + combo de algoritmo + controles do algoritmo + label (caption) | `vcmatrix.cpp:52, 60-278` |

**Estados do Button** (`vcbutton.cpp:1104-1174`):

| Estado | Fundo/realce | LED (se `ledStyle`)/borda | Quando |
|---|---|---|---|
| Inactive | raised, cinza | LED cinza `(110,110,110)`; borda `(160,160,160)` | parado |
| Active | sunken, verde | LED `(0,230,0)`; borda `(0,230,0)` | função iniciada por este widget |
| Active + flash override/ForceLTP | sunken, vermelho | LED/borda `(230,0,0)` | flash com prioridade |
| Monitoring | sunken, laranja | LED/borda `(255,170,0)` | função já rodando, iniciada por outro |
| desabilitado por frame | Qt disabled (cinza do estilo) | — | `disableState` em Operate |

- O button desenha caption com `enabled = (mode()==Operate)`; ou seja, em Design o texto sai sempre na cor "desabilitada" do estilo. `vcbutton.cpp:1104-1112`.
- `m_ledStyle` (bolinha) vs borda é escolha global do VC settings (Button status style). `vcbutton.cpp:106-111`; `vcpropertieseditor.cpp:91-93`.

**Estados/partes do Slider**:
- Modo define range, estilo e botões: Level (range Low/High, reset opcional), Playback (0–255 + flash button), Submaster (0–255, estilo próprio), GlobalTransition (0–255, sem DMX). `vcslider.cpp:488-573, 1078-1093`.
- Top label = valor (`00X` ou `XXX%`); bottom label = caption. `vcslider.cpp:298-304, 1345-1364, 1577-1580`.
- Slider pode ser invertido (propriedade do widget) e virar knob. `vcslider.cpp:429-433, 1451-1533`.

**Frame/SoloFrame**:
- Header: collapse (32 px, `:/expand.png`), label 12 px bold com gradiente `#666666→#000000`, enable (32 px, `:/check.png`, checked = `#D7DE75`). `vcframe.cpp:318-367`.
- Multipage: prev/next e combo 32 px; combo preto/vermelho. `vcframe.cpp:384-425`.
- Collapsed: 200×40; header continua visível, prev/next escondidos. `vcframe.cpp:271-296`.
- Frame style (Sunken/Raised/None) desenha borda via `QStyle::PE_Frame`. `vcwidget.cpp:1511-1527`.

**Grade do workspace**: linhas de 1 px em `rgba(0,0,0,30)` a cada `gridSize`, só no frame raiz e só em Design. `vcframe.cpp:1532-1557`.

---

### 9. O que é M1/M1.5 vs pré-M1 (resumo)

| Área | Pré-M1 (HEAD) | M1 | M1.5 |
|---|---|---|---|
| Canvas | `QScrollArea` sem zoom | `QGraphicsView`/`QGraphicsScene`/proxy, zoom in/out/100%/fit, ScrollHandDrag | — |
| Undo/redo | não existe | — | `QUndoStack` (100), geometria, caption, add/delete por visibilidade, snapshot de props de widgets simples |
| Layout | sem align/size/distribute, sem nudge, sem snap all | guias inteligentes, nudge (setas/Shift), snap só interativo, mínimo de conteúdo, Alt ignora | menu Align/Size, botão Layout na toolbar, snap all |
| Grade | 1 campo (20 px), desenho já existia | X/Y separados, default 10 px; campos "Cell width/height" | — |
| Defaults | Button 40×40, Label 100×20, XY 220×220, SpeedDial 200×175 | Button 50×50, SpeedDial 200×180, Label 100×30, XY 230×230 | — |
| Propriedades | diálogos parented no widget | — | parented na janela principal + `ensureWidgetIsVisible` (corrige diálogo fora da tela) |
| Foco | não existe | F11, esconde toolbar/dock/tab bar, fullscreen | — |
| On delete | `delete` imediato | — | esconde no `m_undoHolder`, undo restaura; histórico limpo ao deletar |
| Testes | — | `ui/test/vcwidget/vcwidget_test.cpp` ganha resize/move/guides/align/undo/zoom/dialog/paint | idem |

Fontes: `docs/VC-REDESIGN-TODO.md:21-48`; diffs `git diff` (working tree) de `virtualconsole.{h,cpp}`, `vcwidget.{h,cpp}`, `vcproperties.ui`, `vcspeeddial.cpp`; testes `ui/test/vcwidget/vcwidget_test.cpp:838-1234`.

**Não implementado (M2/M3)**: biblioteca à esquerda, presets/templates, busca, drag-and-drop da biblioteca, quick add `Ctrl+K`, inspetor não-modal, multi-seleção com propriedades comuns, camadas, renomear inline `F2`, localizar `Ctrl+F`, tokens/ícones/tema M4. `docs/VC-REDESIGN-TODO.md:50-86`.

---

### 10. Fatos e quirks que a paridade precisa registrar

1. **Dock do GM fica à esquerda** do canvas no fork (`virtualconsole.cpp:378-380` + `2353-2366`), embora o mapa fixe "GM no dock direito" (`map.md:11`). Divergência factual a registrar na spec; não é decisão deste ticket.
2. **Ferramentas de edição existem só em Design e live edit**; Operate esconde a toolbar inteira e zera atalhos. Não há "toolbar de operação".
3. **O menu de contexto é o Edit menu completo**, com enablement global; não há menu curto por widget. O custom menu (Add/Icon) é anexado ao fim.
4. **Add group não é desabilitado** ao selecionar um widget que não aceita filhos (só não é reabilitado). `virtualconsole.cpp:1012-1028`.
5. **Arrastar multi-seleção move só um widget**; nudge move todos; align/size operam o grupo.
6. **Delete pede confirmação e apaga o histórico de undo** antes de registrar o próprio delete. `virtualconsole.cpp:1580-1586`.
7. **Trocar página marca o projeto como modificado** (mesmo em Operate). `vcframe.cpp:643`.
8. **Undo de propriedades não cobre Frames** (item aberto do M1.5). `virtualconsole.cpp:1924-1930`.
9. **Fit não se reaplica** ao redimensionar; zoom não tem limite nem indicação numérica.
10. **Guias no resize só olham borda direita/base**; no move olham as 3 linhas de cada eixo.
11. **Defaults de tamanho vivem em QSettings** e têm inconsistências (SpeedDial 175 vs 180; AudioTriggers 200 vs 300); só afetam widgets novos.
12. **Page enable/disable não desliga DMX**: página esconde/desabilita UI, mas o widget continua escrevendo (f11 §1.4).
13. **O frame raiz não é editável**: clique limpa seleção, duplo clique/propriedades não abre nada, header não existe. `vcframe.cpp:1000-1010, 1503-1516`.
14. **Botão/slider em Design desenham caption em estilo "disabled"** (parâmetro `mode()==Operate`), e Button só pinta `State_Enabled` para Toggle/Flash. `vcbutton.cpp:1068-1072, 1104-1112`.
15. **Frame em live edit**: `setDisableState` grava o flag mas não aplica `setEnabled` (porque `mode()` vira Design). `vcwidget.cpp:188-198`.
16. **`m_toolsMenu` existe no header mas nunca é criado**; não há menu "Tools". `virtualconsole.h:181`.

---

## Implicações para a UI web

Só consequências factuais do inventário; decisões de produto ficam para os tickets de layout/interações (08, 11, 13, 14).

1. **A tela web atual não tem a anatomia do fork**: `ui/src/screens/VirtualConsole.tsx:86-107` é canvas + botão local de edição; o GM é um slider no header do app (`App.tsx:95-104`). Para paridade de layout faltam: dock de GM próprio, toolbar de edição no topo, biblioteca (M2) e inspetor (M3) — os dois últimos **nem existem no fork**, então não há referência executável a copiar; só a lista de TODO (`docs/VC-REDESIGN-TODO.md:50-67`).
2. **O canvas web já usa `transform: scale(100%)` fixo e `overflow: hidden`** (research 05 §1.2). O fork mostra o workspace inteiro via scroll/zoom/fit e trata zoom como transformação da view, não do modelo: os widgets continuam nas coordenadas do workspace (1920×1080). A UI web precisa separar "coordenada do workspace" de "escala de exibição" — arraste e hit-test dividem o delta pela escala, como já faz `VirtualConsole.tsx:54-66`.
3. **Modo Operate não pode ter toolbar**: o fork esconde a barra e zera todos os atalhos de edição (`virtualconsole.cpp:2811-2817`). Se a UI web mantiver o botão "editar VC" sempre visível (research 05 §1.4), ela diverge do fork; live edit é o único caminho de editar durante a operação e ele **mantém** a toolbar e a grade visíveis.
4. **Enablement por seleção é uma tabela, não um caso especial**: sem seleção sobram Add/aparência/paste; com 1 selecionado valem edit/frame/stacking; align/size só com ≥2. As regras estão em `virtualconsole.cpp:967-1033` e podem virar um `canEdit(action, selection)` no store, com o quirk do Add group documentado (ou corrigido, se o ticket de contrato decidir).
5. **Seleção múltipla no fork é apenas Shift+clique** (sem rubber-band) e não move em grupo. O modelo de edição web (ticket 10/11) precisa escolher explicitamente entre copiar essa semântica ou adotar seleção em grupo — hoje `research 05` registra que não há seleção múltipla nenhuma.
6. **Snap só é interativo**: load, paste, align, criação e resize programático nunca sofrem snap (`vcwidget.cpp:1280-1352`). Qualquer implementação web que aplique snap no modelo (store/protocolo) vai divergir do fork na geometria salva.
7. **Guias e snap têm precedência definida**: grade primeiro, guias depois, Alt desliga ambos (`vcwidget.cpp:1702-1746`). O tolerância de 6 px e o conjunto de linhas (bordas + centro dos irmãos visíveis, só direita/base no resize) são reproduzíveis sem depender do Qt.
8. **Undo é parte da tela, não do engine**: comandos são geométricos/visuais (visibilidade para add/delete, snapshot para propriedades). No web isso mapeia para um histórico local da UI; o protocolo só precisa de `set_geometry`/`set_caption`/… idempotentes. O fork não desfaz deleção sem apagar o histórico antes, e não desfaz propriedades de Frame — dois pontos em aberto para o ticket 13.
9. **Settings da VC são quase todos de apresentação** (tamanho, grade, GM visível/modos, defaults de novos widgets). No web: tamanho e grade precisam afetar o canvas; GM visível/modos precisam ir ao engine (já existem como modos do GM no protocolo); defaults de tamanho são preferência local, não `.qxw`. O `.qxw` só guarda `Size`, `Grid` e `GrandMaster` (`vcproperties.cpp:306-365`).
10. **Páginas e solo são interação de tela + engine**: página esconde/desabilita mas não para funções; solo exclusivo dispara `functionStarting` e para os irmãos. A UI web precisa desenhar os controles de página no header do frame e mandar `frame.set_page`/`next_page`/`prev_page`; hoje `frame.set_page` existe no schema mas a UI nunca envia (research 05 §1.4).
11. **Atalhos de widget ≠ atalhos de edição**: teclas de widget só são entregues em Operate; atalhos de edição só em Design/live edit (`virtualconsole.cpp:2612-2643`). A UI web deve manter dois mapas de teclado separados (ticket 14), com `F11` no mapa de tela e `Ctrl+Shift+…` no de edição.
12. **O que desenhar por tipo**: a tabela §8 dá tamanho default, caption e os estados visuais mínimos (Inactive/Active/Monitoring do botão, valor do slider, página do frame, header do solo). Os 7 tipos que a UI web hoje joga em `kind: "other"` (research 05 §0) precisam pelo menos de placeholder com geometria e caption — o fork desenha todos.

---

## Decisões em aberto (para o mapa/spec)

- **Lado do GM**: fork à esquerda; mapa fixa à direita. Registrar a divergência e o motivo (o mapa já decidiu; falta a spec dizer que é adaptação deliberada).
- **Biblioteca e inspetor**: não há implementação de referência no fork (M2/M3 são só TODO). A spec terá que desenhar por conta própria; nenhum comportamento observável a copiar.
- **Multi-seleção**: manter "só Shift, arrasta um por vez" ou evoluir para grupo (o fork não tem)? Afeta undo, alinhamento e drag.
- **Undo de Frame** (estrutural, com filhos) — aberto no M1.5; decidir se a v1 web cobre.
- **Delete**: manter confirmação modal e perda do histórico, ou divergir?
- **Quirk do Add group** (habilitado com widget não-container): preservar ou corrigir?
- **Defaults de tamanho** (QSettings, valores inconsistentes): onde vivem no web e se valem só para novos widgets.
- **Zoom**: copiar passos 1,25/0,8 sem limite/percentual, ou definir limites/indicador (não existe no fork).
- **Fit**: reaplicar ao redimensionar a janela? O fork não reaplica.

---

## Fontes

- Composição/toolbar/menus/shortcuts: `ui/src/virtualconsole/virtualconsole.cpp:369-393, 530-768, 770-937, 939-1033, 1105-1366, 1672-1748, 1968-1991, 2377-2543, 2549-2654, 2674-2853`; `virtualconsole.h:199-277, 450-500`.
- Canvas/zoom/foco: `virtualconsole.cpp:1726-1757, 2402-2415, 2525-2543`; `git show HEAD:ui/src/virtualconsole/virtualconsole.cpp` (QScrollArea).
- Widget base/selection/guias: `ui/src/virtualconsole/vcwidget.cpp:54, 1208-1264, 1280-1494, 1500-1755`; `vcwidget.h:614-664`.
- Context menu: `vcwidget.cpp:1254-1274, 1595-1640`; `virtualconsole.cpp:939-965`; `vcframe.cpp:1479-1516`; `vcbutton.cpp:883-891`.
- Settings: `ui/src/virtualconsole/vcproperties.cpp:34-46, 197-365`; `vcpropertieseditor.cpp:56-249, 401-453`; `vcproperties.ui:41-888`; `virtualconsole.cpp:1372-1404`.
- Frames/páginas/solo: `ui/src/virtualconsole/vcframe.cpp:58-472, 479-647, 695-766, 922-998, 1304-1429, 1479-1560`; `vcframeproperties.cpp:40-252`; `vcframepageshortcut.cpp:28-118`; `vcsoloframe.cpp:40-268`; `vcsoloframeproperties.cpp:29-60`.
- Defaults/estados: `vcbutton.cpp:64, 81-135, 1054-1181`; `vcslider.cpp:66, 114-206, 488-573, 1345-1364`; `vcspeeddial.cpp:47, 76-200`; `vcxypad.cpp:120-190`; `vccuelist.cpp:160-258`; `vclabel.cpp:43, 146-158`; `vcclock.cpp:45-70, 555-582`; `vcaudiotriggers.cpp:43, 55-155`; `vcmatrix.cpp:52, 195-278`; `addvcbuttonmatrix.cpp:55-74`; `addvcslidermatrix.cpp:32-34`.
- Dock/GM: `ui/src/virtualconsole/vcdockarea.cpp:28-61`; `ui/src/grandmasterslider.cpp:34-166`.
- App/shell: `ui/src/app.cpp:270-271, 624, 636-657, 690-691, 1132-1135`; `ui/src/app.ui:211-226`.
- Planejamento do redesenho: `docs/VC-REDESIGN-TODO.md:10-92`.
- Testes da working tree: `ui/test/vcwidget/vcwidget_test.cpp:838-1234`; `ui/test/vcproperties/vcproperties_test.cpp:49-56`; `ui/test/vcbutton/vcbutton_test.cpp:71-80`; `ui/test/vclabel/vclabel_test.cpp:65-72`; `ui/test/vcxypad/vcxypad_test.cpp:72-80`.
- Contexto Open Lights: `GLOSSARY.md:39-41`; `SPEC.md:13-16`; `.scratch/web-version/research/01-inventario-de-features.md:260-281`; `.scratch/construcao/notes/f11-semantica-vc.md:63-67`; `.scratch/virtual-console/research/05-lacunas-open-lights.md`.