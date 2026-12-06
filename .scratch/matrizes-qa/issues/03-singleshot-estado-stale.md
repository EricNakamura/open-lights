# 03 · SingleShot termina sozinho sem evento: célula e galeria continuam dizendo "rodando"

Type: task
Status: resolved
Severity: ergonomia
Effort: S

## Relato

Quando uma matriz com `RunOrder=SingleShot` chega ao fim, o engine para sozinho
(`write()` devolve false → `stopped` → `postRun`), mas **nenhum evento sai do
tick**. A UI só atualiza `running` por `function.state`, que o host emite em
resposta a comandos. Logo a célula da grade fica acesa "rodando", o `title` diz
"rodando", a galeria mostra **Parar** e o primeiro clique manda `stopped` (no-op);
só o segundo clique inicia.

Evidência:

- `packages/engine/src/rgbmatrix.rs:658-663` — `check_next_step()` false → `write`
  devolve false.
- `packages/engine/src/mastertimer.rs:1835-1837` — `entry.stopped = true`;
  `:1860-1870` — `post_run_entry` no tick seguinte (fade-out).
- `packages/protocol/src/dispatch.rs:397-427` — `function.state` só nasce de
  `function.set_status`; `cli/src/lib.rs:810` (`timer.tick`) não compara o conjunto
  de rodando.
- `ui/src/store.ts:294-302` — só `function.state` mexe em `running`;
  `functions.list` (`:283-293`) **ignora** o `running` que o engine manda em cada
  função.
- `ui/src/setup/functions/MatrixGallery.tsx:96` + `:312-329`; célula em
  `ui/src/console/grid/PlaybackGrid.tsx:828-834`.

Reprodução (WS real, `Legacy.qxw`):

1. `function.set_status {id:15, running}` (`White Pulse`, SingleShot, 16 passos ×
   465 ms).
2. Após ~7,4 s, `query.functions` devolve `running:false` para o 15.
3. A única `function.state` com `id:15` na janela é a de **start**
   (`running:true`). Nenhum stop.
4. No app, a célula/galeria continuaria com o estado de rodando.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**O que funciona bem:** o fade-out de saída roda e a matriz realmente para; a
lógica do SingleShot está fiel ao fork.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** O operador não sabe se o efeito ainda está no palco;
  pode ficar caçando um "apago" que já aconteceu (ou tentar parar algo que já parou).
- **[ERGONOMIA / LENTIDAO]** O badge de "rodando" é a única informação de estado
  na célula; quando mente, o operador planeja o próximo GO em cima de um dado falso.

**Cenário de Teste Prático:**
1. Dispare um hit de SingleShot no refrão.
2. Espere terminar.
3. Olhe a célula: continua "rodando". Clique: o primeiro clique não faz nada e o
   segundo reinicia — no meio da música.

## Proposta (menor conserto)

**Host (`cli/src/lib.rs`, `run_loop`), 1 diff pequeno:** guardar
`let mut running_seen: Vec<u32>` e, depois de `timer.tick(...)`, comparar com
`timer.running_ids()`; para cada id que saiu, `server.broadcast(&[Event::FunctionState
{ id, running: false }])`. Também emite `true` para quem entrou por autostart —
cobre chasers/EFX de graça.

**UI (barato, defensivo):** no reducer de `functions.list`, adotar
`running = new Set(event.functions.filter(fn => fn.running).map(fn => fn.id))`.
Qualquer `functions.list` (create, save, delete) passa a corrigir o badge.

## Aceite

- [ ] Ao fim de um SingleShot, a célula/galeria voltam a "Rodar agora" sem clique.
- [ ] Teste de host: start de um SingleShot curto, ticks até parar; a conexão
      recebe `function.state {running:false}` uma vez (sem spam).
- [ ] `functions.list` reconcilia `running` (teste de store).
- [ ] Cenas/EFX que param sozinhos ganham o mesmo tratamento (não regride).

## Answer

Parte UI feita: o reducer de `functions.list` (`ui/src/store.ts`) agora adota
`running = new Set(functions.filter(fn => fn.running).map(fn => fn.id))`, então
qualquer lista do engine (create/save/delete, query) corrige o badge sem clique.
A parte do host (emitir `function.state` no stop do SingleShot) fica com o worker
de engine; até lá o badge corrige no próximo `functions.list`.

Testes: `store.test.ts` (reconcilia true/false e descarta id ausente) e
`console/show.test.tsx` (célula da matriz deixa `data-running="true"` e o title
vira "parada" quando a lista chega com `running:false`).
