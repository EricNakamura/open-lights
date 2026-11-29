# Virtual Console em paridade com o fork

> **SUPERSEDED (29/nov/2026)** — o app adotou o console SHOW/SETUP + programmer
> (`console-redesign`, 49 issues fechadas) e as telas clássicas (VC, Simple Desk,
> Monitor, Editores) foram para quarentena (issue 22). A spec da VC deixou de ser
> o destino do produto; os tickets 11–17 foram fechados como superseded e os
> arquivos ficam como pesquisa de referência. Reabrir só se o VC voltar.

## Destination

Decisões fechadas + spec de implementação da tela Virtual Console do Open Lights — biblioteca (M2) + canvas + inspetor (M3) + toolbar/GM (M1.5) — em paridade comportamental e de layout com o redesenho do fork `qlcplus-LEGACY`, cobrindo os 14 tipos de widget, operação e edição, com aceite por checklist funcional sobre o `.qxw` real. Handoff: `.scratch/virtual-console/spec.md`.

## Notes

- **Fonte de verdade**: fork em `/Users/ericbafa/www/qlcplus-LEGACY` (working tree + `docs/VC-REDESIGN-TODO.md`); M2/M3 do redesenho são adotados no Open Lights antes de existirem no C++. Upstream e QLC+ 5 não contam.
- **Domínio**: `GLOSSARY.md`, ADRs 0001–0004, `SPEC.md`, `docs/plano-de-construcao.md`. Semântica de operação já decidida em `.scratch/construcao/notes/f11-semantica-vc.md`; protocolo em `.scratch/web-version/research/06-protocolo-ui-engine.md`.
- **Tela**: alvo 1080p; biblioteca fixa ~320px (expande ~480) à esquerda, canvas central, toolbar completa de edição no topo, inspetor overlay colapsável à direita, **GM no dock esquerdo** (paridade com o fork), modo foco F11.
- **Fixado**: 14 tipos de widget; biblioteca M2 e inspetor M3 completos; contrato de edição no mapa; teclado only; visual adaptado (sem pixel parity); aceite por checklist funcional; operação → edição compartilhada → propriedades por widget.
- **Skills**: `research` (fatos), `grilling` + `domain-modeling` (decisões), `prototype` (layout e visual). Assets de pesquisa em `.scratch/virtual-console/research/`.
- **Pré-requisito conhecido de aceite**: o parser do SpeedDial/Playback só aceita `<Function ID="…">`, mas o `.qxw` real grava o id como texto — no `Legacy.qxw` o dial 9 e o slider Playback ficam sem função. Corrigir antes de valer o aceite no corpus (fora deste mapa de decisões).
- **Handoff**: a spec final consolida as decisões; a implementação é outro esforço, fatiada a partir dela.

## Decisions so far

- [Destino e escopo do VC](issues/01-destino-e-escopo.md): referência no fork (redesenho M2/M3); 14 tipos; biblioteca e inspetor completos; contrato de edição no mapa; teclado only; visual adaptado; aceite funcional; operação → edição → propriedades.
- [Lacunas do VC atual do Open Lights](issues/05-lacunas-open-lights.md): 7/14 tipos ausentes; operação parcial (Submaster, Blackout/StopAll e SoloFrame inertes); edição = arrastar + renomear; dois bugs de parse no XML real; a maior lacuna é o modelo de edição/propriedades.
- [Modelo de autoria e edição do fork](issues/04-edicao-fork.md): contratos de ID/defaults/seleção/grid/guias/nudge/align/páginas/undo/clipboard documentados; a VC do fork é uma árvore de widgets sem modelo de documento e o XML perde z-order e `Visible`; D1–D15 abertas nos tickets 07/09/10/11/13/15.
- [Propriedades e XML dos 14 widgets](issues/03-propriedades-widgets.md): matriz de campos/defaults/XML/estados por widget; geometria só no `<WindowState>`; Aparência vive no menu Edit (não em diálogo); Knob é `Slider WidgetStyle="Knob"`; matrizes são ações de criação que geram Frame; extensões do fork `<Grid>`, `GlobalTransition` e `<Preset Factor>`.
- [Anatomia e interações da tela VC no fork](issues/02-anatomia-vc-fork.md): composição (dock do GM à esquerda + toolbar + QGraphicsView), 32 ações em 10 grupos, atalhos, menus Add/Edit/custom, enablement por seleção, settings, páginas/solo, seleção/arraste/guias e undo; toolbar só em Design/live edit; foco F11 esconde toolbar+dock+tab bar.
- [Modelos de modo: Design, Operate e live edit](issues/06-modelos-de-modo.md): o modo do engine manda; o toggle local e o live edit separado somem; em Operate a toolbar/biblioteca/inspetor escondem e a VC só opera; em Design o clique seleciona/arrasta e teclas não valem.
- [Contrato de edição UI ↔ engine](issues/07-contrato-de-edicao.md): comandos semânticos atômicos; payload tipado por `kind` e `widget.state` único; IDs/defaults no engine (D13 resolvido); z-order/`Visible` por paridade (D2/D12); dirty por mutação; Knob = Slider `WidgetStyle`, matriz = comando atômico.
- [Layout da tela: biblioteca, canvas, inspetor, GM e toolbar](issues/08-layout-da-tela.md): variante A do protótipo — GM no dock esquerdo (paridade com o fork), biblioteca fixa 320/480 à esquerda, toolbar completa no topo, inspetor overlay à direita, foco F11 esconde tudo; B e C descartadas.
- [Modelo da biblioteca (M2)](issues/09-modelo-da-biblioteca.md): 14 ações de criação no catálogo (GM fora); preset = aparência + geometria aplicado, template = receita de criação; persistência em settings do engine (D15 resolvido); drag de função cria widget vinculado por tipo; ícones provisórios.
- [Modelo do inspetor e propriedades (M3)](issues/10-modelo-do-inspetor.md): seções empilhadas sem modal; aparência completa + geometria numérica; multi-seleção com estados mistos; camadas com reorder pela ordem do XML e lock/hide só de sessão; F2/Ctrl+F; some em Operate e sem seleção mostra o VC settings.

## Not yet specified

- Navegador de páginas/miniaturas e painel de validação (depois do inspetor).
- Container Rack, input learn, onboarding/templates (depois do redesenho).
- Outras resoluções, temas opt-in, touch e i18n.
- Specs por tipo de Cue List/XY Pad/Animation/Clock/Audio Triggers e matrizes (graduam do ticket 15).

## Out of scope

- Paridade pixel-perfect com o Qt e o sistema de temas M4.
- Shell inteiro do QLC (abas Fixtures/Functions/Shows/Inputs-Outputs) — o esforço é a aba VC.
- Entradas externas (MIDI/OSC/HID/entrada Art-Net) e feedback.
- Implementação/planejamento das features de engine que faltam (cue stack, EFX/XY, áudio, clock) — seguem F3/F4.
- Kiosk, overscan, detach/reattach, touch, i18n e multi-operador.
## Comments

- **29/nov/2026 — esforço superseded**: o `console-redesign` substituiu a VC no app (SHOW/SETUP + programmer; telas clássicas em quarentena pela issue 22). Tickets 11–17 fechados como `superseded`; 01–10 seguem como decisões/pesquisa de referência (histórico do fork, propriedades de XML, contrato de edição). Nada foi apagado.
