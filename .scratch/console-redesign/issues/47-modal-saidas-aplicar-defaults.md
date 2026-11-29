# Modal SAÍDAS: APLICAR persiste defaults, cria outputs e não dá para limpar

Type: implement
Status: needs-triage
Blocked by: —

## Achados (QA de interface, 26/nov/2026 — verificado)

- **`transmit_mode` nulo vira "Full" e é sempre enviado** (`ui/src/setup/modals/OutputsModal.tsx:22,53-59`): APLICAR grava "Full" em universos nunca configurados e o host cria `<Output Plugin="ArtNet">` para universo sem saída (`crates/engine/src/edit.rs:769-777`; o teste atual trava o envio — `setup-s4.test.tsx:351-355`).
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
