# Importar .GDTF / .QXF

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

Dropzone da Library (`+ IMPORTAR .GDTF / .QXF`) desabilitado na v1 (`issues/08`). `.qxf` já é lido pelo engine para as defs do projeto (resources), mas não há importação de arquivo solto; `.GDTF` (zip + XML + modelos 3D) não existe.

## Escopo

- `.QXF`: carregar o arquivo escolhido (Tauri file dialog), registrar a def no catálogo disponível e permitir o patch normal. Definir onde a def mora (do projeto? pasta do usuário?).
- `.GDTF`: parser do container (zip: `description.xml` → canais/modos), conversão para o modelo interno de def; sem geometria/3D no v1.
- Busca no source do fork (`importmanager` do qmlui) como referência de mapeamento GDTF.

## Em aberto

- O design do dropzone sugere drag-and-drop — isso é no Tauri (janela) vs. no browser dev (file input); decidir e documentar.

Refs: `issues/08-s3-setup-simples.md`, `crates/engine/src/fixture_def.rs`.
