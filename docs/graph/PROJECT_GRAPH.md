# Grafo estrutural (curado)

Mapa de alto nível do workspace: o que cada nó possui e de quem depende.
**Por crate** (não por arquivo) — barato de manter e suficiente para medir impacto.

- Derivado: `docs/graph/graph.json` (rode `node docs/graph/generate.mjs` após mexer na fronteira de crate/módulo).
- Detalhe do contrato do fio: `packages/protocol/README.md`. Decisões: `docs/adr/`. Vocabulário: `GLOSSARY.md`.

## Nós (crates Cargo)

| Nó | Caminho | Depende de | Possui | Testes |
|---|---|---|---|---|
| `openlights-engine` | `packages/engine` | — | Núcleo semântico: fades/HTP-LTP/GM/blackout, funções (Scene/RGBMatrix/Chaser/Collection), VC, programmer, paletas, fixture defs, universo, `xml`/`workspace`/`doc`/`edit`, `lua_script`, `clock` | inline `#[cfg(test)]`; corpus em `packages/engine/testdata/` |
| `openlights-artnet` | `packages/artnet` | — | Módulo Art-Net (ArtDmx/ArtPoll/Reply), autoconfig por universo | inline |
| `openlights-protocol` | `packages/protocol` | `engine` | Contrato UI↔engine: `schema`/`dispatch`/`server`/`layout` + `README.md` (referência única) | inline (inclui completude do README) |
| `openlights-cli` | `apps/cli` | `artnet`, `engine`, `protocol` | Host: runner headless, servidor WS, carrega/roda `.qxw`, grava captura | inline |
| `openlights-app` | `apps/desktop` | `cli` (+ `tauri`) | Shell Tauri (`main.rs`): engine em thread dedicada, injeta token | inline |
| `openlights-conformance` | `apps/conformance` | — | Comparador do harness (oráculo de conformidade) | inline |
| `openlights-viewer` | `apps/viewer` | `artnet` | Visualizador Art-Net no fio (binário separado) | inline |

## Nós (fora do Cargo)

| Nó | Depende de | Possui | Testes |
|---|---|---|---|
| `ui/` | protocolo (WS) | React+Vite+Tailwind v4: `protocol.ts` (cliente), `projectFiles.ts` (diálogos nativos), `store.ts` (`reduce`), `console/` (SHOW/SETUP+programmer), `setup/`, `lib/` (dip/patch/tap), `packages/` (libs locais em fonte TS, ex. `context-menu/`). O npm **não** entra como nó (lockfile, não código) | vitest (`*.test.ts[x]`) |

## Arestas

```
apps/cli ──▶ packages/artnet
apps/cli ──▶ packages/engine
apps/cli ──▶ packages/protocol ──▶ packages/engine
apps/desktop ──▶ apps/cli
apps/viewer ──▶ packages/artnet
ui ──(WS: packages/protocol/README.md)──▶ packages/protocol
```

## Fluxos que cruzam nós

- **Comando/evento UI↔engine** → skill `protocolo` (`schema`→`dispatch`→`README`→`ui/src/protocol.ts`→`ui/src/store.ts`→testes).
- **Edição no `.qxw`** → skill `qxw-edicao` (`packages/engine/src/edit.rs`→`workspace`/`doc`→`dispatch`→host→round-trip).
- **Tela do console** → skill `console-ui` (`ui/src/console|setup`).
- **Núcleo semântico** (fades/prioridades/ordem de tick) → gate do oráculo em `.scratch/construcao/notes/gate-*/run-gate.sh` + ADR-0002/0004.
