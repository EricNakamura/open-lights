# Modelo de autoria e edição do fork

Type: research
Status: resolved
Blocked by: —

## Question

Como o fork edita a VC hoje (M1/M1.5) e o que a UI web precisa reproduzir:

- criação, remoção, duplicação e alocação de IDs; defaults por tipo;
- seleção (single/multi/shift), arraste, resize, guias, grid X/Y/visível/snap, Alt e nudge (setas/Shift);
- alinhar/distribuir/mesmo tamanho; z-order/stacking; clipboard; undo/redo (`QUndoStack`, comandos, limite de 100, widgets escondidos em vez de apagados);
- páginas de Frame, parentesco, page shortcuts e exclusividade de SoloFrame;
- live edit, dirty/save e a fronteira entre estado de UI e XML;
- representação XML completa da VC (`VirtualConsole`/`Frame`/`WindowState`/`Properties`) para o contrato de edição.

Saída: `.scratch/virtual-console/research/04-edicao-fork.md` e resumo no `## Answer`.

## Answer

Fatos e refs: [research/04-edicao-fork.md](../research/04-edicao-fork.md). Legenda: `[M1]`/`[M1.5]` = fork (árvore de trabalho), resto upstream.

- **Modelo**: não existe modelo de documento — a "VC" é a árvore de QWidgets e o XML é dump/load dela (`virtualconsole.cpp:2859-2914`); undo guarda ponteiros crus.
- **IDs**: `newWidgetId()` começa em 0, `m_widgetsMap`, reatribuição de IDs inválidos/duplicados no `postLoad` (`:412-423, 2455-2486, 2931-2971`); IDs podem ser reciclados após delete (o oculto sai do mapa) → na web, monotônicos e estáveis no undo/XML.
- **Criação** `[M1 p/ matrizes]`: `slotAddX` → `closestParent` → `setupWidget` (posição = último clique no pai, snap de grade, seleciona, undo "Add widget" via visibility command); defaults por tipo na tabela §1.4 (Button 50×50, SpeedDial 200×180, XY 230×230, Label 100×30, Slider 60×200, CueList 300×220, Frame 200×200, …), com divergência QSettings a resolver.
- **Remoção** `[M1.5]`: delete esconde o widget num `m_undoHolder`, zera todo o histórico anterior e grava macro "Delete widgets" (`:1549-1607, 1856-1908`); o XML só salva `contents()`, então o apagado não persiste.
- **Seleção/drag** `[upstream]`: click/shift-toggle (ordem de seleção importa), sem marquee nem group-drag; resize por handle de 10px, clamp no pai, 1 comando de undo por gesto (`vcwidget.cpp:1552-1755`).
- **Grade/guias/nudge** `[M1]`: grade X/Y default 10×10 visível+snap, snap só interativo (`move` default true → criação/paste snapam; `resize` default false), mínimos 20×20 e de conteúdo; guias 6px contra bordas/centros de irmãos visíveis, Alt ignora grade+guias; setas 1px / Shift 1 célula (largura nos 2 eixos), só Design (não em live edit) (`vcwidget.cpp:1280-1484, 1697-1755`; `virtualconsole.cpp:1759-1787, 2549-2610`).
- **Alinhar/stacking** `[M1]`: align/distribute/same size por pai (≥3 p/ distribuir, referência = último selecionado do grupo, 1 undo); `raise()`/`lower()` sem undo e **z-order não persiste** (`virtualconsole.cpp:1993-2111, 2276-2302`; `vcframe.cpp:1433-1445`).
- **Clipboard** `[upstream; undo de paste M1.5]`: cut adia a remoção até o paste (não-undoable); copy `createCopy` (filhos juntos, IDs novos); paste no último clique do destino, não seleciona (`:1418-1547`).
- **Undo/redo** `[M1.5]`: `QUndoStack` limite 100, ativo em Design **ou** live edit; `VCLayoutCommand`/`VCCaptionCommand`/`VCWidgetVisibilityCommand`/`VCWidgetStateCommand`; propriedades só de widgets simples (frames fora); stack zerado em delete/load/destroy (`:76-214, 532-540, 1919-1966, 1800-1809`).
- **Frames/páginas/Solo** `[upstream]`: multipage por frame com `CurrentPage` persistido, `slotSetPage` = show/hide + enable/disable sem parar funções, widget novo na página corrente, clone da página 0, desligar multipage **apaga** página >0; atalhos `Shortcut Page Name` (Key/Input, ids base 20); SoloFrame = exclusividade entre filhos do solo parent mais próximo (`Mixing`/`ExcludeMonitored`) (`vcframe.cpp:374-647, 922-998, 1098-1111`; `vcsoloframe.cpp:107-179`).
- **Live edit/dirty/XML**: edita em Operate devolvendo `Design` por widget (`vcwidget.cpp:1242-1248`), sem parar o engine, undo ativo; dirty = `Doc::setModified()` (troca de página suja); XML: frame raiz + `Properties` (`Size`/`Grid`/`GrandMaster`), comuns `Caption/ID/Page`, `Appearance`, `WindowState`, `Input`, `Key`, e filhos por tipo — **`Visible` é ignorado no load, z-order perdido, tags desconhecidas descartadas**; o tag do Animation é `Matrix` (`virtualconsole.cpp:2896-2914`; `vcwidget.cpp:1034-1202`; `vcproperties.cpp:306-360`; `vcmatrix.h:43`). Decisões de produto abertas: D1–D15 no arquivo de pesquisa.