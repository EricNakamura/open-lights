# F1.7 — Aceite

Type: acceptance
Status: open (execução do Eric — runbook pronto)
Blocked by: F1.1..F1.6

## Escopo

Rodar **um culto real** com o `Legacy.qxw` no Open Lights, DMX idêntico ao fork no harness, com o fork de banco como fallback; registrar o resultado. Ref.: ticket 04 (aceite da v1).

## Notes

- **Pré-requisitos prontos** (`confira o estado ao executar`): app Tauri
  (`apps/desktop`) com engine + UI em processo único; gate da F1 verde
  (`notes/gate-f1`); gate da matriz verde (`notes/gate-f13`); 137 testes Rust +
  11 vitest.
- **Runbook**: `notes/f17-aceite-runbook.md` — antes/durante/depois, com o
  formulário de registro.
- **Aberto até o culto**: qualquer divergência encontrada vira ticket com
  roteiro replayável.
