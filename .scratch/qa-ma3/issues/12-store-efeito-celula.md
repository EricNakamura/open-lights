# 12 · STORE com efeito inline perde o efeito na célula ocupada e acumula EFX/Collection órfãs

Type: task
Status: resolved
Severity: ergonomia
Effort: M

## Relato

Quando o programmer tem um efeito inline (issue 07), o STORE empacota
Scene + EFX numa Collection. No caminho da **célula já ocupada por uma Scene**,
o host cria a Collection mas **não** vincula a célula a ela:

`crates/cli/src/lib.rs:2093-2107` (reusa a cena existente)
```rust
let existing = page.zip(slot).and_then(|(page, slot)| edit::console_cell_scene(workspace, page, slot));
let id = match existing {
    Some(id) => { let _ = edit::scene_clear_values(workspace, id); id }
    None => edit::scene_create(workspace, &name),
};
```
`crates/cli/src/lib.rs:2121-2163` (efeito)
```rust
let efx = edit::efx_create(workspace, &format!("{name} · Efeito"));
...
let collection = edit::collection_create(workspace, &name, &[id, efx]);
bind_id = collection;
...
let bound = existing.is_none() && bind_console_cell(workspace, page, slot, bind_id);
```
Se `existing` é `Some` (célula já era Scene), `bound` é `false`: a célula
continua apontando para a Scene **sem o efeito**, e a Collection/EFX recém-
criados ficam no show sem uso. O operador vê a cena atualizada (cor/dimmer),
mas o movimento não entra na cue.

No caminho do **fader** (`crates/cli/src/lib.rs:1981-2060`), o vínculo é
refeito para a Collection, mas a cada Merge/Overwrite com efeito cria-se **um
novo** `efx_create` + `collection_create`. Se o fader já apontava para uma
Collection, `console_fader_scene` devolve `None` porque só aceita Scene
(`crates/engine/src/edit.rs:1835-1850`), então a Collection anterior e o EFX
anterior ficam órfãos. Repetir “Merge” com efeito em 5 cues gera 5 EFX +
5 Collections sem dono no grid.

Além disso, a grade só trata STORE sobre `Scene`:
`ui/src/console/grid/PlaybackGrid.tsx:711-712`
```ts
const storeIntoCell = storeArmed && hasProgrammer && fn.kind === "Scene";
```
Depois do primeiro STORE com efeito, a célula passa a ser **Collection**;
novos STORE sobre ela não fazem nada (o clique cai no `if (storeArmed) return;`)
— sem feedback e sem como atualizar a cue.

**Cenário real:** o LD monta um look com Circle, grava na célula; ajusta o
tamanho e grava de novo, esperando atualizar. A primeira gravação num slot
vazio vira Collection; a segunda não faz nada. Se ele grava num slot que já era
Scene, o efeito é descartado silenciosamente; o show acumula EFX “· Efeito”
sem uso na tela de Funções.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** O efeito “gravado” não entra na cue em célula
  ocupada; o palco não replica o que foi montado.
- **[ERGONOMIA / LENTIDAO]** Célula vira Collection e deixa de aceitar STORE —
  o caminho de atualização desaparece sem aviso.
- **Sugestão MA3 modernizada:** o STORE deve atualizar o que já existe
  (Scene + efeito referenciado) em vez de empilhar funções novas.

**Cenário de Teste Prático:**
1. Monte cor/posição + Circle no programmer, grave num slot **vazio** (vira
   Collection) e confira o movimento na execução.
2. Ajuste Size, arme STORE e clique na mesma célula: algo acontece?
3. Repita sobre um slot que já era uma Scene: o movimento entrou?
4. Veja SETUP › Funções: quantos EFX “· Efeito”/Collections existem?

## Proposta

**Host/engine** (corrige o dado), com uma pequena parte de UI:

- `ProgrammerStore` e `ConsoleStoreToFader`: quando o destino já é uma
  Collection com EFX, **reusar** o EFX/Collection existentes (ou substituir os
  filhos) em vez de criar novos; quando o destino é Scene e há efeito,
  substituir a célula/fader para a nova Collection (`bind_console_cell` deve
  rodar também com `existing.is_some()` quando `bind_id != id`).
- UI: `storeIntoCell` deve aceitar `Scene` **e** `Collection` (ou o menu da
  célula oferecer “Atualizar com efeito”), com confirmação como a issue 11.
- Opcional: limpar EFX/Collection órfãos no mesmo pedido.

## Aceite

- [ ] STORE com efeito num slot ocupado por Scene faz a célula apontar para a
  Collection (o movimento toca na cue).
- [ ] STORE repetido com efeito sobre a mesma célula/fader atualiza a mesma
  Collection/EFX; não cresce o número de funções em Funções.
- [ ] Célula que virou Collection aceita novo STORE (com Merge/Overwrite).
- [ ] Teste no host: 2 STOREs com efeito → 1 EFX + 1 Collection no workspace.

## Answer

Host: o STORE resolve a função de destino; se for Collection, reusa a Collection e o EFX existentes (atualizando propriedades/membros) em vez de criar órfãs, e a célula ocupada por Scene passa a apontar para a nova Collection (`bind_console_cell` roda mesmo com destino ocupado). UI: `storeIntoCell` aceita Scene e Collection e abre a confirmação Merge/Overwrite (`programmer.store` ganhou `mode` opcional). Testes no host provam 2 STOREs com efeito = 1 EFX + 1 Collection (célula e fader).
