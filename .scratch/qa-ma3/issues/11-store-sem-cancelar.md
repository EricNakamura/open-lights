# 11 · STORE armado não cancela com Esc e sobrescreve cena sem confirmação

Type: task
Status: resolved
Severity: ergonomia
Effort: S

## Relato

Com STORE armado, clicar numa célula que já tem **Scene** reescreve a cena na
hora (values limpos + valores do programmer), sem Merge/Overwrite e sem
segundo toque:

`ui/src/console/grid/PlaybackGrid.tsx:711-712,777-785`
```ts
// STORE armado sobre uma cena ocupada reescreve a cena vinculada (issue 13).
const storeIntoCell = storeArmed && hasProgrammer && fn.kind === "Scene";
...
if (storeArmed) {
  if (storeIntoCell) {
    client.send({ cmd: "programmer.store", name: fn.name, page, slot: index });
    onStored();
  }
  return;
}
```
O STORE armado não tem banner nem cancelamento por `Esc`:

- a tecla `S` só alterna o estado (`useConsoleHotkeys.ts:156-160`);
- o único feedback no EDIT é um card no drawer (`ProgrammerDrawer.tsx:228-236`);
- no LIVE, o feedback é o realce do dock (80 px) e o botão de célula não muda
  de texto quando `storeIntoCell` (só o `title`).

No fader, a mesma ação tem confirmação `Merge`/`Overwrite`
(`ui/src/console/bank/Bank.tsx:136-160` + `StoreConfirm`), então o caminho da
célula é o único que sobrescreve sem perguntar. O handler `programmer.store` do
host **reusa** a cena da célula e limpa os valores antes de gravar
(`crates/cli/src/lib.rs:2093-2107`), então a cue antiga é perdida de fato.

**Cenário real:** no meio da passagem de som, o operador arma STORE para criar
uma cena nova, se distrai e dá um toque numa célula que já era a “ABERTURA” com
os valores errados no programmer. A cue de abertura é reescrita sem confirmação
e sem undo. Ou arma STORE, muda de ideia, aperta `Esc` — e o STORE continua
armado; o próximo toque numa cena a sobrescreve.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** Modo armado persistente sem saída de teclado
  (Esc) e sem banner no LIVE; um toque no escuro sobrescreve cue.
- **[ERGONOMIA / LENTIDAO]** Perda de cue em edição com o show rodando; não há
  undo no host.
- **[SUGESTAO MA3 MODERNIZADA]** STORE é um modo com indicador global (barra
  piscando) e “Esc” sempre cancela; sobre destino existente, Merge/Overwrite
  como já existe no fader.

**Cenário de Teste Prático:**
1. Selecione um grupo, aplique uma cor, arme STORE (`S`).
2. Aperte `Esc`: o STORE desarma?
3. Arme de novo e clique numa cena existente: pede confirmação?
4. Compare com o mesmo gesto no fader.

## Proposta

**UI-only.** Três peças:

1. `useConsoleHotkeys`/`Shell`: `Esc` desarma `storeArmed` (e `updateArmed` já
   tem banner com Cancelar — espelhar o padrão).
2. No LIVE, mostrar um banner “STORE armado — clique numa célula/fader para
   gravar · Esc cancela” (o UPDATE já tem `UpdateBanner` em `ShowScreen.tsx`).
3. Célula ocupada: usar o mesmo `StoreConfirm` do fader (Merge/Overwrite/
   Cancelar) em vez de reescrever direto; ou exigir que o STORE armado + clique
   em cena ocupada use `console.store_to_fader`/confirmação inline.

## Aceite

- [ ] `Esc` desarma STORE em LIVE e EDIT.
- [ ] No LIVE, um banner visível indica STORE/UPDATE armado.
- [ ] Clique em cena ocupada com STORE armado pede Merge/Overwrite/Cancelar
  (2 toques), como o fader.
- [ ] Cena não é alterada quando o usuário cancela.

## Answer

Fechada na integração (05/dez/2026): `useConsoleHotkeys` desarma o STORE com
**Esc** antes de qualquer verbo (LIVE e EDIT) e o LIVE ganhou o banner
“STORE armado — clique numa célula/fader para gravar · Esc cancela” com botão
Cancelar. A célula ocupada já pedia **Merge/Overwrite/Cancelar** (feito junto da
#12, com `programmer.store {mode}`): cancelar não altera a cena. Regressão em
`ui/src/console/safety.test.tsx` (armar com `S` → banner → `Esc` desarma).
