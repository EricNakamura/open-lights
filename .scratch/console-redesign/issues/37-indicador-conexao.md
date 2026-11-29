# Console sem indicador de conexão (engine offline/token errado = tela vazia muda)

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: chip de conexão no TopBar do SHOW e no header do SETUP ("Conectando…" / "Engine offline · reconectando") usando `state.status`, que já existia no store e não era lido por ninguém.
- **Arquivos**: `ui/src/console/TopBar.tsx`, `ui/src/setup/SetupHeader.tsx`, `ui/src/setup/SetupScreen.tsx`, testes (`show.test.tsx`, `setup-s4.test.tsx`).
- **Verificação**: `npm --prefix ui test` → 80 verdes; `npx tsc -b` limpo.
- **Gotchas**: comando com socket fechado segue descartado em silêncio (`protocol.ts:294-298`) — a decisão de enfileirar ficou de fora.
- **Próximo**: —

## Contexto

O `App` já rastreia o estado da conexão (`ui/src/App.tsx:46` → `store.status: "connecting" | "open" | "closed"`, `ui/src/store.ts:22`) e o `EngineClient` reconecta a cada 1 s (`ui/src/protocol.ts:288`). **Nada no console novo renderiza isso** — só o app legado em quarentena mostrava (`ui/src/legacy/LegacyApp.tsx:51`).

Senso comum: com o engine desligado, token errado ou porta ocupada, o operador vê um console vazio sem nenhuma mensagem — parece que o show não tem nada, não que a conexão caiu.

## Escopo

- Indicador de estado no console (candidato: TopBar, ao lado do SETUP — "Conectando…" / "Engine offline · reconectando" em vermelho) usando `state.status`; enquanto `connecting/closed`, deixar claro que os dados podem estar velhos.
- Comando com socket fechado é **descartado em silêncio** (`ui/src/protocol.ts:294-298`) — decidir se enfileira ou se o indicador já cobre (o operador vê que não está conectado).
- Opcional: mensagem na StatusBar no primeiro carregamento ("conectando ao engine…").

## Aceite

- Engine desligado → indicador vermelho visível; religar → some sozinho (reconexão já existe).
- Teste de UI: `status: "closed"` renderiza o aviso.

Refs: `ui/src/App.tsx`, `ui/src/protocol.ts` (`onStatus`/reconnect).
