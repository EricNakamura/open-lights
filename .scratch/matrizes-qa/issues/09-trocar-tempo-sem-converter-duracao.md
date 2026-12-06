# 09 · Trocar Tempo (Tempo ⇄ Batidas) não converte a Duração: 1000 ms vira 1 batida

Type: task
Status: resolved
Severity: sugestao
Effort: S

## Relato

O seletor **Tempo** (Tempo/Batidas) grava só `<Tempo>`; o número da **Duração** é
reinterpretado do mesmo jeito. A matriz de 1000 ms muda para "1 batida" — que a
120 BPM vale 500 ms. Ou seja, trocar o modo **dobra a velocidade** sem o operador
pedir, e sem aviso. Vale nos dois editores.

Evidência:

- `ui/src/setup/functions/MatrixGallery.tsx:377-401` — o select de Tempo envia
  `rgbmatrix.set_property {name:"tempo"}`; o campo de Duração não é convertido.
- `ui/src/console/modals/MatrixEditor.tsx:77-94` e `:156-166` — idem.
- `packages/engine/src/edit.rs:2264-2290` — `tempo` só escreve `<Tempo>`; o
  `<Speed Duration>` fica intacto.
- `packages/engine/src/rgbmatrix.rs:357-366` — em Batidas a `duration` é em
  milésimos de batida (`duration × 60000/BPM`); em Tempo é ms.
- Round-trip WS: `set_property tempo=Beats` com `duration=2500` gravou
  `<Tempo>Beats</Tempo>` + `<Speed Duration="2500"/>` (2,5 batidas = 1,25 s a 120).
  O valor não foi convertido.

Reprodução:

1. Matriz de 1000 ms em Tempo, rodando a 120 BPM.
2. Troque para Batidas.
3. A mesma matriz passa a andar em 500 ms (2× mais rápida) sem mexer em nenhum
   número.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**O que funciona bem:** a fórmula de Batidas está certa (`× 60000/BPM`; BPM 0 =
120) e o BPM muda ao vivo; o label "batidas" e o BPM exibido ajudam.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** O operador troca o modo para casar com a música e a
  matriz acelera sozinha; ele corrige a duração, mas o susto é no palco.
- **[SUGESTAO MA3 MODERNIZADA]** Manter a duração **física** ao trocar de unidade
  (o que a MA3 faz com BPM) e deixar o número em batidas refletir a nova unidade.

**Cenário de Teste Prático:**
1. Ajuste a matriz em Tempo até o look casar com o refrão (ex.: 1000 ms).
2. Troque para Batidas para acompanhar o BPM do show.
3. Antes de tocar em mais nada, confira o palco: mudou de velocidade.

## Proposta (menor conserto)

**UI (1 handler nos dois editores):** ao trocar o modo, converter o valor com o
BPM atual, numa conta:

```
Time → Beats : duration = round(ms / (60000 / bpm) * 1000)
Beats → Time : ms = round(duration / 1000 * (60000 / bpm))
```

`bpm` já está no store (`state.bpm || 120`). Mandar `tempo` e `function.set_speed
{duration}` no mesmo gesto (2 comandos, sem transação nova). Alternativa mínima:
um aviso "o número é reinterpretado" ao lado do select, mas converter é o correto.

## Aceite

- [ ] Trocar Tempo→Batidas mantém a duração física (1000 ms @120 → 2000 milésimos
      de batida; o palco não muda de velocidade).
- [ ] Trocar Batidas→Tempo faz o inverso, com BPM 0 caindo em 120.
- [ ] Teste de UI: o clique no select emite `rgbmatrix.set_property` **e**
      `function.set_speed` com o valor convertido.

## Answer

Os dois seletores de Tempo (galeria e modal) convertem a Duração pelo BPM do
store (0 → 120) e mandam 2 comandos no mesmo gesto: `rgbmatrix.set_property
{tempo}` e `function.set_speed {duration}`. Time→Beats: `round(ms × BPM / 60)`;
Beats→Time: `round(duration × 60 / BPM)` (`convertDuration` em
`ui/src/console/matrixPreview.ts`).

Teste em `matrizes-galeria.test.tsx`: 1000 ms @120 → `duration: 2000` e o inverso
volta a 1000, conferindo os dois comandos em cada troca.
