# QA de operação ao vivo — SHOW/SETUP (ma3-qa)

## Destination

Encontrar o que está **parcialmente implementado** ou é **interface sem
funcionalidade** nas telas SHOW e SETUP do console, com evidência no código, e
entregar issues acionáveis no tracker local. O produto é o diagnóstico, não a
correção: nenhum arquivo fora de `.scratch/qa-ma3/` foi alterado.

Fora de escopo (já em andamento em paralelo): **#05 cue list em painel com
GO/lead** e **#06 galeria de RGBMatrix no SETUP**. Também não reabri
follow-ups já declarados no `HANDOFF.md` (Swap/`ChannelModifier` no cálculo
DMX e em cenas — issue 23; limpar só `outputUni` — issue 47; GDTF; Pan/Tilt
16-bit; a convenção `/1000` da posição do `<Monitor>`, que o próprio mapa do
`console-telas` manda conferir e não consegui confirmar sem o runtime).

## Método

1. Papel da skill `open-lights-ma3-qa` (técnico de palco + QA de UX), com os 4
   pilares: velocidade, feedback, segurança operacional e ponte MA3→web.
2. Varredura de `ui/src/console/` (TopBar, ShowScreen/BuskBar, Pools, Bank,
   PlaybackGrid, drawer, StagePanel/StageView, menus, editores) e
   `ui/src/setup/` (Simples, Técnico, Desk, Fixtures, Funções, modais).
3. Cruzamento sistemático:
   - cada `client.send({ cmd })` contra os braços de
     `crates/protocol/src/dispatch.rs` (119 envios; `hello`/`subscribe` são
     transporte e todo o resto tem braço — o problema está na semântica, não no
     fio);
   - cada `Event` do `schema.rs` contra o `switch` de `ui/src/store.ts` (37
     eventos; todos reduzidos — o que falta é **consumo** do dado pela tela);
   - campos de estado lidos pela UI vs. o que o engine preenche
     (`fixture_values`, `state.mode`, `group.size`, override de SimpleDesk);
   - `grep` por `TODO|FIXME|XXX|hack|placeholder|em breve|disabled` (nenhum
     TODO real; os `disabled` são regras de formulário).
4. Cada achado foi confirmado lendo o trecho real e citando `arquivo:linha`.
5. Contraste com os gates existentes: se o comportamento é **assumido em
   teste** da UI, ele foi apontado como risco mesmo assim (ex.: Walk com
   `pan: 50` graus está no `show.test.tsx`, e o comentário da tela diz 50%).

## Lista ranqueada (severidade × esforço)

| # | Issue | Severidade | Esforço | Onde dói |
|---|---|---|---|---|
| 01 | [Atalhos morrem com foco de input; Espaço sequestrado pelo último botão](issues/01-hotkeys-foco.md) | crítico | S | Tap tempo vira stop da cue; S/C/1–9/L/U/B param de responder depois de mexer num fader |
| 02 | [Flash/Testar pode ficar preso em 100%](issues/02-flash-preso.md) | crítico | S | Grupo ou fader travar em cheio no palco |
| 03 | [Locate e Simple Desk ficam ativos e invisíveis no SHOW](issues/03-overrides-teste.md) | crítico | S | Aparelho preso em 100% sem indicação na tela de show |
| 04 | [Grand Master salta ao clique no trilho](issues/04-grand-master-salto.md) | crítico | S | Um clique/encostão muda a saída de todo o rig de uma vez |
| 05 | [Walk apaga o programmer e mira Pan/Tilt em 50°](issues/05-walk-destroi-programmer.md) | ergonomia | S | Perda de trabalho staged e conferência de rig com o mover torto |
| 06 | [Stage PiP, DMX OUT e reconexão disputam a única assinatura](issues/06-assinatura-stream.md) | ergonomia | S | Palco congela/omite universos; stream morre no reconnect |
| 07 | [Efeito inline do drawer não sai na saída](issues/07-efeito-inline-mudo.md) | ergonomia | M | Botão de movimento “ativo” que não move nada até o STORE |
| 08 | [Speed Master promete cue list e não mexe nela](issues/08-speed-master-cue-list.md) | ergonomia | M | Hint diz EFX/Chaser/RGBMatrix; só EFX/matriz obedecem |
| 09 | [Trocar modo DMX em lote só oferece os modos já em uso](issues/09-trocar-modo-lote.md) | ergonomia | S | Ação “Trocar modo” que não troca no caso normal |
| 10 | [Cue list em Batidas continua rotulado/tratado em ms](issues/10-cue-list-batidas-ms.md) | ergonomia | S | Tempo do passo errado por fator BPM |
| 11 | [STORE armado não cancela com Esc e sobrescreve cena sem confirmação](issues/11-store-sem-cancelar.md) | ergonomia | S | Um clique em cena ocupada reescreve o cue |
| 12 | [STORE com efeito inline perde o efeito na célula ocupada e acumula órfãos](issues/12-store-efeito-celula.md) | ergonomia | M | Movimento gravado não entra na cue; lixo no show |
| 13 | [MIDI Learn sem estado de escuta e mapa global por dispositivo](issues/13-midi-learn-sem-feedback.md) | sugestão | S | Não se sabe se o Learn está armado; mapa vaza entre shows |

## Tabela resumo issue → veredito

| # | Veredito de palco |
|---|---|
| 01 | **Risco de acidente ao vivo** — atalho de show deixa de existir ou dispara outro comando |
| 02 | **Risco de acidente ao vivo** — saída pode ficar travada em 100% |
| 03 | **Risco de acidente ao vivo** — override de teste vaza para o show sem indicação |
| 04 | **Risco de acidente ao vivo** — GM sem captura relativa |
| 05 | **Risco de acidente ao vivo** (perda de staged) / ergonomia na mira |
| 06 | Aprovado com ressalvas de ergonomia — palco/DMX OUT mentem após reconnect ou em EDIT |
| 07 | Aprovado com ressalvas de ergonomia — promessa de movimento não cumprida |
| 08 | Aprovado com ressalvas de ergonomia — master global incompleto |
| 09 | Aprovado com ressalvas de ergonomia — função morta no caminho comum |
| 10 | Aprovado com ressalvas de ergonomia — unidade errada no cue |
| 11 | Aprovado com ressalvas de ergonomia — falta cancelamento/confirmação |
| 12 | Aprovado com ressalvas de ergonomia — STORE com efeito inconsistente |
| 13 | Sugestão MA3 modernizada — feedback de Learn e escopo do mapa |

## O que foi verificado e está inteiro (para não reabrir)

- **Contrato do fio**: todo comando do enum que a UI envia tem braço em
  `dispatch.rs`; todo `Event` do `schema.rs` é reduzido em `store.ts`. Não há
  comando sem tratamento — os achados acima são de semântica/host.
- **Confirmações destrutivas**: apagar função/célula/paleta/grupo/fixture/
  universo/.qxf, reset do DESK, Panic e “resolver conflito” têm 2 toques.
  As exceções de segurança estão nas issues 03 (overrides) e 11 (STORE).
- **Fluxo OFFLINE**: indicador de conexão nos dois headers e reconexão
  automática (`protocol.ts:612-617`); a lacuna do reconnect é a assinatura do
  monitor (issue 06).
- **Persistência**: visão da grade, altura da bancada e palco em
  `localStorage` por projeto; atalhos no `<ConsoleShortcuts>` do `.qxw`;
  patch, cenas, faders, paletas e cue lists no round-trip.

## Como validar este lote

Cada issue traz um **Cenário de Teste Prático** e um **Aceite** verificável.
Os gates de UI (`npm --prefix ui test`, `npx tsc -b` em `ui/`) não foram
rodados porque este lote não altera código; a validação de operação é no app
real (`./openlights`) com o `Templo 1.qxw`.

## Fechamento (05/dez/2026)

As **13 issues foram resolvidas e integradas no `main`** (4 branches + a #11
fechada na integração): interação segura (01/02/04/11), overrides/Walk/stream/
MIDI (03/05/06/13) e semântica (07/08/09/10/12). Gates finais do repo:
`cargo test --workspace` verde (engine 189, protocol 36, cli 35+2, artnet 32,
conformance 10, app 1, viewer 6), UI 198, `tsc -b`/build limpos. Mesmo lote
testado no bundle: o `.app`/`.dmg` abre pelo Finder sem argumentos e conecta o
engine (ver `docs/distribuicao.md`).
