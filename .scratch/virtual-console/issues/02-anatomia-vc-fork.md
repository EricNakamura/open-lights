# Anatomia e interações da tela VC no fork

Type: research
Status: resolved
Blocked by: —

## Question

Inventariar a tela Virtual Console do fork **como ela é hoje** (working tree, incluindo M1/M1.5 do redesenho), com referências `arquivo:linha`:

- composição da aba: toolbar, canvas, GM dock, ordem/grupos de ações, ícones, tooltips e shortcuts;
- o que muda/desabilita/some em Design vs Operate e no live edit (`toggleLiveEdit`);
- modo foco (F11), zoom/pan/fit e comportamento de scroll;
- menu de contexto (`invokeMenu`, Edit menu, custom menus Add/Icon) e regras de enablement por seleção;
- VC settings (`vcproperties`): campos e efeitos;
- páginas de Frame/SoloFrame: controles de página, page shortcuts e exclusividade do solo;
- seleção, arraste, resize e guias (só o comportamento visível);
- defaults e estados visuais por widget, o necessário para desenhar a tela.

Não decidir nada; marcar o que é M1/M1.5 vs upstream. Saída em `.scratch/virtual-console/research/02-anatomia-vc-fork.md` e resumo no `## Answer`.

## Answer

Fatos levantados na working tree do fork (`qlcplus-LEGACY`, HEAD `93dbe6f7c` + M1/M1.5); detalhe completo, tabelas e `arquivo:linha` em [`.scratch/virtual-console/research/02-anatomia-vc-fork.md`](../research/02-anatomia-vc-fork.md).

- **Composição**: aba = dock do GM **à esquerda** (`virtualconsole.cpp:378-380, 2353-2366`) + coluna com toolbar no topo (`:874-876`) e `QGraphicsView` com o workspace (frame raiz fixo, default 1920×1080); não há biblioteca nem inspetor (M2/M3 são só TODO).
- **Toolbar**: 32 ações em 10 grupos — Add (14) · Undo/Redo (**M1.5**) · Cut/Copy/Paste · Delete · Properties/Rename · Raise/Lower · menu Layout (**M1.5**) · BG/BG image/FG color/Font · Wizard/Settings · Focus (**M1**); ícones 26 px, tooltip = texto da ação; só existe em Design/live edit (Operate esconde tudo e zera atalhos, `:2709-2818`).
- **Atalhos**: Add `Ctrl+Shift+…` (B/M/S/I/K/D/X/C/R/F/O/L/A/T), clipboard `Ctrl+X/C/V`, `Del`, `Ctrl+E`, aparência `Shift+…`, z-order `Shift+↑/↓`, `F11` foco, zoom `Ctrl±`/`Ctrl+0`/`Ctrl+Shift+0`; Rename sem atalho (`:2722-2756`).
- **Design vs Operate vs live edit**: live edit (só em Operate, `toggleLiveEdit`) mostra a toolbar e faz `VCWidget::mode()` devolver Design → widget edita em vez de operar; toolbar/grade/seleção/undo ativos; teclas de widget são repassadas pelo view em Operate e em Design ficam com os handlers (botão não dispara por `acceptsInput()`; slider só checa `isEnabled()`) (`:2674-2702, 2606-2643`, `vcwidget.cpp:1208-1248`).
- **Foco (F11) e zoom/pan/fit (M1)**: foco esconde toolbar + dock do GM + tab bar e entra em fullscreen, restaurando ao sair (sair da aba VC desliga; `:748-751, 1672-1724, 2645-2654`); canvas é `QGraphicsView` com `scale(1.25/0.8)`, `resetTransform`, `fitInView(proxy)`, `ScrollHandDrag` + scrollbars, sem clamp/percentual/re-fit (pré-M1 era `QScrollArea`; `:1726-1748, 2525-2543`).
- **Menu de contexto**: `invokeMenu` = Edit menu inteiro (`vcwidget.cpp:1254-1264`); custom menus anexados ao fim: Button → **Icon** (`vcbutton.cpp:883-891`), Frame/SoloFrame → **Add** se aceita filhos (`vcframe.cpp:1479-1497`); sem menu em Operate (Clock usa botão direito = reset).
- **Enablement** (`updateActions`, `:967-1033`): sem seleção → só Add/aparência/Paste (se clipboard); com seleção → edit/frame/stacking e Paste (se último aceita filhos); Align/Size só com ≥2. Quirk: Add group não é desabilitado para widget não-container.
- **VC settings**: General (tamanho 1–9999, grade célula X/Y 1–1000 default **10×10** no M1, Show grid, Snap), Widgets (defaults de tamanho dos 9 tipos, em `QSettings`, não no `.qxw`), Grand Master (Visible, Intensity/All, Reduce/Limit, Normal/Inverted, input); `Size`/`Grid`/`GrandMaster` persistem no `.qxw` (`vcproperties.cpp:197-365`, `virtualconsole.cpp:1372-1404`).
- **Frame/SoloFrame**: header = collapse + label (cinza/vermelho) + enable; multipage = prev/combo/next; trocar página esconde/desabilita as outras **sem parar funções** e marca o doc modificado (`vcframe.cpp:613-647`); solo exclusivo só em Operate e fora de live edit, com mixing/exclude monitored (`vcsoloframe.cpp:107-179`).
- **Seleção/arraste/guias**: clique seleciona, Shift alterna; arraste move **só o widget pressionado** (nudge move todos); resize pelos últimos 10 px; snap de grade só interativo, `Alt` ignora; guias de 6 px em ciano nas bordas/centros dos irmãos (no resize só direita/base) (`vcwidget.cpp:1280-1484, 1502-1755`).
- **Undo (M1/M1.5)**: geometria, caption, add/delete por visibilidade, props de widgets simples (snapshot); Frames fora; Delete pede confirmação e **limpa o histórico**; limite 100 (`virtualconsole.cpp:77-214, 1549-1607, 1919-1966`).
- **Abertos para a spec**: lado do GM (fork esquerda vs mapa direita), biblioteca/inspetor sem referência executável, multi-seleção em grupo, undo de Frame, defaults de tamanho inconsistentes (SpeedDial 175 vs 180) e zoom/fit sem limites.
