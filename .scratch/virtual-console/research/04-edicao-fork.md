# Edição da Virtual Console no fork (M1/M1.5) — o que a UI web precisa reproduzir

> Ticket: [04-edicao-fork.md](../issues/04-edicao-fork.md) · Data: 2026-11-17 · Status: rascunho
>
> **Fonte primária**: fork `qlcplus-LEGACY` (somente leitura), `ui/src/virtualconsole/` + `docs/VC-REDESIGN-TODO.md` + `ui/src/app.cpp`/`app.ui`. Linhas citadas são da **árvore de trabalho** (M1/M1.5 não commitados; commits `04c7df1cd`/`b434ba30c` já levaram parte da grade). Comparações com upstream `f442b9882` via `git diff`.
> **Legenda**: `[upstream]` = igual ao upstream; `[fork M1]` = grade/guias/nudge/align/zoom/foco (TODO M1); `[fork M1.5]` = undo/redo, delete por ocultação, diálogos parented (TODO M1.5). `[wt]` = árvore de trabalho não commitada.
> **Contexto já mapeado** (não repetido): operação em `.scratch/construcao/notes/f11-semantica-vc.md`; forma XML dos widgets em `.scratch/web-version/research/03-corpus-qxw.md` §2.3 (corrigido abaixo num ponto: o tag do Animation é `Matrix`, não `Animation`).
> **Escopo**: autoria/edição (modelo, criação, seleção, geometria, clipboard, undo, páginas, XML). Diálogos de propriedades por tipo e a futura biblioteca/inspetor M2/M3 ficam para os tickets 09/10/15.

---

## 0. Gist para o porte

1. **Não existe modelo de documento da VC**: o "modelo" é a própria árvore de QWidgets (`VCFrame` raiz → filhos), e o XML é um dump/load dessa árvore (`VirtualConsole::saveXML`/`loadXML`, `virtualconsole.cpp:2859-2914`). Geometria, aparência e propriedades vivem no QWidget; o `saveXML` de cada tipo as lê de volta. O undo guarda **ponteiros crus** para os widgets.
2. **ID é estado do widget, não do XML**: alocado por `newWidgetId()` (`virtualconsole.cpp:412-423`), reatribuído em conflito/id inválido no load (`postLoad`, `:2931-2971`) e gravado no próximo save. A UI web precisa de IDs estáveis e únicos para o round-trip.
3. **Apagar = esconder** `[fork M1.5]`: o widget vira filho de um `m_undoHolder` oculto (`virtualconsole.cpp:375-376, 1856-1908`); o XML só serializa a árvore de `contents()`, então o apagado não é salvo. O undo o religa com o mesmo ID e subtree.
4. **Undo/redo** `[fork M1.5]`: `QUndoStack` único, limite 100 (`:532-540`), comandos `VCLayoutCommand`/`VCCaptionCommand`/`VCWidgetVisibilityCommand`/`VCWidgetStateCommand` (`:77-214`). Só vale em Design **ou** live edit (`:2820-2824`, `:2700-2702`).
5. **Grade** `[fork M1]`: X/Y separados, visível/snap configuráveis (`vcproperties.h:55-62, 90-115`), default 10×10 visível+snap (`vcproperties.cpp:36-39`); snap só em move/resize interativos (`vcwidget.cpp:1280-1353`) e nunca no frame raiz (`vcframe.cpp:114-119`); Alt ignora grade e guias (`vcwidget.cpp:1702-1746`).
6. **Guias inteligentes** `[fork M1]`: tolerância 6px contra bordas/centros de irmãos visíveis (`vcwidget.cpp:54, 1363-1484`), desenhadas por um overlay transparente (`virtualconsole.cpp:216-252, 1968-1991`).
7. **Nudge** `[fork M1]`: setas movem 1px, Shift move 1 célula da grade; **só em `Doc::Design`**, não em live edit; usa a largura da grade para os dois eixos (`virtualconsole.cpp:2549-2610`).
8. **Align/Distribute/Same size** `[fork M1]`: agrupam por pai; distribuir exige ≥3; referência = **último selecionado do grupo**; 1 comando de undo por operação (`virtualconsole.cpp:1993-2111`).
9. **Z-order não é persistido**: `raise()`/`lower()` (`virtualconsole.cpp:2276-2302`) mudam stacking do Qt, mas `saveXML` grava na ordem de criação (`vcframe.cpp:1433-1445`) e o `Visible` do `WindowState` é **ignorado no load** (`vcwidget.cpp:1174-1202`; loaders usam só `setGeometry`).
10. **Páginas**: multipage é do `VCFrame` (SoloFrame herda); `slotSetPage` mostra/esconde por `m_pagesMap` (`vcframe.cpp:577-647`); widget novo entra na página corrente (`virtualconsole.cpp:1058-1071`); trocar de página marca o doc sujo (`vcframe.cpp:643`).
11. **SoloFrame**: exclusividade por conexão de `functionStarting` dos filhos cujo solo parent mais próximo é o frame (`vcsoloframe.cpp:107-179`); `Mixing`/`ExcludeMonitored` no XML.
12. **Live edit**: só em Operate (`virtualconsole.cpp:2674-2702`); `VCWidget::mode()` devolve `Design` nesse estado (`vcwidget.cpp:1242-1248`), então a edição inteira funciona com o show rodando e o mesmo stack de undo — a UI web precisa permitir mutação sem parar o engine.

---

## 1. Modelo de autoria, IDs e ciclo de vida

### 1.1 Onde mora o estado

| Estado | Onde vive | Salvo no XML? |
|---|---|---|
| Árvore/parentesco | QWidget parent (`VCWidget*`), frame raiz = `contents()` | sim (aninhamento) |
| ID | `VCWidget::m_id` (`vcwidget.cpp:108-123`) | sim (`ID`, se ≠ `UINT_MAX`) |
| Página | `VCWidget::m_page` (`vcwidget.cpp:214-222`) | sim (`Page`, se ≠ 0) |
| Geometria | QWidget geometry | sim (`WindowState`) |
| Aparência | QPalette/frame style/font + flags `m_hasCustom*` | sim (`Appearance`) |
| Seleção/clipboard | `m_selectedWidgets`/`m_clipboard` no VC (`virtualconsole.h:167-171`) | não |
| Undo | `m_undoStack` em memória | não |
| Zoom/foco/modais | `m_view` transform / flags | não |
| Página corrente | `VCFrame::m_currentPage` | sim (`Multipage CurrentPage`) |

### 1.2 Alocação de IDs `[upstream]`

- `newWidgetId()` (`virtualconsole.cpp:412-423`): devolve `m_latestWidgetId` e só o incrementa na chamada seguinte (o `while` testa `m_widgetsMap.contains`); pula `invalidId()` = `UINT_MAX` (`vcwidget.cpp:120-123`). Primeiro ID da sessão = **0**.
- `addWidgetInMap()` (`virtualconsole.cpp:2455-2486`): registra `id → widget` em `m_widgetsMap` (`virtualconsole.h:456`); ID inválido ou conflitante ganha ID novo.
- `postLoad()` (`virtualconsole.cpp:2931-2971`): reconstroi o mapa após o load e reatribui IDs inválidos/duplicados; o ID novo é o que vai para o próximo save. `m_latestWidgetId` não é avançado para o máximo carregado — o primeiro widget novo após o load varre o mapa até achar um buraco (`newWidgetId`).
- `m_latestWidgetId = 0` em `resetContents()` (`:2438`, novo arquivo/load). Há também um reset "quando `contents()` não tem filhos" em `updateActions` (`:1031-1032`) que na prática **não dispara**: o `VCGuideOverlay` é filho de `m_contents` (`:2432`) e entra em `children()`.
- **Reúso de ID (quirk)**: apagar remove o widget do mapa (`:1896`) mas o mantém vivo no `undoHolder`. Um widget novo pode receber o mesmo ID; o undo do delete então registra de novo o ID antigo e **sobrescreve a entrada do mapa** (`addWidgetTreeToMap`, `:1822-1830`). Para a web: IDs monotônicos, nunca reutilizar enquanto houver histórico.

### 1.3 Criação `[upstream]` + matrizes `[fork M1]` (snap das matrizes)

- Fluxo: `slotAddX()` (`virtualconsole.cpp:1105-1366`) → `closestParent()` (`:1039-1056`: último selecionado que aceita filhos, senão `contents()`) → construtor do widget → `setupWidget()` (`:2488-2515`) → `m_doc->setModified()`.
- `setupWidget`: `addWidgetInMap` + `connectWidgetToParent` + `show()` + `move(parent->lastClickPoint())` (com snap default `true`, ver §3.1) + seleciona o novo widget. Um `QTimer::singleShot(0)` registra o comando de undo "Add widget" (só depois que o construtor/matriz termina de popular o widget).
- `lastClickPoint()` = último `mousePress` **naquele pai** (`vcwidget.cpp:1491-1494, 1591, 1600`); nunca clicado → `(0,0)` (novos widgets empilham no canto). Não há cascata/offset.
- Framing de undo: `VCWidgetVisibilityCommand` com `visible=true` no add; undo = `setWidgetVisible(false)` (esconde), redo = religa (`:148-181`).
- Matrizes de botões/sliders (`slotAddButtonMatrix` `:1116-1186`, `slotAddSliderMatrix` `:1199-1253`) `[fork M1]`: criam um `VCFrame`/`VCSoloFrame` sem header, `setAllowResize(false)`, `setAllowChildren(false)`, dimensionado com `snapValueToGrid` (`:254-266`) quando `gridSnap` liga (senão padding 10px), filhos posicionados sem snap, frame selecionado.
- Knob: `slotAddKnob` (`:1255-1267`) cria um `VCSlider` 60×90, estilo `WKnob`, caption "Knob %1".
- Adicionar com um widget selecionado: vai para o ancestral que aceita filhos (`closestParent`), não para o selecionado se ele não for container; as ações de Add ficam desabilitadas se o último selecionado não aceita filhos (`updateActions`, `:1012-1028`).

### 1.4 Defaults por tipo

| Tipo | Default | Fonte | Caption default |
|---|---|---|---|
| Button | 50×50 | `vcbutton.cpp:64, 106-110` | "Button N" (`:130-137`) |
| Slider | 60×200 | `vcslider.cpp:66, 191-197` | "Slider N" (`:230-237`) |
| Knob | 60×90 | `virtualconsole.cpp:1261-1266` | "Knob N" |
| Speed dial | **200×180** `[fork M1]` (upstream 200×175) | `vcspeeddial.cpp:47, 86-94` | "Duration" (`:87`) |
| XY pad | 230×230 | `vcxypad.cpp:160-169` | "XY Pad" (`:161`) |
| Cue list | 300×220 | `vccuelist.cpp:249-257` | "Cue list" (`:250`) |
| Label | 100×30 | `vclabel.cpp:41-43` | "Label" (`:42`) |
| Clock | 150×50 | `vcclock.cpp:61-63` | "" (`:62`) |
| Audio Triggers | 300×200 | `vcaudiotriggers.cpp:43, 140-144` | — |
| Animation (Matrix) | 160×120 | `vcmatrix.cpp:52, 194-202` | "Animation N" (`:222-229`) |
| Frame | 200×200 | `vcframe.cpp:58, 91-96` | "" |
| Solo frame | 200×200 | `vcsoloframe.cpp:60-67` | "" |

- Todos leem `QSettings` (`SETTINGS_*_SIZE`, `vcpropertieseditor.h:38-48`) e caem no default se ausente. O **diálogo de VC settings** grava esses QSettings no OK (`virtualconsole.cpp:1389-1400`), com fallbacks próprios que divergem dos construtores: Speed dial grava 200×175 (`vcpropertieseditor.cpp:108-120`) e Audio Triggers grava 200×200 (`:183-194`) — abrir as settings uma vez muda os defaults das próximas criações. Quirk a decidir na web (não reproduzir a divergência).
- Mínimo de qualquer widget: 20×20 (`vcwidget.cpp:74`).
- Novo Frame/SoloFrame: `canCollapse=true` → header visível, botão collapse + label + botão enable (`vcframe.cpp:303-368`), `allowChildren=true` (`:85`); `allowResize=true` default (`vcwidget.cpp:63, 493-512`).

### 1.5 Remoção e limpeza

- `slotEditDelete()` (`virtualconsole.cpp:1549-1607`) `[fork M1.5]`: pergunta em `QMessageBox`; filtra só os **top-level** da seleção (filhos vão junto com o pai, `:1560-1578`); `clearUndoHolder()` + `m_undoStack->clear()` + `beginMacro("Delete widgets")` (`:1580-1586`) — ou seja, **o delete descarta todo o histórico anterior** e registra só o próprio delete; cada widget vai para o `undoHolder` (`setWidgetVisible(false)` + comando). Clipboard e seleção são limpos.
- `clearUndoHolder()` (`:1842-1854`): deleta de verdade os widgets guardados por comandos descartados (com `m_suppressUndoClear` para não zerar o stack durante a limpeza).
- `slotWidgetDestroyed()` (`:1800-1809`): qualquer `VCWidget` destruído (ex.: multipage desligado, `resetContents`, fim do app) zera o stack — comandos guardam ponteiros crus.
- Upstream deletava imediatamente (`git show f442b9882:…virtualconsole.cpp:1175-1210`); o fork troca por ocultação para viabilizar undo.
- Não há comando "duplicar": duplicação = Copy + Paste (§5).

---

## 2. Seleção, arraste e redimensionamento

### 2.1 Seleção `[upstream]`

- `handleWidgetSelection()` (`vcwidget.cpp:1605-1640`): LMB sem Shift seleciona só o clicado se ele não estiver selecionado (clicar num já selecionado **preserva** a multi-seleção); Shift+LMB alterna (toggle); RMB seleciona se não selecionado (e abre menu).
- `setWidgetSelected`/`clearWidgetSelection` (`virtualconsole.cpp:453-501`) mantêm a lista na **ordem de seleção** (o `last()` é a referência de "mesmo tamanho" e define o custom menu).
- Frame raiz: clicar nele limpa a seleção; ele nunca é selecionável (`vcframe.cpp:1503-1516`).
- Não existe rubber-band/marquee, Ctrl+click, "select all", nem group drag: `mouseMoveEvent` move **apenas o widget clicado** (`vcwidget.cpp:1697-1755`), mesmo com vários selecionados.
- Seleção visual: retângulo pontilhado azul + handle de resize 16×16 no canto (`vcwidget.cpp:1531-1549`); SoloFrame desenha borda vermelha sempre (`vcsoloframe.cpp:227-267`).

### 2.2 Arraste/resize `[upstream]`

- `mousePressEvent` (`vcwidget.cpp:1552-1603`): em Design, LMB/MMB iniciam move; se o clique cai nos 10px finais de largura/altura e `allowResize()`, vira resize (`SizeFDiagCursor`); RMB abre o menu de edição; botão duplo abre propriedades (`:1681-1695`).
- `mouseReleaseEvent` (`:1642-1679`): se a geometria mudou desde o press (`m_geometryBeforeDrag`), empurra `VCLayoutCommand` "Move widget"/"Resize widget". `m_doc->setModified()` também é chamado a cada movimento (`:1725, 1748`).
- Indicador de resize é 10px de hitbox mas 16px de ícone; sem alças laterais.
- `move()`/`resize()` fazem clamp dentro do pai (`vcwidget.cpp:1336-1346`); se o widget for maior que o pai, o clamp calcula x/y negativos (não há segunda passada).

### 2.3 Grade `[fork M1]`

- Config: `VCProperties` com `gridSize` (QSize), `gridVisible`, `gridSnap`; default 10×10, ambos true (`vcproperties.cpp:36-39`; `VC_GRID_DEFAULT_SIZE` em `vcproperties.h:62`). UI: X/Y 1..1000, checks "Show grid"/"Snap to grid" (`vcpropertieseditor.cpp:58-75`; `vcproperties.ui:121-175`).
- Snap: `move(point, snap=true)`/`resize(size, snap=false)` (`vcwidget.cpp:1280-1353`) — só com `snap && canSnapToGrid()` aplicam `v - (v % grid)` (arredonda **para baixo**), eixos independentes; `move` ainda clampa no pai.
- **Assimetria de defaults**: `move(..., snap = true)` (header `vcwidget.h:623`) → criação (`setupWidget`) e paste snapam; `resize(..., snap = false)` (header `:619`) → tamanhos programáticos não. Align/nudge/snap-all usam `snap=false` explícito exceto o snap-all que usa o `move(pos)` default para forçar o snap.
- `canSnapToGrid()` = false só no frame raiz (`vcframe.cpp:114-119`); frames internos snapam normal.
- Grid desenhada só pelo frame raiz, só em Design, linhas a cada gx/gy com alpha 30 (`vcframe.cpp:1532-1559`).
- `Snap all positions to grid` (`virtualconsole.cpp:1759-1787`): percorre `m_widgetsMap`, liga `gridSnap` temporariamente, `move(widget->pos())`, registra `VCLayoutCommand` "Snap widgets to grid". Não muda tamanhos.
- Resize interativo respeita `contentMinimumSize()` (= `minimumSizeHint` ∪ `layout()->minimumSize()`) (`vcwidget.cpp:1304-1309, 1354-1361`); resize programático não.

### 2.4 Alt, guias inteligentes `[fork M1]`

- Alt durante move/resize desliga **grade e guias** (`snap = !(Alt)` em `vcwidget.cpp:1702`; `showGuides` só com `snap==true`, `:1709-1719, 1735-1742`).
- `smartSnapPosition` (`:1363-1423`): compara left/center/right e top/center/bottom do retângulo arrastado com os de cada irmão **visível** (`FindDirectChildrenOnly`, inclusive frames irmãos), tolerância 6px; escolhe o menor delta; devolve linha de guia em coordenadas do pai.
- `smartSnapSize` (`:1425-1484`): compara as bordas direita/baixo com os 3 pontos X/Y de cada irmão; aplica delta no width/height; min 1.
- Aplicação: primeiro snap de grade (`move`/`resize`), **depois** ajuste de guia por cima (`mouseMoveEvent`), ou seja a guia pode deslocar até 6px do grid; depois o mínimo de conteúdo (resize).
- Overlay: `VCGuideOverlay` transparente e mouse-through, filho de `m_contents`, linhas em azul `QColor(76,201,240)` (`virtualconsole.cpp:216-252`); `showGuides` mapeia do pai para `m_contents` (`:1968-1991`); escondido no press/release (`vcwidget.cpp:1575, 1648`).

### 2.5 Nudge `[fork M1]`

- `keyPressEvent` (`virtualconsole.cpp:2549-2610`): em `Doc::Design` com seleção, setas movem a seleção em 1px; Shift usa `qMax(1, gridSize().width())` — **a largura da grade para os dois eixos**. `move(..., false)` (não re-snapa), então o clamp de borda pode quebrar o alinhamento do grupo. Registra um `VCLayoutCommand` "Nudge widgets" por tecla.
- **Não funciona em live edit** (o teste é `m_doc->mode() == Doc::Design`, e live edit mantém `Doc::Operate`), apesar de o undo stack estar ativo nele.
- `eventFilter` (`:2612-2643`): em Design, setas no `QGraphicsView`/viewport são reencaminhadas para o nudge quando há seleção; em Operate, key press/release vão para `keyPressed`/`keyReleased`. Fora das setas em Design, teclas viram `keyPressed` (sem Ctrl, `:2606-2607`).

---

## 3. Alinhar, distribuir, mesmo tamanho, stacking `[fork M1]`

- Ações: `Align left/hcenter/right/top/vcenter/bottom`, `Distribute horizontal/vertical`, `Same width/height/size as last selected` (`virtualconsole.cpp:716-743`), no menu Edit → Align/Size e no menu do botão "Layout" da toolbar (`:845-866, 909-926`); habilitadas só com >1 selecionado (`:1009-1010`).
- `applyLayout(mode)` (`:1993-2111`):
  - Agrupa a seleção por `parentWidget()`; cada grupo é alinhado **dentro do pai** (não há align cross-frame) e cada grupo precisa de ≥2 (distribuir ≥3).
  - `bounds` = união das geometrias do grupo; `reference = group.last()` (último selecionado **do grupo**) para SameWidth/Height/Size.
  - Align: move left/center/right ou top/center/bottom para as bordas/centro de `bounds` (right/bottom com `- width + 1`).
  - Distribute: ordena o grupo por x (ou y), soma tamanhos, `gap = (bounds.size - totalSize) / (n-1)` (divisão inteira; sobreposição → gap negativo), reposiciona a partir da borda.
  - Same*: `r.setWidth/Height/Size(reference)`; aplicado via `resize(r.size(), false)` → Qt clampa no mínimo 20×20 mas **não** no `contentMinimumSize`.
  - Um único `VCLayoutCommand` por operação, texto "Align widgets"/"Distribute widgets"/"Resize widgets" (`:2100-2109`).
- Stacking `[upstream]`: `Bring to front`/`Send to back` chamam `raise()`/`lower()` na ordem da seleção (último selecionado termina no topo) (`:2276-2302`); **sem undo**, só `setModified()`.
- **Z-order não sobrevive ao save**: `QWidget::raise()` não reordena a lista de filhos do QObject; `VCFrame::saveXML` grava `findChildren` na ordem de criação (`vcframe.cpp:1433-1445`) e o `loadXML` cria na ordem do XML (`:1157-1296`) — o mais novo fica no topo ao carregar. Não existe atributo/ordem de z no formato. (Decisão em aberto nº D2.)

---

## 4. Clipboard (cut/copy/paste) `[upstream]` + undo de paste `[fork M1.5]`

- Estado: `m_clipboard` = lista de **ponteiros** para widgets; `m_editAction` ∈ {None, Cut, Copy} (`virtualconsole.h:167-174`; `virtualconsole.cpp:1418-1456`).
- `Cut` **não remove nada** na hora: guarda a lista; a remoção só acontece no Paste (comentário `:1420-1422`). `Copy` idem, sem side-effect.
- `slotEditPaste()` (`:1458-1547`):
  - destino = `closestParent()` (o container do último selecionado, senão frame raiz);
  - calcula o bounding rect do clipboard e reposiciona o conjunto para que seu top-left caia no `lastClickPoint()` do destino;
  - **Cut**: `disconnectWidgetFromParent` no pai antigo, `setParent(destino)`, `connectWidgetToParent` (página = página corrente do destino; submaster reconnectado), `move`, `show`; **não é undoable** e não preserva a página original;
  - **Copy**: `widget->createCopy(destino)` por item (frame copia filhos recursivamente, `vcframe.cpp:843-916`), `addWidgetInMap` (IDs novos), `connectWidgetToParent`, `move`, `show`; `[fork M1.5]` empurra `VCWidgetVisibilityCommand` "Paste widget" por cópia cujo pai é frame (`:1540-1542`) → paste é undoable (esconde/religa a cópia);
  - clipboard de Cut é limpo ao colar; o de Copy persiste; **nada é selecionado após colar**; não há paste no sistema operacional.
- Cópia de frame: preserva header/enable/multipage/pages loop/keys/shortcuts, copia filhos diretos de todas as páginas com a mesma `page` e chama `slotSetPage(currentPage)` (`vcframe.cpp:857-916`).
- Guardo de borda: só evita colar um widget nele mesmo (`widget == parent`); não há proteção contra colar um frame dentro de um descendente.

---

## 5. Undo/redo `[fork M1.5]`

- `QUndoStack` único do VC criado em `initActions` com `setUndoLimit(100)` (`virtualconsole.cpp:532-540`); ações Undo/Redo com `QKeySequence::Undo/Redo` (Ctrl+Z / Ctrl+Shift+Z no Mac), no menu Edit e na toolbar (`:796-797, 893-894`).
- Comandos (definidos em `virtualconsole.cpp:76-214`):
  - `VCLayoutCommand`: listas paralelas widget/before/after de `QRect`; `apply` usa `move(topLeft,false)` + `resize(size,false)`.
  - `VCCaptionCommand`: captions before/after.
  - `VCWidgetVisibilityCommand`: `undo/redo` via `VirtualConsole::setWidgetVisible`; primeiro redo é no-op (`m_firstRedo`) porque o widget já está no estado pedido. Usada para add, delete e paste.
  - `VCWidgetStateCommand`: `restoreFrom(before/after)` — snapshots de widget inteiro por `createCopy`.
- Ativação: o stack fica ativo só se `Doc::Design` **ou** live edit (`slotModeChanged`, `:2820-2824`; `toggleLiveEdit`, `:2700-2702`); `setActive(false)` desabilita as ações (inclusive o atalho).
- Quem empurra comando:
  - move/resize interativo (`vcwidget.cpp:1650-1668`);
  - nudge, snap-all, align/distribute/same (via `pushGeometryCommand`, `virtualconsole.cpp:1789-1798`);
  - rename (`renameWidgets`, `:1637-1657`);
  - add (via `singleShot` em `setupWidget`, `:2500-2514`);
  - delete (macro; §1.5);
  - paste-cópia (por widget);
  - propriedades de widget **simples** (`editWidgetProperties`, `:1919-1966`): tira snapshot `createCopy` antes/depois, compara XML para evitar no-op, `disconnect` dos sinais de input do clone; **pula containers/frames** (`allowChildren`, comentário `:1924-1926`).
- Quem **não** tem undo: stacking, frame style, cores/fonte/background (menu), pan/zoom/foco, páginas (multipage on/off, clone, troca de página), propriedades de Frame, cut, exclusão de filhos ao desligar multipage, edição de inputs/keys, settings da VC (grade/tamanho/GM).
- Zera o stack: delete (`:1584`), `resetContents`/load (`:2381-2382`), qualquer widget destruído (`slotWidgetDestroyed`, `:1800-1809`; inclui desligar multipage e fechar app). Não zera ao salvar.
- `clearUndoHolder` + stack.clear no delete significa que o histórico anterior é perdido a cada exclusão — o delete em si é reversível, mas tudo antes dele não.
- Undo não "limpa" o dirty: os comandos chamam `move`/`setCaption`/`setWidgetVisible`, todos com `setModified()` (ex.: `vcwidget.cpp:1351`, `:440`).

---

## 6. Deletar = ocultar (contrato observável)

`setWidgetVisible(parent, widget, visible)` (`virtualconsole.cpp:1856-1908`) `[fork M1.5]`:

- visível=true: re-parenteia no frame, re-registra a página (preserva `page()`), re-registra subtree no mapa, `setEnabled(true)`, `show()`, seleciona o widget, reativa conexão de SoloFrame se Operate.
- visível=false: desconecta do mapa de páginas, remove subtree do mapa, remove da seleção e do clipboard, `setParent(m_undoHolder)`, `setEnabled(false)`, `hide()`.
- Consequências para a web: o widget apagado **não sai do documento XML** (o `saveXML` percorre só `contents()`), mas continua vivo em memória com o mesmo ID/subtree para o undo; se o arquivo for salvo e recarregado, o apagado some de vez. O equivalente web pode recriar do XML no redo, desde que preserve ID e subtree.

---

## 7. Frames, páginas, parentesco e SoloFrame

### 7.1 Parentesco

- Aceita filhos: só `Frame`/`SoloFrame` (`allowChildren=true` em `vcframe.cpp:85`; `allowChildren` de `VCWidget` default false e **não é salvo**, `vcwidget.h:316-327`).
- `connectWidgetToParent` (`virtualconsole.cpp:1058-1082`): se o pai é Frame/Solo, `widget->setPage(frame->currentPage())` + `frame->addWidgetToPageMap(widget)`; senão `page=0`; slider conecta `submasterValueChanged` ao pai.
- `disconnectWidgetFromParent` (`:1084-1103`): remove da page map e desconecta submaster.
- O frame raiz (`contents()`) é `VCFrame` sem ID, não selecionável, não sincroniza geometria programática (`canSnapToGrid=false`) e tem tamanho vindo de `Properties/Size` (`resetContents`, `:2402-2414`).

### 7.2 Páginas

- `setMultipageMode(bool)` (`vcframe.cpp:374-472`): liga/desliga a UI (botões prev/next, combo) e, ao ligar, mapeia **todos os descendentes** em `m_pagesMap` (inclui netos — quirk: um widget interno de um frame aninhado é escondido se sua `page` ≠ página corrente).
- `setTotalPagesNumber(n)` (`:479-499`): adiciona/remove `VCFramePageShortcut`; UI limita 1..100 (`vcframeproperties.ui:161-167`).
- `currentPage()` = 0 se não-multipage (`:506-511`).
- `addWidgetToPageMap`/`removeWidgetFromPageMap` (`:577-585`) e `slotSetPage` (`:613-647`): para cada widget do mapa, página atual → `setEnabled(true)+show()+updateFeedback()`; outras → `setEnabled(false)+hide()`; `m_doc->setModified()` + `emit pageChanged`. Trocar de página **para funções não** (f11 §1.4).
- Navegação: `slotNextPage`/`slotPreviousPage` com `m_pagesLoop` (`:587-611`); combobox e atalhos por página (`:532-565`, `:747-766`); input externo com source ids `next=0, previous=1, enable=2, shortcuts base=20+page` (`vcframe.h:68-72`, `vcframe.cpp:60-63`).
- `VCFramePageShortcut` (`vcframepageshortcut.cpp`): `page`, `name` (default "Page: N", `:45-51`), `Input` e `Key`; XML `<Shortcut Page=".." Name="..">` (`:98-118`).
- Propriedades (diálogo, `vcframeproperties.cpp`): nome, allowChildren, allowResize, header, enable button, multipage on/off, total pages, pages loop, clone first page, keys/inputs de enable/prev/next e por página. `applyProperties` (`vcframe.cpp:922-998`):
  - multipage + `cloneWidgets` + mapa não vazio: para pg=1..N-1 copia os filhos diretos de `page==0` (`createCopy`), `setPage(pg)`, `remapInputSources(pg)`, `show()`, registra no mapa, e roda o mesmo para descendentes de frames não-multipage; depois `slotSetPage(0)`. **Sem undo.**
  - multipage desligado: `setTotalPagesNumber(1)`, **deleta imediatamente** os widgets com `page>0` (`:976-986`), sem undo (e o delete dispara `slotWidgetDestroyed` → stack zerado).
- Widget novo dentro de um frame multipage nasce na página corrente; não há como mudar a página de um widget depois (fora do clone/delete acima).
- `VCFrame::loadXML` chama `slotSetPage(currentPage)` no fim (`:1312`), então a visibilidade carregada é recomputada pela página, não pelo `Visible`.

### 7.3 SoloFrame

- `VCSoloFrame` é um `VCFrame` com tag XML própria `SoloFrame` (`vcsoloframe.cpp:218-221`).
- Exclusividade: `updateChildrenConnection(bool)` (`:107-127`) conecta `functionStarting(fid,intensity)` → `slotWidgetFunctionStarting` apenas nos filhos cujo **SoloFrame ancestral mais próximo** é este (`thisIsNearestSoloFrameParent`, `:146-160`). `slotWidgetFunctionStarting` (`:162-179`) chama `notifyFunctionStarting(fid, mixing ? intensity : 1.0, excludeMonitored)` em todos os outros filhos (efeitos em f11 §1.4).
- Conexões: ativas em Operate e desligadas em Design/live edit (`slotModeChanged` `:129-134`, `setLiveEdit` `:136-144`).
- Flags: `Mixing` (passa a intensidade; save sempre True/False) e `ExcludeMonitored` (só grava quando true) (`vcframe.cpp:1098-1111, 1357-1368`); diálogo próprio (`vcsoloframeproperties.cpp`) com os mesmos campos de frame.
- Clone multipage dentro de SoloFrame: guarda `multiPageFrame` para não tentar remapear páginas aninhadas (`vcframe.cpp:941-963`).

---

## 8. Live edit, dirty/save e fronteira UI↔XML

### 8.1 Live edit `[upstream]`

- Acionado pela ação global "Toggle Virtual Console Live edit" (`app.cpp:1132-1135`; `app.ui:211-223`) só em Operate (`enableEdit`/`disableEdit` em `app.cpp:643-656`); sem atalho.
- `VirtualConsole::toggleLiveEdit()` (`virtualconsole.cpp:2674-2702`): alterna o flag; propaga `setLiveEdit` a todos os widgets do mapa + `contents()`; ativa o undo stack (`m_undoStack->setActive(m_liveEdit)`).
- `VCWidget::mode()` (`vcwidget.cpp:1242-1248`): durante live edit devolve `Doc::Design` e "esconde" o Operate dos handlers de mouse/teclado → a edição inteira (seleção, drag, alinhar, undo) funciona com o show rodando. Exceção: nudge e event filter usam `m_doc->mode()` diretamente, então **setas não movem** em live edit.
- `enableEdit()`/`disableEdit()` (`virtualconsole.cpp:2709-2818`): habilitam/desabilitam grupos de ações, setam/limpam atalhos de edição (add Ctrl+Shift+X, cut/copy/paste Ctrl+X/C/V, Delete, Properties Ctrl+E, cores Shift+B/I/F, frame Shift+S/R, stacking Shift+↑/↓) e mostram/escondem a toolbar. `disableEdit` devolve o foco a `m_contents`.
- `slotModeChanged` (`:2820-2853`): Design→Operate esconde ferramentas; Operate→Design cancela live edit (`cancelLiveEdit` nos widgets) ou liga as ferramentas.
- Para a web: operação e edição compartilham o mesmo canvas; o modo de edição é um estado de UI que não para o engine, e a mutação estrutural (add/delete/páginas) não deve exigir reload.

### 8.2 Dirty

- Um único `Doc::m_modified` (`engine/src/doc.cpp:322-336`; `setModified` nos setters). Marca sujo: move/resize (`vcwidget.cpp:1351, 1725, 1748`), add (`virtualconsole.cpp:1113` etc.), delete/setWidgetVisible (`:1907`), layout/snap-all (`:2109, 1786`), caption/cores/fonte/frame style (`vcwidget.cpp:294, 317, 353, 369, 440, 455`), troca de página (`vcframe.cpp:643`), collapse (`:295`), frame properties, settings da VC (`:1402`).
- Não marca: seleção, clipboard, zoom/foco, live edit em si, undo/redo de seleção, edição de página pelo combo? — **marca** (`slotSetPage`), inclusive navegar páginas para editar.
- Save: `App::saveXML` (`app.cpp:1439-1511`) escreve `Workspace` → `Creator` → engine (`Doc`) → `VirtualConsole` → `SimpleDesk`, em arquivo `.temp` com rename; se não for autosave, `resetModified()`. Autosave usa o mesmo caminho (`:551`). Fechar/abrir pede confirmação se `isModified` (`saveModifiedDoc`, `:799-835`); em Operate, New/Open ficam desabilitados (`:637-647`), e voltar para Design com funções rodando pergunta antes e chama `stopAllFunctions()` (`:604-620`).
- Undo/redo não persistem, não são limpos no save, e o dirty não é revertido por undo.

### 8.3 O que é UI-only (não vai ao XML)

Seleção e ordem de seleção; clipboard/cut pendente; undo/redo e `undoHolder`; zoom; modo foco F11; overlays de guia; live edit (`m_liveEdit`); posição/tamanho da janela da VC e diálogos; estado de drag. O `Visible` do `WindowState` é gravado mas **ignorado no load** — visibilidade efetiva = página + disabled.

---

## 9. Representação XML da VC (contrato de edição)

### 9.1 Envelope

`VirtualConsole::saveXML` escreve `<VirtualConsole>` com **frame raiz e depois Properties** (`virtualconsole.cpp:2896-2914`); o load aceita qualquer ordem e descarta tags desconhecidas com warning (`:2867-2891`; idem `VCFrame::loadXML` para filho desconhecido, `vcframe.cpp:1297-1301`). Dentro do `<Workspace>`, o elemento é posicionado em `App::saveXML` (`app.cpp:1470-1477`).

```xml
<VirtualConsole>
  <!-- frame raiz (contents): sem ID, sem WindowState, sem props de frame -->
  <Frame Caption="">
    <Appearance>
      <FrameStyle>Sunken</FrameStyle>                 <!-- Sunken|Raised|None -->
      <ForegroundColor>Default</ForegroundColor>      <!-- "Default" | decimal ARGB -->
      <BackgroundColor>Default</BackgroundColor>
      <BackgroundImage>None</BackgroundImage>         <!-- "None" | caminho normalizado -->
      <Font>Default</Font>                            <!-- "Default" | QFont::toString -->
    </Appearance>
    <!-- widgets filhos, na ordem de criação (findChildren) -->
  </Frame>
  <Properties>
    <Size Width="1920" Height="1080"/>
    <Grid X="10" Y="10" Visible="1" Snap="1"/>        <!-- fork M1 -->
    <GrandMaster Visible="1" ChannelMode="Intensity" ValueMode="Reduce" SliderMode="Normal">
      <Input Universe="0" Channel="0"/>
    </GrandMaster>
  </Properties>
</VirtualConsole>
```

### 9.2 Widget comum (`VCWidget`, `vcwidget.cpp`)

- Atributos: `Caption` (sempre), `ID` (se ≠ `UINT_MAX`), `Page` (se ≠ 0) — `saveXMLCommon` `:1034-1049`; load `:851-871`.
- `Appearance` (filhos acima) — save `:1052-1095`, load `:873-929`; cores em ARGB decimal (`QColor::rgb()`), fonte via `QFont::toString`.
- `WindowState Visible X Y Width Height` (`:1151-1171`); no load **todos os loaders só usam x/y/w/h** (`:1174-1202`; exemplos `vcbutton.cpp:930-936`, `vclabel.cpp:99-107`, `vcframe.cpp:1041-1050`).
- `Input` (zero ou mais, aninhados no contexto do tipo ou dentro de sub-elementos) com `Universe`, `Channel` e, opcionalmente, `LowerValue`, `UpperValue`, `MonitorValue` (feedback) — save `:1103-1143`, load `:931-960`. **O id do input source não vai no XML**: é implícito pela posição (ex.: `<Flash>` do slider), e o atributo `ID` de dialetos QLC5 é ignorado.
- `Key` (texto, conforme o tipo).

### 9.3 Por tipo (tags e filhos imediatos)

| Tipo | Tag | Filhos/atributos próprios (refs) |
|---|---|---|
| Frame | `Frame` | `AllowChildren`, `AllowResize`, `ShowHeader`, `ShowEnableButton`, `Collapsed`, `Disabled`, `Enable` (Key+Input), `Multipage PagesNum CurrentPage`, `Next`, `Previous`, `Shortcut Page Name` (Input/Key), `PagesLoop`; save `vcframe.cpp:1321-1451`, load `:1016-1319` |
| SoloFrame | `SoloFrame` | idem + `Mixing`, `ExcludeMonitored`; `vcsoloframe.h:36-38`, `vcframe.cpp:1098-1111, 1357-1368` |
| Button | `Button` | attr `Icon`; `Function ID`, `Action` (texto; attrs `Override`/`ForceLTP`/fade), `Key`, `Intensity Adjust` (% texto), `Input`; `vcbutton.cpp:992-1048` |
| Slider | `Slider` | attrs `WidgetStyle`, `InvertedAppearance`, `CatchValues`; `Mode` (attrs `ValueDisplayStyle`, `ClickAndGoType`, `Monitor`; texto Level/Playback/Submaster/GlobalTransition), `OverrideReset`, `Level LowLimit HighLimit Value` + `Channel Fixture`, `Playback` (`Function`, `Flash`), `Input`; `vcslider.cpp:1866-1970` |
| XY Pad | `XYPad` | attr `InvertedAppearance`; `Fixture` (pan/tilt), `RangeWindow`, `Pan`, `Tilt`, `PanFine`, `TiltFine` (Input por eixo); `vcxypad.cpp:1243-1300` |
| Speed dial | `SpeedDial` | `Visibility`, `AbsoluteValue Minimum Maximum` (Input), `Tap`/`Mult`/`Div`/`MultDivReset`/`Apply` (Input), `ResetFactorOnDialChange`, `Time`, `Key`/`*Key`, `Function FadeIn FadeOut Duration`, `Preset ID Factor Name Value`; `vcspeeddial.cpp:1046-1148` (+ `vcspeeddialpreset.cpp`) |
| Cue list | `CueList` | `Chaser`, `PlaybackLayout`, `NextPrevBehavior`, `Next`/`Previous`/`Playback`/`Stop` (Key+Input), `SlidersMode`, `CrossLeft`/`CrossRight`; `vccuelist.cpp:1764-1820` |
| Label | `Label` | só comum; `vclabel.cpp:121-138` |
| Clock | `Clock` | attrs `Type` e (Countdown) `Hours/Minutes/Seconds`; `Schedule Func Time`, `Play`/`Reset` (Key+Input); `vcclock.cpp:500-545, 639` |
| Audio Triggers | `AudioTriggers` | attr `BarsNumber`; `Key`, `Input`, `VolumeBar`/`SpectrumBar`; `vcaudiotriggers.cpp:680-740` |
| Animation | `Matrix` ⚠️ | `Function ID` (attr `InstantApply`), `Visibility`, `Input`, `Control`; `vcmatrix.h:43-56`, `vcmatrix.cpp:1538-1570` |

⚠️ O tag do Animation é **`Matrix`** (não `Animation`); `.scratch/web-version/research/03-corpus-qxw.md` §2.3 lista `Animation` por engano.

### 9.4 O que o round-trip perde (relevante para o contrato)

- `Visible` ignorado no load (recomputado por página/disabled).
- Z-order não representado (fica a ordem de criação; raise/lower se perdem no save).
- Tags/atributos desconhecidos são descartados com warning (`skipCurrentElement`) — **não dá para guardar metadados de edição da web no `.qxw`** sem perdê-los no próximo save do fork.
- IDs inválidos/duplicados são reatribuídos no load e reescritos no save.
- `<Frame>` raiz sem `WindowState`/props; se um arquivo antigo tiver, o load aceita e pode sobrescrever o tamanho na ordem de leitura.
- Atributo `Page` só existe se ≠ 0; página corrente do multipage é persistida (`Multipage CurrentPage`).
- Valores de runtime que **são** persistidos (exceções à regra "runtime ≠ XML"): `Slider/Level Value`, `XYPad Pan/Tilt Position`, `SpeedDial Time` (f11 §1.2).

---

## 10. O que a UI web precisa reproduzir (contrato, sem decisão de produto)

**Modelo (fonte de verdade própria, não Qt)**
1. Árvore de widgets tipada com `id` estável, `type`, `parentId`, `page`, `caption`, geometria e props por tipo; operações de edição explícitas (criar/apagar/mover/resize/reparent), com o XML derivado no save — não editar o XML por round-trip a cada gesto.
2. IDs monotônicos, nunca reutilizados com histórico vivo; manter IDs ao recriar via undo/redo e ao salvar.
3. Defaults por tipo da tabela §1.4 (um único conjunto — resolver as divergências QSettings do fork).
4. Parentesco só em Frame/SoloFrame; novo widget entra na página corrente do frame de destino; frame raiz sem ID/página/props, tamanho vindo de Properties.

**Interação**
5. Seleção: single, Shift-toggle, clique em já-selecionado preserva o conjunto; ordem de seleção define a referência de Same size e o menu contextual; sem marquee (ou decisão explícita nº D5).
6. Move com drag (LMB; MMB opcional), resize com handle e mínimo de conteúdo; clamp no pai; snap de grade só interativo, X/Y separados, arredonda para baixo; Alt desliga grade e guias; guias de borda/centro (6px) contra irmãos visíveis.
7. Nudge por setas (1px / Shift = grade), desfazer por passo; decidir o eixo do Shift (D9) e se funciona em edição ao vivo (o fork não).
8. Align/distribute/same size com as mesmas regras (por pai, ≥2/≥3, referência = último selecionado do grupo, 1 undo por operação).
9. Stacking trazer-para-frente/enviar-para-trás; decidir persistência de z-order (D2).

**História e ciclo de vida**
10. Undo/redo agrupado por gesto (drag inteiro = 1 passo, nudge por tecla, macro no delete de vários), limite ~100, ativo em Design e em modo edição-sobre-operação; propriedades simples com snapshot; frames/páginas fora do undo num primeiro momento (paridade M1.5) ou tratar (D14).
11. Apagar esconde/remove do documento salvo e é reversível com ID e subtree; limpar histórico nos mesmos gatilhos que o fork (load/novo/delete), ou melhorar de forma consciente (D3).
12. Páginas: multipage por frame, página corrente persistida, `slotSetPage` = show/hide + enable/disable sem parar funções; widget novo na página corrente; clone da página 0 ao ligar multipage; desligar apaga a página >0 (destrutivo — decidir D7); atalhos por página (nome + key + input) e enable/prev/next do frame.
13. SoloFrame: exclusividade entre filhos do solo parent mais próximo, com `Mixing`/`ExcludeMonitored`, desligada em edição.
14. Live edit: modo de edição sobre Operate sem parar funções, com undo ativo; o estado de edição não é persistido.
15. Dirty: flag única marcada por toda mutação persistível (inclui troca de página e navegação), reset no save; seleção/zoom/undo não sujam.

**Persistência/contrato XML**
16. Gravar a árvore completa no dialeto do §9 (envelope, comum, por tipo, Properties), frame raiz sem WindowState, ordem de criação dos filhos, IDs únicos, `Page` só ≠0; ler tolerando ausência/ordem e ignorando `Visible`; não contar com atributos extras preservados pelo fork.

---

## 11. Questões abertas (produto — não decididas aqui)

- **D1 — Colagem/seleção e nomes**: usar "duplicar" como Copy+Paste no offset do clique (fork) ou um comando dedicado? O fork não tem Duplicate.
- **D2 — Z-order**: persistir ordem explícita num campo do nosso formato (e perder no round-trip do fork) ou manter só trazer-para-frente/enviar-para-trás não persistido?
- **D3 — Undo do delete**: reproduzir a limpeza de histórico do fork (delete descarta tudo antes) ou manter histórico completo? IDs não podem ser reciclados em nenhum caso.
- **D4 — Cut/Paste**: cut continua não-undoable (fork) ou entra no undo?
- **D5 — Multi-seleção**: manter sem marquee/sem group-drag (paridade) ou dar marquee + arrastar o conjunto (M3 pede editar propriedades comuns)?
- **D6 — Align**: comportamento cross-frame (o fork é por-pai) e referência global vs por grupo.
- **D7 — Multipage destrutivo**: desligar multipage apagar a página >0 (fork), bloquear, ou manter oculto/arquivado?
- **D8 — Página do widget no inspetor**: o fork só define a página ao criar/clonar; expor edição direta?
- **D9 — Shift+nudge**: 1 célula da grade em ambos os eixos (fork usa a largura) ou passo independente por eixo?
- **D10 — Nudge em live edit**: manter fora (fork) ou permitir?
- **D11 — Posicionamento de widget novo**: reproduzir "último clique no pai" / `(0,0)` ou adotar cascata/centralizado na biblioteca M2?
- **D12 — `Visible` no XML**: escrever `True` fixo (o fork ignora) ou reproduzir o valor calculado por página? (Escolher o que dá menos diff no `.qxw` de aceite.)
- **D13 — Defaults QSettings vs construtor**: Speed dial 200×180 (construtor) vs 200×175 (settings), Audio Triggers 300×200 vs 200×200 — qual conjunto único adotar?
- **D14 — Undo de propriedades de Frame e páginas**: manter fora (M1.5) ou incluir junto com o inspetor M3?
- **D15 — Onde guardar presets/templates/camadas** (M2/M3): fora do `.qxw` (o fork descarta tags desconhecidas) — decisão de formato que o ticket 09/10 herda.

---

## 12. Verificação

- Testes do fork que cobrem M1/M1.5 (não commitados): `ui/test/vcwidget/vcwidget_test.cpp` — `resize`/`move` com grade configurável e snap só interativo (`:838-943`), `resizeMinimumContent` (`:945`), `smartGuides` (`:965`), `align` com undo/redo e referência (`:998`), `rename` (`:1083`), `visibilityUndo` (`:1105`), `addUndo` (`:1132`), `stateRestore` (`:1156`), `viewKey` (nudge/tecla no view, `:1169`), `zoom` (`:1195`), `dialogParent` (`:1215`); grade em `ui/test/vcproperties/vcproperties_test.cpp` (commit `04c7df1cd`).
- Não coberto por teste: clipboard (cut/copy/paste), páginas/multipage, SoloFrame, live edit, round-trip XML com IDs duplicados, z-order.
- Achados de paridade que merecem checklist de aceite: delete limpa histórico; IDs podem ser reciclados; `Visible` ignorado; z-order não persiste; troca de página suja o doc; `Matrix` ≠ `Animation`.
