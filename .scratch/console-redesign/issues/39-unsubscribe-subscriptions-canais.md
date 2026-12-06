# Subscriptions de canais nunca são canceladas (drawer do EDIT e DESK seguem streamando)

Type: implement
Status: done (29/nov/2026)
Blocked by: —

## Relatório — 29/nov/2026

- **Mudou**: sair do EDIT/drawer e do modo DESK envia `subscribe {channels: [], channels_hz}` — assinatura vazia = o host não emite `channels.values` (última vence na conexão). Zero mudança de Rust (`subscription()`/`channels_hz()` já tratam vazio).
- **Arquivos**: `ui/src/console/drawer/ProgrammerDrawer.tsx`, `ui/src/setup/desk/DeskView.tsx`, `packages/protocol/README.md` (1 linha), `show.test.tsx`/`setup.test.tsx` (asserts).
- **Verificação**: `npm --prefix ui test` → 81 verdes; `cargo test -p openlights-protocol` → 24; `npx tsc -b` → limpo.
- **Gotchas**: telas clássicas em quarenta (`ui/src/screens/SimpleDesk.tsx`/`Monitor.tsx`) também assinam sem limpar — intocado (fora do app). Troca de universo no DESK segue last-wins, como a issue previa.
- **Próximo**: nil — fechada. Confirmar no app real (verificação visual acumulada).

## Contexto

O `subscribe` de canais é por conexão (a última vence — `packages/protocol/README.md`) e não há unsubscribe: nenhuma das duas telas que assinam limpa a assinatura ao sair.

## Achados (QA 26/nov/2026)

- **Drawer do EDIT**: assina `{channels:[0], channels_hz:12}` no mount (`ui/src/console/drawer/ProgrammerDrawer.tsx:31-33`) e nada no unmount — em LIVE o stream de 12 Hz continua a conexão inteira (o drawer nem está na tela).
- **DESK**: assina `{channels:[universe], channels_hz:25}` ao trocar de universo (`ui/src/setup/desk/DeskView.tsx:19-21`) e nada ao sair do modo DESK — voltar para SIMPLES/TÉCNICO mantém 25 Hz de tráfego.

## Escopo

- Decidir a forma do unsubscribe (ex.: `subscribe {channels: [], channels_hz}` para limpar, ou o host limpar a assinatura quando não há canais) e aplicar no unmount das duas telas (e na troca de universo do DESK já basta o last-wins).
- Conferir o custo: 512 canais a 25 Hz em toda conexão quando ninguém olha.

## Aceite

- Sair do EDIT/DESK → nenhum `channels.values` periódico chega (teste de UI com mock do client + comando de limpeza).

Refs: `issues/27-desk-setup-tecnico.md`, `packages/protocol/README.md` (transporte `subscribe`).
