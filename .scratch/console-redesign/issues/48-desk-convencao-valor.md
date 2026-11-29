# DESK: convenção de canal e valor exibido (pós-GM) a decidir

Type: implement
Status: needs-triage
Blocked by: —

## Achados (QA de interface, 26/nov/2026 — verificado)

- **Canal 0-based**: o DESK mostra/rotula o canal cru do engine (0–511, `ui/src/setup/desk/DeskView.tsx:30-35,41,52`) enquanto o resto do SETUP é 1-based (`A001`, `Univ 1`). O porte do Simple Desk clássico era 0-based — decidir e documentar (ou alinhar ao 1-based do resto).
- **Valor exibido é pós-GM**: o stream do Monitor vem depois do Grand Master (`crates/cli/src/lib.rs:276-277` → `post_gm`); com GM < 100% ou blackout o número na tela não é o que o operador escreveu no canal. Decidir: mostrar o pré-GM no DESK (o Simple Desk clássico mostrava o quê?) ou sinalizar o efeito do GM.
- Sem indicação de canal preso pelo Simple Desk vs escrito por cena/slider (o override tem prioridade máxima — `mastertimer.rs:306-307`).
- Reset universo sem confirmação → issue 40; subscribe sem unsubscribe → issue 39.

## Aceite

- Convenção de numeração decidida e consistente com o resto da tela (ou documentada a exceção).
- Valor mostrado no DESK corresponde ao valor do canal do Desk (pré-GM) ou a diferença fica explícita.
- Testes: UI (numeração/copy) e engine/protocolo se o stream ganhar um modo pré-GM.

Refs: `issues/27-desk-setup-tecnico.md`, `issues/18-saidas-protocolo-status.md`.
