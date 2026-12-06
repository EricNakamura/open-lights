# 04 — EFX em painel: nomes, unidades e membros editáveis

Type: task
Status: resolved
Blocked by: —

## Relato (QA do Eric, 01/dez/2026)

`ui/src/console/modals/EfxEditor.tsx`:

- **[ERGONOMIA]** É um modal centralizado que cobre grade e palco: edita-se
  movimento sem ver o movimento.
- **[ERGONOMIA]** A lista de membros fala em IDs (`fixt 3 · head 0 · Circle …`)
  — o operador conhece "Moving Piso 2".
- **[ERGONOMIA]** Direção/offset por membro são read-only, e são exatamente o
  que se ajusta no show.
- **[ERGONOMIA]** Width/Height em DMX 0–127, enquanto o drawer do programmer
  fala em graus/%; "adicionar fixture" exige select + head + botão.
- **[COPY]** Rótulos em inglês ("Width", "Start offset", "Run order") misturados
  com pt-BR — viola a regra de copy da skill `console-ui`.
- **[SUGESTÃO]** Sem desenho da trajetória: "Circle" e "Lissajous" não dizem nada.

## Proposta

Painel lateral (380–420 px, altura cheia), montado pelo SHOW e pelo SETUP ›
Funções, com o palco/grade visíveis:

1. Cabeçalho: nome, **Rodar/Parar** (`function.set_status`), tempo (BPM/Batidas).
2. **Trajetória 2D** dos membros (precisa de `query.efx_preview` → `efx.trail`;
   sem ele, só bolinhas por fase — não inventar desenho).
3. **Tamanho/Altura em %**, rotação/offset em graus, conversão na UI.
4. **Membros**: nome da fixture, head, direção e offset **editáveis inline**
   (`efx.set_member`), remover; **"Adicionar seleção do programmer"** em um
   clique (`efx.add_selection`) + seletor como alternativa.
5. Copy em pt-BR; `efx.create` já abre com a seleção quando existir.

## Protocolo

`efx.add_selection {id}` (host expande seleção × heads), `efx.set_member
{id, fixture, head, direction, start_offset}` e, opcional,
`query.efx_preview` → `efx.trail`. Atualizar `packages/protocol/README.md`.

## Aceite

- Ajustar o offset de um membro e ver a mudança no palco com o painel aberto.
- Nenhum "fixt N" na tela.

## Fora

- Width/Height por membro (só global), editor de EFX no `.qxw` além do que já
  persiste.

## Answer

Implementado em 01/dez/2026.

- **Painel lateral** (`ui/src/console/modals/EfxEditor.tsx` reescrito): `aside`
  de 400 px, altura cheia, montado pelo SHOW (ao lado da grade) e pelo SETUP ›
  Funções (a grade continua visível). Cabeçalho com nome editável
  (`function.rename`), tempo (Tempo/Batidas) e **Rodar/Parar**
  (`function.set_status`).
- **Trajetória 2D**: `query.efx_preview` → `efx.trail` (um ciclo de 64 pontos
  por membro, calculado no dispatch com `Efx::point`); o painel desenha as
  polilinhas com escala uniforme e legenda por aparelho. Sem o evento, mostra
  "lendo a trajetória…" — nada de curva inventada.
- **Unidades**: Largura/Altura em % (0–127 no `.qxw`), Offset X/Y em % (0–255),
  rotação/offset inicial em graus e fase da Lissajous em graus (radianos no
  arquivo). Conversão na UI.
- **Membros**: nome do aparelho (+ `H2` quando head > 0), direção e offset
  editáveis inline (`efx.set_member`), remover; **+ Seleção** adiciona a seleção
  do programmer de uma vez (`efx.add_selection`, o host expande fixture × heads)
  e o seletor aparelho/grupo continua como alternativa. `efx.create` já puxa a
  seleção quando existe.
- **Copy pt-BR**: Ordem de execução (Repetir/Vai-e-volta/Uma vez), Propagação
  (Paralela/Serial/Assimétrica), Direção (Frente/Trás), Entrada/Saída.

Protocolo: `efx.add_selection`, `efx.set_member`, `query.efx_preview` →
`efx.trail` (README atualizado; o teste do README cobre).

Testes: Rust workspace verde (engine 186, protocol 31 + 4 de socket fora do
sandbox, cli 31, artnet 29, conformance 10); UI 157; tsc/build limpos.
