# Erros/recusas do engine não aparecem na UI (UPDATE silencioso, paleta sem seleção, etc.)

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: `error` do engine deixa de ser descartado — vai para `AppState.lastError`; o `ErrorToast` (novo, montado no `ConsoleApp`) mostra `comando · motivo`, fecha no × e some em 6 s.
- **Arquivos**: `ui/src/store.ts`, `ui/src/console/ErrorToast.tsx` (novo), `ui/src/console/ConsoleApp.tsx`, `ui/src/console/show.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 80 verdes; `npx tsc -b` limpo.
- **Gotchas**: só os erros; confirmação de sucesso (STORE/UPDATE) ficou de fora — segue na issue.
- **Próximo**: decidir a confirmação de sucesso (opcional na issue).

## Contexto

O evento `error {command, reason}` (`ui/src/protocol.ts:153`) é **descartado** no reduce: `case "error": return state` (`ui/src/store.ts:253-255`) e nenhum componente lê `reason`. A issue 13 já registrou o gotcha ("a UI não mostra erros ainda").

## Casos que hoje falham em silêncio (QA 26/nov/2026)

- **UPDATE recusado**: sem alteração desde o load ("nenhum canal alterado") ou origem apagada — o botão fica habilitado e nada acontece na tela.
- **Paleta sem seleção**: `programmer.apply_palette` com seleção vazia → `error`; o clique na pool não dá retorno.
- **Editor de matriz sem estado de erro**: `query.rgbmatrix` que falha deixa "carregando matriz…" para sempre (`ui/src/console/modals/MatrixEditor.tsx:30-33,70-71`).
- **Renomear/apagar**: nome vazio reverte sem mensagem (`PlaybackGrid.tsx:226-227`); apagar função **rodando** não a para nem avisa (`:263-304`).
- Demais recusas de comandos (ex.: `programmer.store` sem valores, `fixture.set_patch` inválido, observer read-only).
- **Sem confirmação de sucesso** para ações de gravação: STORE/UPDATE mudam a cena mas nada na tela confirma "gravado" (o chip do drawer some/continua sem mensagem); TAP do drawer não dá retorno no primeiro toque.
- **Vazio × carregando**: "sem paletas no show" aparece igual antes do `palettes.list` chegar (`Pools.tsx:115-116,135-136`).

## Escopo

- Guardar a última mensagem de `error` no store (com `command`) e mostrá-la na UI — candidato: linha da StatusBar do console / toast no shell, auto-dismiss + fechar manual.
- Mensagem em pt-BR claro; sem jargão de protocolo.
- Opcional (decidir): confirmação breve de sucesso para STORE/UPDATE ("gravado em «cena»").

## Aceite

- UPDATE com nada alterado → mensagem visível com o motivo.
- Paleta sem seleção → mensagem visível.
- Teste de UI: evento `error` renderiza e some (ou fecha).

Refs: `issues/13-update-store-celula-ocupada.md` (gotcha), `packages/protocol/README.md` (evento `error`).
