# Aceite funcional da VC

Type: grilling
Status: superseded (29/nov/2026 — ver console-redesign, issue 22)
Blocked by: 02, 03, 04

## Status — 29/nov/2026

**Superseded pelo esforço `console-redesign`** (49 issues fechadas): o app adotou o console SHOW/SETUP + programmer e as telas clássicas (Virtual Console, Simple Desk, Monitor, Editores) foram para **quarentena** (issue 22 do `console-redesign` — fora do app, código e testes preservados). A spec da VC em paridade com o fork deixou de ser o destino do produto. O arquivo fica como pesquisa de referência (anatomia, propriedades de XML, contrato de edição); reabrir este ticket só se o VC voltar como tela.

## Question

Definir o checklist funcional do destino:

- qual `.qxw` (Legacy.qxw e/ou fixture sintético) e como carregá-lo;
- cenários de operação por widget;
- cenários de edição (biblioteca, inspetor, canvas, undo, clipboard, páginas, save/reload, dirty);
- o que significa "passar" em comportamento e layout, sem screenshots/pixel;
- o que o harness/DMX cobre e o que é inspeção manual;
- considerar o pré-requisito do parse real de SpeedDial/Playback (ticket 05 §3.4) no cenário do `Legacy.qxw`.