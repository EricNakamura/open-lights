# 06 · Abrir/Novo show com a aba Matrizes aberta: catálogo preso em "lendo…" e estado da matriz do show anterior

Type: task
Status: resolved
Severity: ergonomia
Effort: S

## Relato

A galeria só pede `query.rgbmatrix_scripts` **ao montar**. Trocar de projeto pelo
dropdown do SETUP mantém a `FunctionsView` montada (mesma posição na árvore), e o
`ConsoleApp` recarrega as listas do console na troca — **menos**
`query.rgbmatrix_scripts`. O store zera `matrixScripts` no evento `state` com
caminho novo, então a aba fica presa em **"lendo os scripts de matriz…"** até sair
e voltar. Além disso, o reset de projeto **não limpa `matrixStates`/`matrixMaps`**:
uma matriz do show novo com o mesmo id do anterior (ids baixos colidem muito)
reaproveita o estado velho, e o editor não reconsulta (só consulta se não houver
estado) — mostra e edita com os valores do outro show.

Evidência:

- `ui/src/setup/functions/MatrixGallery.tsx:98-101` — `query.rgbmatrix_scripts`
  só no mount.
- `ui/src/console/ConsoleApp.tsx:36-49` — a lista de re-query na troca de projeto
  tem state/functions/fixtures/patch/defs/groups/palettes/console/locate; falta
  `query.rgbmatrix_scripts`.
- `ui/src/store.ts:249-264` — `matrixScripts: null` no caminho novo, mas
  `matrixStates`/`matrixMaps` continuam (idem `sceneStates`, pré-existente).
- `ui/src/setup/functions/MatrixGallery.tsx:112-116` — só consulta
  `query.rgbmatrix` se `!state.matrixStates[selected]`.
- `ui/src/console/modals/MatrixEditor.tsx:30-33` — mesma condição.
- Teste de UI (client falso): renderiza a galeria com o catálogo, aplica
  `state` com `project.path = "/tmp/outro.qxw"`; a tela passa a conter "lendo os
  scripts de matriz" e **não** envia nenhum `query.rgbmatrix_scripts` novo.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**O que funciona bem:** ao remontar a aba (sair/voltar às Funções), tudo recarrega.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** Depois de abrir o show da noite, a aba Matrizes fica
  vazia/presa; o operador acha que o show não tem scripts.
- **[ERGONOMIA / LENTIDAO]** Se o `MatrixEditor` for aberto depois da troca para
  uma matriz de mesmo id, os campos mostram os valores do show anterior. O
  operador decide a velocidade olhando um número que não é daquele show.

**Cenário de Teste Prático:**
1. Abra o show A, SETUP › Funções › Matrizes, confirme os scripts.
2. Abra o show B pelo dropdown (sem sair da aba).
3. A galeria continua "lendo os scripts…"; o botão Aplicar some, a galeria não volta.
4. Volte às Funções e entre em Matrizes: aí sim aparecem os scripts do B.

## Proposta (menor conserto)

**UI (2 linhas + 1 reset):**

1. `ConsoleApp`: acrescentar `"query.rgbmatrix_scripts"` à lista de re-query da
   troca de projeto.
2. `store.ts`: no reset do caminho novo, incluir `matrixStates: {}` e
   `matrixMaps: {}` (e, de quebra, `sceneStates: {}`, que tem o mesmo risco).
3. Opcional (defensivo): a galeria re-consultar quando `state.projectPath` mudar
   (dependência do efeito) — resolve até se o ponto 1 for esquecido.

## Aceite

- [ ] Abrir/Novo show com a aba Matrizes aberta recarrega scripts + matrizes sem
      sair da aba (teste de UI: após `state` de outro caminho, sai um
      `query.rgbmatrix_scripts` e some o "lendo…").
- [ ] O estado de matriz do show anterior não é exibido no show novo (teste de
      store: `matrixStates` vazio após a troca).
- [ ] O modal do SHOW consulta `query.rgbmatrix` ao abrir, mesmo com id presente no
      cache antigo.

## Answer

`ConsoleApp` inclui `query.rgbmatrix_scripts` na re-consulta da troca de projeto;
o reducer de `state` com caminho novo limpa `matrixStates`/`matrixMaps` (junto de
`matrixScripts`); a galeria reenvia `query.rgbmatrix_scripts` quando
`projectPath` muda (e zera a seleção), e o `MatrixEditor` volta a consultar
`query.rgbmatrix` sempre que o estado daquele id não está no cache — como o cache
é limpo na troca, cobre o show novo de id repetido.

Teste em `matrizes-galeria.test.tsx`: com catálogo e matriz na tela, aplica
`state` de `/tmp/outro.qxw`, confere a query nova, o cache vazio e a volta do
catálogo (sem ficar em "lendo…"). `store.test.ts` cobre a limpeza dos caches.
