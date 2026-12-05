# 09 · “Trocar modo DMX” em lote só oferece os modos que já estão em uso

Type: task
Status: resolved
Severity: ergonomia
Effort: S

## Relato

O botão “Trocar modo DMX” da barra de lote abre um seletor cujas opções vêm dos
**modos atuais** das fixtures selecionadas, não dos modos disponíveis na
definição:

`ui/src/setup/tech/TechView.tsx:71-83`
```ts
// Trocar modo em lote (issue 23): união dos modos das fixtures selecionadas.
const modes = [
  ...new Set(rows.filter((fixture) => selected.has(fixture.id)).map((fixture) => fixture.mode)),
];
const setModeForSelected = (mode: string) => {
  for (const fixture of rows) {
    if (selected.has(fixture.id) && fixture.mode !== mode) {
      client.send({ cmd: "fixture.set_mode", id: fixture.id, mode });
    }
  }
  ...
};
```
`ui/src/setup/tech/BulkBar.tsx:29-37` só abre o diálogo com essa lista.

Consequência no caso normal: num rig com 12 Par LED todos em `6ch`, a lista
oferece apenas `6ch`. “Aplicar” não envia nada (o filter `fixture.mode !== mode`
é falso) e a tela fecha como se tivesse feito algo. Para escolher `8ch` ou
`4ch` só existe o seletor por linha da tabela
(`ui/src/setup/tech/TechTable.tsx:198-214`), que lê `definition.modes` — ou
seja, o caminho que funciona é o individual, não o lote.

O teste `setup-s4.test.tsx:346-371` usa duas fixtures já em modos diferentes
(`3ch` e `7ch`), o único cenário em que a lista tem mais de uma opção; por isso
o CI não pega o caso comum.

**Cenário real:** o operador troca 8 P48 de `6ch` para `8ch` antes do show;
seleciona os 8 no Técnico, clica “Trocar modo DMX”, encontra só `6ch` e precisa
fazer linha por linha (8 trocas, com risco de esquecer uma).

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** A ação de lote que mais economiza cliques no
  patch não funciona no caso em que todos estão no mesmo modo.
- **Sugestão MA3 modernizada:** o seletor deve listar os modos do `.qxf` das
  fixtures selecionadas; com modelos diferentes, só os nomes de modo comuns a
  todas (ou agrupar por modelo).

**Cenário de Teste Prático:**
1. Patch 8 unidades do mesmo modelo/modo.
2. Selecione as 8, abra “Trocar modo DMX”.
3. Confira as opções (hoje: só o modo atual) e tente aplicar outro modo.

## Proposta

**UI-only.** Montar `modes` a partir de `defs` (a mesma fonte do seletor da
linha):

- para uma definição só: `def.modes.map(m => m.name)`;
- para definições mistas: interseção dos nomes de modo (ou desabilitar o botão
  e explicar “selecione fixtures do mesmo modelo”);
- manter o filtro `fixture.mode !== mode` para não mandar redundante.

## Aceite

- [ ] Selecionar 8 fixtures em `6ch` oferece `4ch`, `6ch`, `8ch` (etc. da
  definição) e aplica `fixture.set_mode` em todas.
- [ ] Com modelos mistos, a UI não oferece um modo que alguma fixture não
  possui (ou avisa e desabilita).
- [ ] Teste de regressão com todas as fixtures no **mesmo** modo.

## Answer

UI: a lista de modos do lote vem de `FixtureDefInfo.modes` das fixtures selecionadas (fallback ao modo atual quando a definição não está no catálogo). Com modelos mistos só a interseção aparece; sem modo em comum o botão desabilita e explica. O filtro `fixture.mode !== mode` continua. Testes cobrem todas as fixtures no mesmo modo e dois modelos com interseção.
