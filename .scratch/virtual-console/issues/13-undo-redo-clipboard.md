# Undo/redo e clipboard

Type: grilling
Status: superseded (29/nov/2026 — ver console-redesign, issue 22)
Blocked by: 07, 11

## Status — 29/nov/2026

**Superseded pelo esforço `console-redesign`** (49 issues fechadas): o app adotou o console SHOW/SETUP + programmer e as telas clássicas (Virtual Console, Simple Desk, Monitor, Editores) foram para **quarentena** (issue 22 do `console-redesign` — fora do app, código e testes preservados). A spec da VC em paridade com o fork deixou de ser o destino do produto. O arquivo fica como pesquisa de referência (anatomia, propriedades de XML, contrato de edição); reabrir este ticket só se o VC voltar como tela.

## Question

Decidir o histórico e a área de transferência:

- dono do histórico (engine/documento vs UI);
- granularidade e agrupamento (um drag = um passo), limite (o fork usa 100);
- semântica de add/delete (o fork esconde/religa widgets para manter undo);
- clipboard interno (copy/paste/duplicate, entre frames/páginas, IDs novos);
- relação com dirty/save e com o carregamento de projeto;
- resolver as decisões D1 (duplicar = copy+paste?), D3 (delete limpa histórico como o fork?), D4 (cut no undo?) e D14 (undo de propriedades de Frame/páginas), herdadas do ticket 04 §10.