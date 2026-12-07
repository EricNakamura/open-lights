# Assistente "gerar console automático"

Type: implement
Status: done (26/nov/2026)
Blocked by: 12, 15

## Relatório — 26/nov/2026

- **Mudou**: o card "GERAR CONSOLE AUTOMÁTICO" do assistente ficou funcional — comando `console.generate` → host cria 1) grupos por heurística de nome (palavras-chave `frente/front`, `aereo/lateral`, `piso/chao/floor`; o resto vai para **Palco**; acento dobrado; reaproveita grupo de mesmo nome), 2) quatro cenas (Branco Quente `#FFE9C4`, Azul Culto `#1E40FF`, Roxo/Magenta `#A020F0` — dimmer 255 + cor via paletas temporárias — e **Strobo Rápido** com os canais `Shutter` a 255) e 3) o vínculo nos primeiros slots **vazios** da página 0.
- **Trigger do assistente** (mudança de semântica): "Seu palco está pronto!" abre quando há **fixtures patchadas e o console está vazio** (sem funções), uma vez por sessão — antes abria sem fixtures (quando não havia nada para gerar).
- **Decisões (assumidas)**: heurística por nome (o design sugere grupos por região); cores fixas acima; Strobo vira **cena** (o design lista entre as cenas) e é vazio de cor; sem diálogo de confirmação.
- **Arquivos**: `packages/protocol/src/{schema,dispatch}.rs`, `packages/protocol/README.md`, `packages/engine/src/palette.rs` (`Palette::temporary`), `apps/cli/src/lib.rs` (`console_generate`, `fold_accents`, `group_id_by_name`), `ui/src/{protocol.ts,setup/SetupScreen.tsx,setup/modals/FirstRunModal.tsx}`, testes.
- **Verificação**: `cargo test --workspace` → cli 12 (2 novos: geração completa com 4 fixtures nomeadas + erro sem fixtures), protocol 24; `npm --prefix ui test` → 66; `npx tsc -b` limpo.
- **Gotchas**: o assistente ganhou `resetFirstRun()` exportado só para os testes (flag de sessão); as bancadas aparecem de graça (issue 15 lê os grupos).
- **Próximo**: issue 17 (importar .GDTF/.QXF).

## Contexto

Modal B do SETUP (`SEU PALCO ESTÁ PRONTO!`): gerar pools de grupos (Palco, Frente, Aéreo, Piso), um fader de Master Dimmer por grupo e 4 cenas (Branco Quente, Azul Culto, Roxo/Magenta, Strobo Rápido). Desabilitado na v1 (`issues/09`).

## Escopo

Comando/ação "gerar console": a partir das fixtures patchadas (ou de uma seleção), inferir/agrupar por posição do nome? (o design sugere grupos por região) — na prática: criar grupos por agrupamento escolhido, criar as 4 cenas usando paletas Color (Branco Quente/Amarelo, Azul, Roxo/Magenta, + Strobo como matriz/efeito) aplicadas aos grupos, criar as bancadas (issue 15) e a página de console (issue 12).

## Em aberto

- De onde vêm os grupos (nome heurístico das fixtures? escolha do usuário? fixo Palco/Frente/Aéreo/Piso?).
- "Strobo Rápido" é cena ou matriz? (no design está entre as cenas).
- Confirmar com o Eric o fluxo real dele na montagem de um culto.

Refs: `issues/12`, `issues/14`, `issues/15`, quadro 06 da referência.
