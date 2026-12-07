# Modal SAÍDAS: APLICAR persiste defaults, cria outputs e não dá para limpar

Type: implement
Status: done (29/nov/2026)
Blocked by: —

## Relatório — 29/nov/2026

- **Mudou**: modal SAÍDAS agora compara cada campo com o valor original — **nenhum `patch.set_output`** se nada mudou (nem `<Output>` criado); só os campos alterados vão no comando; IP vazio limpa o destino (`output_ip=""` → o host remove `outputIP` **e** `outputUni` no `<PluginParameters>`). Drafts são re-sincronizados quando `patch.list` muda com o modal aberto.
- **Arquivos**: `ui/src/setup/modals/OutputsModal.tsx`, `packages/engine/src/edit.rs` (`patch_set_output` + teste de apply vazio/limpar/round-trip), `ui/src/setup/setup-s4.test.tsx` (teste de "nada mudou" e "limpar IP").
- **Verificação**: cargo (engine/protocol/cli) → 136/24/15 verdes; `npm --prefix ui test` → 86 (1 novo); `npx tsc -b` → limpo.
- **Gotchas**: limitação assumida — limpar **só** o `outputUni` (mantendo IP) não tem representação no comando; limpar o IP remove o destino inteiro. Reportar erro de IP inválido segue no `ErrorToast` (issue 32); o seletor de protocolo continua no-op (item 1 da 42).
- **Próximo**: nil — fechada. Verificação visual no app real segue acumulada.

## Achados (QA de interface, 26/nov/2026 — verificado)

- **`transmit_mode` nulo vira "Full" e é sempre enviado** (`ui/src/setup/modals/OutputsModal.tsx:22,53-59`): APLICAR grava "Full" em universos nunca configurados e o host cria `<Output Plugin="ArtNet">` para universo sem saída (`packages/engine/src/edit.rs:769-777`; o teste atual trava o envio — `setup-s4.test.tsx:351-355`).
- **Não dá para limpar um valor**: IP/uni vazios são omitidos do comando e o host só seta quando `Some` (`edit.rs:805-816`) — não há como remover um destino configurado.
- **Drafts velhos**: inicializados uma vez no mount (`OutputsModal.tsx:16-27,40`); se `patch.list` atualizar com o modal aberto, os campos mostram valores antigos.
- **Falha silenciosa**: IP inválido → engine responde "IP inválido" (`edit.rs:807-809`) e o modal fecha igual (feedback — issue 32).
- O select de protocolo é no-op (issue 42, item 1).

## Escopo (decidir)

- Enviar só o que mudou (dirty por campo) e suportar limpar (ex.: campo vazio = remover `output_ip`/`output_uni`, `transmit_mode` nulo = não enviar).
- Não criar `<Output>` para universo sem destino (ou só ao aplicar algo de verdade).
- Re-sincronizar drafts quando `patch.list` mudar (ou fechar/reabrir).

## Aceite

- Abrir e APLICAR sem mexer em nada → nenhum `patch.set_output` e nenhum `<Output>` novo no `.qxw`.
- Limpar o IP → destino removido; round-trip preservado.
- Testes de UI/host cobrindo os dois.

Refs: `issues/09-s4-setup-tecnico-modais.md`, `issues/18-saidas-protocolo-status.md`.
