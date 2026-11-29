# Bindings de teclado

Type: grilling
Status: superseded (29/nov/2026 — ver console-redesign, issue 22)
Blocked by: 03, 07

## Status — 29/nov/2026

**Superseded pelo esforço `console-redesign`** (49 issues fechadas): o app adotou o console SHOW/SETUP + programmer e as telas clássicas (Virtual Console, Simple Desk, Monitor, Editores) foram para **quarentena** (issue 22 do `console-redesign` — fora do app, código e testes preservados). A spec da VC em paridade com o fork deixou de ser o destino do produto. O arquivo fica como pesquisa de referência (anatomia, propriedades de XML, contrato de edição); reabrir este ticket só se o VC voltar como tela.

## Question

Definir o binding de teclado dos widgets:

- captura e edição (campo `Key` do XML);
- escopo (global vs widget) e conflitos com atalhos da UI (F2/Ctrl+F/Ctrl+K/F11);
- comportamento em Operate;
- indicador no widget/inspetor;
- como a tecla chega ao engine.

Sem entradas externas.