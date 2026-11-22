# Undo/redo e clipboard

Type: grilling
Status: open
Blocked by: 07, 11

## Question

Decidir o histórico e a área de transferência:

- dono do histórico (engine/documento vs UI);
- granularidade e agrupamento (um drag = um passo), limite (o fork usa 100);
- semântica de add/delete (o fork esconde/religa widgets para manter undo);
- clipboard interno (copy/paste/duplicate, entre frames/páginas, IDs novos);
- relação com dirty/save e com o carregamento de projeto;
- resolver as decisões D1 (duplicar = copy+paste?), D3 (delete limpa histórico como o fork?), D4 (cut no undo?) e D14 (undo de propriedades de Frame/páginas), herdadas do ticket 04 §10.