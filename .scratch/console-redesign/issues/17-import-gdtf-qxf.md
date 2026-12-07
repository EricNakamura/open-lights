# Importar .GDTF / .QXF

Type: implement
Status: done (29/nov/2026) — **.QXF-only; GDTF fora do v1 (decisão do Eric)**
Blocked by: —

## Relatório final — 29/nov/2026

- **Decisão do Eric**: fechar a issue como **.QXF-only**. O `.GDTF` fica fora do v1 — exigiria leitor de ZIP (nenhum no repo; `flate2` só transitivo via `png`), envio binário/base64 no WS (a UI lê `File.text()`) e a tabela de atributos do fork (`plugins/gdtf`, que não está neste repo).
- **Mudou nesta data**: rótulo do dropzone da Library alinhado ao que existe — "+ Importar .QXF" (antes prometia GDTF) e `title` diz "GDTF fora do v1 (issue 17)".
- **Verificação**: `npm --prefix ui test` e `npx tsc -b` na rodada final (87 verdes, limpo).
- **Próximo**: nil — fechada. Se o GDTF voltar: nova issue com leitor de zip + base64 + tabela de atributos.

## Relatório — 26/nov/2026 (`.QXF`)

- **Mudou**: comando `fixture_def.import { filename, content }` — o host valida com `FixtureDef::load`, grava no diretório de definições (`--fixtures`; só o basename, extensão `.qxf`, fallback `"Fabricante - Modelo.qxf"`), recarrega o catálogo (`load_defs`) e re-instancia o runtime (`reload_timer` — uma def nova passa a resolver fixtures antes sem def); emite `fixture_defs.list` + `fixtures.list`. UI: o dropzone da Library agora abre um `<input type="file" accept=".qxf">` (funciona no browser e no WebView; **drag-and-drop não entrou**, decisão) e manda o conteúdo pelo protocolo.
- **Decisão**: o conteúdo viaja como string no JSON do WS (`.qxf` é XML texto pequeno); a UI lê com `File.text()` — sem plugin de dialog do Tauri.
- **Arquivos**: `packages/protocol/src/{schema,dispatch}.rs`, `packages/protocol/README.md`, `apps/cli/src/lib.rs` (`fixture_def_import`; `apply_edit`/`run_project_request`/`run_loop` passaram a levar `&mut FixtureDefCache` + `fixtures_dir`), `ui/src/setup/Library.tsx`, `ui/src/protocol.ts` (+ testes).
- **Verificação**: `cargo test --workspace` → cli 13 (1 novo: grava basename, recarrega o cache, erros de conteúdo/dir), protocol 24; `npm --prefix ui test` → 67 (1 novo: o input manda `fixture_def.import`); `tsc -b` limpo.
- **Gotchas**: sem `--fixtures` o import responde erro claro; o SUBTITLE do dropzone deixou de ser o do design ("ou arraste arquivos aqui" → "toque para escolher") porque não há drag-and-drop.
- **Pendente nesta issue (`.GDTF`)**: parser do container zip (`description.xml` → canais/modos) + tabela de atributos (referência: `plugins/gdtf` do fork), conversão para `FixtureDef` e gravação como `.qxf`; precisa de leitor de zip (dependência nova ou leitor mínimo).
- **Próximo**: `.GDTF` (issue segue aberta).

## Contexto

Dropzone da Library (`+ IMPORTAR .GDTF / .QXF`) desabilitado na v1 (`issues/08`). `.qxf` já é lido pelo engine para as defs do projeto (resources), mas não há importação de arquivo solto; `.GDTF` (zip + XML + modelos 3D) não existe.

## Escopo

- `.QXF`: carregar o arquivo escolhido (Tauri file dialog), registrar a def no catálogo disponível e permitir o patch normal. Definir onde a def mora (do projeto? pasta do usuário?).
- `.GDTF`: parser do container (zip: `description.xml` → canais/modos), conversão para o modelo interno de def; sem geometria/3D no v1.
- Busca no source do fork (`importmanager` do qmlui) como referência de mapeamento GDTF.

## Em aberto

- O design do dropzone sugere drag-and-drop — isso é no Tauri (janela) vs. no browser dev (file input); decidir e documentar.

Refs: `issues/08-s3-setup-simples.md`, `packages/engine/src/fixture_def.rs`.
