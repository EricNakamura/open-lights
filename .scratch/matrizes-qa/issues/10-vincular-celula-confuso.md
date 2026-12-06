# 10 · "Aplicar"/"Vincular célula": o vínculo já está na grade, não cria página "Matrizes" e salta uma célula

Type: task
Status: resolved
Severity: sugestao
Effort: S

## Relato

O botão **Vincular célula NN** parece não fazer nada no caso comum: a matriz
recém-criada já aparece na grade porque o `consoleSlots` **preenche** as funções
sem vínculo na página 0 (fill). O vínculo só “fixa” a mesma posição; a mensagem
diz "vinculada à célula 22" e nada muda na tela. Além disso:

- sem `<ConsolePage>` no projeto (caso do corpus e de muitos shows), a galeria
  usa `slot = functions.length` na página 0 e **cria** essa página sem nome — o
  wizard de cenas criaria uma página nomeada ("Matrizes") e a galeria só a prefere
  se já existir;
- depois do primeiro vínculo, o fill e o vínculo explícito discordam: a próxima
  matriz criada aparece no slot do fill e o `freeCell` aponta um a mais — ao
  vincular, ela **pula uma célula** para a direita.

Evidência:

- `ui/src/setup/functions/MatrixGallery.tsx:46-65` (`freeCell`) — sem páginas:
  `slot: functions.length`; o label em `:523-525`.
- `ui/src/console/grid/slots.ts:32-49` — o fill da página 0 mostra toda função sem
  vínculo em qualquer página.
- `packages/engine/src/edit.rs:1645-1701` — `console_set_cell` aceita até 48 slots e
  **cria** o `<ConsolePage>` sem nome se não existir.
- WS real: projeto sem páginas → `console.set_cell page 0 slot 21 function 4` →
  `console.list` passa a ter `pages:[{id:0,name:"",cells:[{slot:21,function:4}]}]`.
  O teste do repo já usa `name:""` (página numerada).
- Uma matriz criada e não vinculada sai em slot 22 pelo fill; `freeCell` devolve 23
  (primeiro `undefined` depois do fill) — vincular move para 23.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**O que funciona bem:** o comando é idempotente, persiste no `.qxw` (verificado no
reabrir) e a preferência pela página "Matrizes" existe quando ela está lá.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** O operador clica em Vincular, lê "vinculada", olha a
  grade e não vê diferença; fica em dúvida se gravou.
- **[SUGESTAO MA3 MODERNIZADA]** Matrizes mereciam o mesmo tratamento das cenas do
  wizard: página "Matrizes" nomeada, com as animações agrupadas.

**Cenário de Teste Prático:**
1. SETUP › Funções › Matrizes, escolha grupo+script e Aplicar.
2. A matriz já está na grade (fill) mesmo sem vincular.
3. Clique em "Vincular célula": o aviso aparece, a célula continua igual.
4. Crie outra matriz e vincule: ela muda de posição (salta uma casa).

## Proposta (menor conserto)

**UI (`freeCell`), pequeno:**

1. Calcular o primeiro slot **não ocupado pela função selecionada**: se ela já é
   visível no fill, o alvo é a própria posição (vinculo idempotente e sem salto).
2. Se não houver página "Matrizes", criar uma página via `console.add_page` e
   vincular nela (o nome pode ficar vazio até o protocolo expor o
   `console_add_page_named`, que já existe no engine). É o comportamento do wizard.
3. Ajustar a copy: "fixar na célula NN" (e "já está na célula NN" quando coincide),
   em vez de "vinculada".

**Protocolo (opcional, se o nome importa):** `console.add_page {name?}` mapeando
para `console_add_page_named`; o nome é extensão nossa no `<ConsolePage>` (o fork
descarta, como o wizard já assume).

## Aceite

- [ ] Vincular uma matriz que já aparece no fill não a desloca e a mensagem
      informa que ela já está naquela célula (ou "fixada").
- [ ] Criar + vincular duas matrizes seguidas não deixa buraco nem salto de célula.
- [ ] Com páginas existentes, a galeria prefere a "Matrizes"; sem ela, cria/vincular
      numa página nova em vez de misturar com a página 0 (ou explica a escolha).
- [ ] O vínculo continua sobrevivendo a salvar/reabrir (teste WS/host já existe).

## Answer

`freeCell` (`MatrixGallery.tsx`) agora devolve o slot **consistente com o fill**:
se a matriz já aparece na grade (inclusive pelo fill da página 0, ou numa página
com vínculo), o alvo é a própria posição — o botão vira "Já na célula NN" e o
aviso diz "já está na célula NN: vínculo fixado", sem pular célula. A página
"Matrizes" continua preferida quando existe; o vínculo é um único
`console.set_cell` idempotente.

Testes em `matrizes-galeria.test.tsx`: com página e fill (matriz no slot 01 →
fixa 01, não 02), sem páginas (fixa o slot em que já aparece) e com duas páginas
(matriz fora da grade → prefere "Matrizes", página 1).

Limitação: a página **"Matrizes" nomeada** não é criada — `console.add_page` não
aceita nome (Rust/protocolo é do outro worker). Sem páginas, o `set_cell` cria a
página 0 no slot do fill; nomear quando o protocolo expuser `name`.
