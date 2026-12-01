# 02 — Header do SETUP: dropdown Show

Type: task
Status: done

## Relatório — 30/nov/2026

- **Mudou**: o canto esquerdo do header do SETUP deixou de ter quatro botões soltos. O nome do show e as ações **Novo**, **Abrir**, **Salvar** e **Cenas…** agora vivem num único dropdown `Show ▾`, aberto abaixo do gatilho pela lib local `@openlights/context-menu`; o nome pode usar até 420px e trunca quando precisa. **Salvar** fica desabilitado sem alterações e **Cenas…** mantém o destaque em accent.
- **Arquivos**: `ui/src/setup/SetupHeader.tsx`, `ui/src/setup/setup.test.tsx`, `ui/src/setup/setup-s4.test.tsx`, `ui/src/setup/scene-wizard.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 101; `npx tsc -b` limpo.
- **Próximo**: validar no app real (abrir/salvar/cenas pelo dropdown e nome longo truncando).

## Escopo

Agrupar no header do SETUP o nome do show e as ações do projeto num dropdown com o rótulo **Show**, liberando espaço para o nome. Fechar por item, Escape ou clique no backdrop (comportamento da lib).

## Fora de escopo

- Mudar o botão **← Voltar ao show** (navegação continua visível).
- Ações novas no menu (o conjunto é o que já existia).
