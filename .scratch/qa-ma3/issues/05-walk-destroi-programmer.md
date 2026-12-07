# 05 · Walk apaga o programmer ao sair e mira Pan/Tilt em 50°

Type: task
Status: resolved
Severity: ergonomia
Effort: S

## Relato

O Walk (E5) foi desenhado para “acender um aparelho por vez para conferir o
rig”. Ele faz isso escrevendo no **programmer** — e trata o programmer como
descartável nos dois extremos.

**a) Entrar/sair limpa tudo o que estava staged.** Ao ligar, guarda a seleção;
ao sair, manda `programmer.clear` + `programmer.clear_selection` sem snapshot
do que havia antes:

`ui/src/console/ShowScreen.tsx:144-154`
```ts
// Walk (E5): guarda a seleção ao ligar e limpa o programmer ao sair.
useEffect(() => {
  if (!walkActive) return;
  setWalkList(state.programmer.selection);
  setWalkIndex(0);
  return () => {
    client.send({ cmd: "programmer.clear" });
    client.send({ cmd: "programmer.clear_selection" });
  };
}, [walkActive]);
```
Se o operador estava montando uma cor/posição para gravar e entra no Walk para
conferir um aparelho, ao sair perde valores e seleção. Não há aviso nem undo.

**b) Pan/Tilt vai para 50 graus, não 50%.** O comentário da tela diz “pan/tilt
50%”, mas o comando é em graus:

`ui/src/console/ShowScreen.tsx:156-169`
```ts
// Walk: acende o focado (dimmer 100%, branco, pan/tilt 50%) e apaga os demais.
...
client.send({ cmd: "programmer.set_pan_tilt", pan: 50, tilt: 50 });
```
O contrato é explícito: “`programmer.set_pan_tilt` | `pan?, tilt?` (graus)”
(`packages/protocol/README.md:78`). Num mover de PanMax 540°, 50° é ~9% do curso,
não o centro; o aparelho é conferido apontado para a borda. O
`programmer_set_pan_tilt` converte graus pela definição
(`packages/engine/src/mastertimer.rs:802-814`).

O teste `show.test.tsx:1722-1768` fixa `pan: 50` como esperado, então o bug
está “congelado” no teste e não aparece no CI.

**Cenário real:** faltam 10 minutos para abrir; o LD monta um look no
programmer, entra no Walk para ver se o moving 3 está no lugar, aperta `←/→`
e sai. Ao voltar, o programmer está vazio e o moving 3 estava apontando para o
canto, não para o centro — a conferência mentiu.

## Parecer

**Veredito de Palco:** Risco de Acidente ao Vivo (perda de trabalho staged);
ergonomia na conferência.

**Atritos de Operação:**
- **[CRITICO - SHOWSTOPPER]** Sair do Walk destrói valores staged e seleção sem
  confirmação.
- **[ERGONOMIA / LENTIDAO]** A mira de conferência usa 50° em vez do centro;
  cada aparelho é avaliado numa posição arbitrária.
- **Sugestão MA3 modernizada:** Walk/Highlight na MA3 é uma camada de
  visualização, não um estado do programmer — sair devolve exatamente o que
  estava lá. Aqui, usar `fixture.locate` para o dimmer (já existe) e não tocar
  em pan/tilt reproduz o espírito.

**Cenário de Teste Prático:**
1. Selecione 4 movings, aplique uma cor e uma posição no programmer
   (sem gravar).
2. Ligue o Walk, percorra com `→` e saia.
3. Confira: a cor/posição voltaram? O moving estava centralizado no Walk?

## Proposta

**UI-only.** Menor conserto completo, no bloco do Walk:

- Não mexer em Pan/Tilt (remover a linha) — para “conferir o rig” o importante
  é acender; a mira atual do aparelho é o que se quer ver. Se o centro for
  requisito, calcular `pan_max/2`/`tilt_max/2` a partir de
  `programmer.state.attribute_pages` (o `AttributeInfo.max` já vem em graus) em
  vez de mandar 50.
- Antes de entrar, guardar `programmer.values` e `programmer.selection`; na
  saída, `programmer.clear` + reaplicar `programmer.select` e
  `programmer.set_value` para cada valor guardado (em vez de limpar a seleção).
  É o mesmo caminho que o “Valores do programmer” em lote já usa.
- Enquanto isso não acontece, pelo menos manter a seleção ao sair e mostrar um
  aviso no WalkBar de que o programmer será limpo.

## Aceite

- [ ] Entrar e sair do Walk devolve os valores staged e a seleção anteriores.
- [ ] O foco do Walk acende o aparelho sem alterar Pan/Tilt (ou centraliza em
  `max/2`).
- [ ] Teste de regressão: valores staged antes do Walk == depois do Walk;
  nenhuma mensagem `programmer.set_pan_tilt` com valor fixo 50.

## Answer

Entrar no Walk guarda `programmer.values` + `selection` num ref; sair manda
`programmer.clear`, `programmer.select` com a seleção antiga e um
`programmer.set_value` por valor guardado (sem `clear_selection`). A mira fixa
de 50° saiu: o Walk acende na posição atual do aparelho. O teste existente
deixou de exigir `pan: 50` e cobre o snapshot antes == depois.
