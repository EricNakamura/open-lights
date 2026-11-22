# S5 · Limpeza, testes e aceite (telas antigas fora do nav)

Type: implement
Status: done
Blocked by: 03, 07, 08, 09

## Escopo

Fechamento do passe: tirar as telas antigas da navegação, limpar CSS/classes mortas, consolidar testes e rodar o aceite visual contra a referência.

## Notes

- **Navegação**: `App.tsx` sem as abas antigas (VC / Simple Desk / Monitor / Editores). Rotas internas preservadas:
  - **Editores (F2)** acessível pelo menu de contexto da célula no SHOW (`Editar cena (F2)` quando a célula é uma Scene; `Editar matriz` para RGBMatrix) — rota interna, sem restyle.
  - **Simple Desk** e **Monitor**: sem rota por agora (código preservado; destino na issue 22). `ContextMenus/` fica (usado pela VC desmontada + célula).
  - **VirtualConsole**: desmontada do nav; código preservado (o trabalho de contexto/edição não commitado fica no histórico após o commit de segurança).
- **CSS**: remover do `styles.css` só as classes que perderam todos os usuários (VC/desk/monitor/editors do F2 continuam em uso pelas rotas internas — manter as delas). O CSS novo é Tailwind/tokens.
- **Testes**: `screens.test.tsx` (Monitor/Simple Desk) e `VirtualConsole.test.tsx` continuam válidos (componentes preservados); `editors.test.tsx` idem. Consolidar os novos (lib/dip, lib/patch, lib/kinds, smoke do Shell/SHOW/SETUP, interações da 07/09). `npm --prefix ui test` + `cargo test` verdes.
- **Docs**: `GLOSSARY.md` ganha os termos do console (Console/SHOW, SETUP, Pools, Programmer, Bancada, Blind, Célula/Cena, DIP switch?) — só os que nascerem aqui; `README.md`/`SPEC.md` atualizados no parágrafo de status; `map.md` deste esforço com as decisões finais e o que ficou nas issues.
- **Aceite**: regenerar os renders (pipeline em `research/01-referencia.md`) e comparar tela a tela: 01 LIVE, 02 EDIT, 03 BLIND, 04/05 SETUP, 06 modais. Registrar divergências aceitas no `map.md`.
- **Commit de segurança** do trabalho pendente acontece **antes** da fatia 01 (nota do mapa) — conferir que ele foi feito.

## Critérios

- Nenhuma aba antiga no shell; rotas internas funcionando (Editores pela célula).
- Suítes de teste verdes; aceite visual registrado no mapa.

## Entrega (22/nov/2026)

- **Navegação**: o atalho temporário "Clássicas" saiu do TopBar. Os **Editores** abrem como rota interna pelo menu de contexto da célula (botão direito → `Editar cena/matriz (F2)`) com o shell antigo em modo `only` (sem as abas). Simple Desk/Monitor/VC-canvas seguem no código, sem rota — destino na issue 22.
- **CSS**: nenhuma classe órfã a remover (as telas clássicas continuam montáveis na rota interna); a colisão `.grid`/`.cell` já foi resolvida no S1.
- **Volta ao SHOW** do SETUP funcionando; cromo do EDIT/BLIND e drawer no lugar.
- **Bugs corrigidos no aceite**: (1) `window.prompt` → nomeação inline na célula (WebView2 não tem prompt); (2) servidor libera o **papel de controle** quando o socket desconecta (um refresh do app ficava observador para sempre — `observer_read_only`); (3) sliders do COLOR encolhiam o `input range` e transbordavam sobre o TEMPO (`min-w-0`/`w-0`).
- **Aceite visual** (app real + engine, 1920×1080, projeto `/tmp/palettes.qxw` = Legacy + 9 paletas): quadros 01 (LIVE), 02 (EDIT com seleção de grupo/paleta + drawer), 03 (BLIND com chrome vermelho e `BLIND ATIVO…`/`SAÍDA CONGELADA`), 04 (SETUP simples), 05 (técnico) e 06 (modais de saídas/adicionar) conferidos. Desvios esperados: bancadas = sliders do corpus (1), GENÉRICOS RÁPIDOS vazio (defs do corpus), paletas/posições limitadas ao que o projeto tem, `UNIV 1–4` vem dos universos do arquivo.
- **Testes**: Rust **193** verdes (inclui o release do controle no servidor e os setters semânticos); UI **53** verdes (dip, patch, setup S3/S4, console S0/S1/S2). Build limpo.
- **Docs**: GLOSSARY (Console/SETUP/Pool/Célula/Bancada/Programmer/Blind), README/SPEC com o redesenho, mapa com o progresso.
