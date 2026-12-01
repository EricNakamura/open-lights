# 10 — EFX: adicionar grupos além de fixtures

Type: task
Status: done

## Relatório — 30/nov/2026

- **Mudou**: o seletor “Adicionar fixture” do editor de EFX virou **“Adicionar fixture ou grupo”**, com `<optgroup>` de Grupos e de Fixtures. Escolher um grupo e clicar **Adicionar** envia `efx.add_fixture` para cada fixture do grupo, com o mesmo head escolhido; membros já presentes (fixture+head) são pulados.
- **Arquivos**: `ui/src/console/modals/EfxEditor.tsx`, `ui/src/setup/setup.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 107; `npx tsc -b` limpo; `npm run build` ok.
- **Gotchas**: grupo com fixture de vários heads entra só no head escolhido (0 por padrão); para os demais, adicionar o grupo de novo com outro head.
- **Próximo**: validar no app real adicionar um grupo num EFX e conferir o movimento dos moving heads.

## Escopo

No editor/criação de EFX, poder escolher grupos do show além de fixtures individuais.
