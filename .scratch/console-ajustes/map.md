# Ajustes do console (pós-F3)

## Destination

Pequenos ajustes de operação no console (SHOW/SETUP) pedidos pelo Eric depois do fechamento do `console-redesign` — cada um vira uma issue curta aqui.

## Notes

- Pedidos diretos do Eric; sem nova arquitetura. ADRs e skills (`console-ui`, `protocolo`, `qxw-edicao`) valem.
- Nada de telas clássicas; só o console SHOW/SETUP.

## Decisions so far

<!-- índice: uma linha por issue fechada -->

## Abertas

Nenhuma — as 10 issues do review da #15 (#16–#25) foram fechadas em 01/dez/2026.

## Not yet specified

<!-- névoa; graduará em issues -->

- Aviso/confirmação ao **Abrir** outro show ou fechar a janela com alterações não salvas (hoje só o Novo confirma).
- Playback: prioridades/Off-on-Overwritten dos faders, XFade entre cues e velocidade para Chaser/EFX (v1 só cena/matriz).
- Funções: criar cue list/EFX novos, portar o tipo QLC+ **Sequence** e editar modo/direção/offset por fixture no EFX.
- Gerador: capturar look do programmer, variar cor/posição por passo, escolher página do vínculo e Phase por fixture (o v1 suaviza a borda).
- Fixtures: importar o `.qxf` de caminho próprio do show automaticamente (o `.qxw` não guarda esse caminho; a biblioteca padrão do QLC+ já carrega pelo app bundle) e listar instâncias patchadas além dos tipos.
- Funções: apagar as Scenes dos passos de um cue list gerado junto com o cue; criar EFX já com fixtures e excluir em lote.
- Cue list: arrastar os passos existentes para reordenar, arrastar uma cena sobre um passo para substituir e favoritos/pastas na paleta.

## Comments

<!-- rollup escaneável: uma linha por issue fechada -->

- [01 Novo show](issues/01-novo-show.md): `engine.new_project` + botão **Novo** no SETUP (4 universos, recusa sobrescrever); Rust 155/27/20, UI 96. *(Superseded pelo #03: novo agora fica em memória até o primeiro save.)*
- [02 Header Show](issues/02-header-show.md): nome + Novo/Abrir/Salvar/Cenas num dropdown `Show ▾` (lib de menu); UI 101, tsc limpo.
- [03 File dialog](issues/03-file-dialog.md): diálogo nativo (Tauri) para Abrir/Salvar; novo show fica em memória (`path: ""`) e o primeiro save pede o destino; UI 102, Rust workspace verde.
- [04 Playback](issues/04-playback-faders.md): nomes em até 3 linhas na grade; bancada alterna **Grupos/Playback** com 8 faders (Intensidade/Temp/Velocidade), persistidos em `<ConsoleFaders>`; Rust workspace verde, UI 103.
- [05 Funções](issues/05-funcoes-editor.md): modo **Funções** no SETUP com editor de cue lists (passos/tempos/ordem) e EFX (propriedades + membros); Rust 169/30/23, UI 104.
- [06 Cue list + Matricks](issues/06-cue-list-matricks.md): cue list vazio + gerador (blocks/wings/groups/interleave/phase) com preview, Scenes por passo, Chaser e vínculo na célula livre; Rust 174/31/24, UI 105.
- [07 Fixtures do show](issues/07-fixtures-do-show.md): SETUP › FIXTURES lista definições da pasta + tipos usados no show sem `.qxf`, com badge SHOW e rascunho pré-preenchido para salvar; UI 106.
- [08 Funções em grid](issues/08-funcoes-grid-efx.md): cards com busca/ações, criar EFX vazio, apagar cue/EFX em 2 toques (para a função antes), grid responsivo; Rust 175/31/24, UI 107.
- [09 Cue list: paleta](issues/09-cue-paleta-cenas.md): paleta de cenas em grid à esquerda, clique adiciona ao fim e arrastar insere no fim/entre passos; UI 107, build/tsc limpos.
- [10 EFX: grupos](issues/10-efx-grupos.md): seletor do editor aceita grupos (expande nas fixtures com o head escolhido); UI 107, build/tsc limpos.
- [11 Fixtures: testar canais](issues/11-fixtures-testar-canais.md): barra “Testar no show” no editor, slider por canal no endereço da fixture patchada e reset ao sair; UI 107, build/tsc limpos.
- [12 Fixtures: biblioteca padrão](issues/12-fixtures-biblioteca-padrao.md): `--fixtures-lib` varre os `.qxf` do QLC+ em subpastas; `./openlights` descobre a biblioteca no app bundle e o usuário continua gravando em `Fixtures`; smoke WS no Templo OK.
- [13 Fixtures: prioridade show](issues/13-fixtures-prioridade-show.md): editor em **sem `.qxf` → no show → restantes**; Library com mesma ordem e badges **SEM DEF**/**SHOW**; UI 107, tsc/build limpos.
- [14 Substituir fixture](issues/14-substituir-fixture.md): `fixture.replace` mantém ID/nome/patch, remapeia cenas por grupo/cor; ação no Técnico (linha) e no Simples (card inteiro); Rust workspace verde, UI 109.
- [15 Edições em lote](issues/15-edicoes-em-lote-cenas.md): seleção múltipla (Ctrl/Cmd/Shift e arraste em caixa) + barra **Lote** com tempos, valores do programmer, renomear, mover para página, desvincular e apagar; só UI, reusa os comandos existentes; UI 120, tsc limpo.
- [16 Fill página 0](issues/16-fill-pagina-0-global.md): `consoleSlots` em `grid/slots.ts`; fill usa vínculos de todas as páginas; UI 129, tsc limpo.
- [17 Mover: slots visíveis](issues/17-mover-para-pagina-slots-visiveis.md): destino usa os slots visíveis (fill) e reconhece "já estão nesta página"; UI 129, tsc limpo.
- [18 Célula vazia](issues/18-celula-vazia-modificadores.md): Ctrl/Cmd/Shift não abre a nomeação; UI 129, tsc limpo.
- [19 Valores em lote](issues/19-valores-programmer-lote-comando.md): `scene.set_values { ids, values }` (1 mensagem, 1 `scene_state` por cena); Rust ok, UI 129, tsc limpo.
- [20 Arraste com pointer capture](issues/20-arraste-caixa-pointer-capture.md): handlers no grid + captura no início do arraste; `pointercancel` limpa; UI 129, tsc limpo.
- [21 Desvincular faders](issues/21-desvincular-faders.md): limpa células e faders via `unbindFunctions`; UI 129, tsc limpo.
- [22 Barra Lote](issues/22-barra-lote-sem-deslocar-grade.md): depois da grade, sem deslocar as células; UI 129, tsc limpo.
- [23 Seleção acessível](issues/23-selecao-acessivel.md): `aria-pressed` + Ctrl/Cmd+Espaço; UI 129, tsc limpo.
- [24 Rodapés/unbind compartilhados](issues/24-lote-rodapes-e-unbind-compartilhados.md): `ModalFooter` + `unbindFunctions`; UI 129, tsc limpo.
- [25 tsbuildinfo](issues/25-remover-tsbuildinfo.md): fora do git (`.gitignore`).
- [26 BPM nos efeitos](issues/26-bpm-efeitos.md): `Tempo` (Tempo/Batidas) no EFX e na RGBMatrix — em Batidas a duração segue o BPM (`duration × 60000/BPM`, BPM 0 = 120), persistido em `<Tempo>`; `efx.set_property`/`rgbmatrix.set_property` aceitam `tempo` e os states expõem; Rust workspace verde, UI 143, tsc limpo.
