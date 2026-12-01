# 25 — Remover `ui/tsconfig.tsbuildinfo` do git

Type: task
Status: done

## Relatório — 01/dez/2026

- **Mudou**: `ui/tsconfig.tsbuildinfo` saiu do índice e entrou no `.gitignore`.
- **Arquivos**: `.gitignore`.
- **Verificação**: `git ls-files ui/tsconfig.tsbuildinfo` → vazio; `npx tsc -b` → limpo e o arquivo regenerado fica ignorado.
- **Gotchas**: o arquivo continua sendo gerado localmente.
- **Próximo**: nenhum.

## Escopo

O artefato de build do TypeScript não deve ser versionado.

## Causa

`ui/tsconfig.tsbuildinfo` está no git e é reescrito a cada `tsc -b` (aparece
modificado no commit 77a493a). É saída específica da máquina: ruído e conflito
em toda mudança de UI.

## Correção

- `git rm --cached ui/tsconfig.tsbuildinfo`.
- Adicionar `ui/tsconfig.tsbuildinfo` ao `.gitignore`.
- Confirmar que o build continua (o arquivo é regenerado local).

## Aceite

- [ ] `git ls-files ui/tsconfig.tsbuildinfo` vazio.
- [ ] `npx tsc -b` limpo e `git status` sem o arquivo depois do build.

## Arquivos

`.gitignore`.
