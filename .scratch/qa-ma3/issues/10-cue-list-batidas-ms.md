# 10 · Cue list em Batidas continua rotulado e convertido como ms

Type: task
Status: resolved
Severity: ergonomia
Effort: S

## Relato

O editor do cue list expõe **Tempo = Tempo/Batidas**
(`ui/src/console/modals/ChaserEditor.tsx:198-206`), mas todos os campos de
tempo seguem com sufixo `ms` e valores em milissegundos, sem conversão:

`ui/src/console/modals/ChaserEditor.tsx:154-177`
```tsx
<NumberField label="FadeIn" suffix="ms" value={chaser.fade_in} ... />
<NumberField label="FadeOut" suffix="ms" value={chaser.fade_out} ... />
<NumberField label="Duração" suffix="ms" value={chaser.duration} ... />
```
`ui/src/console/modals/ChaserEditor.tsx:299-327` (passos)
```tsx
<NumberField label={`Hold do passo ${index + 1}`} hideLabel value={step.hold} ... />
```
No engine, em `Tempo::Beats`, o `hold`/`duration` são **milésimos de batida**,
não ms:

`packages/engine/src/chaser.rs:58-71`
```rust
/// `Hold` do `<Step>` (ms no tempo Time; milésimos de batida no Beats).
...
pub duration: u32,
```
`packages/engine/src/chaser.rs:330-350`
```rust
let tempo = self.template.tempo;
...
if tempo == Tempo::Beats && beat {
    step.elapsed_beats += 1000;
}
let over = step.duration != INFINITE_SPEED
    && ((tempo == Tempo::Time && step.elapsed >= step.duration)
        || (tempo == Tempo::Beats && step.elapsed_beats >= step.duration));
```
Ou seja, em Batidas um campo “Duração 2000 ms” vira 2 batidas (a 120 BPM = 1 s),
não 2 s. O mesmo vale para FadeIn/FadeOut/Hold dos passos. O editor de EFX já
faz a conversão certa (`EfxEditor.tsx:333-342`: em Batidas mostra
`duration/1000` batidas e grava `×1000`), então é uma inconsistência entre
editores.

**Cenário real:** o LD monta um cue list de 4 passos a 120 BPM e digita
“Duração 2000 ms” no campo, esperando 2 s por passo. O cue roda a 1 s por
passo (2 batidas) — o dobro da velocidade — e o show inteiro desalinha do
tempo da música.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** A unidade mostrada não é a unidade que o motor
  usa; o cue fica 2× (ou N×) mais rápido sem o operador saber.
- **Sugestão MA3 modernizada:** na MA3 a unidade é explícita (“Beats” no
  campo); seguir o padrão do editor de EFX.

**Cenário de Teste Prático:**
1. Crie um cue list de 2 passos, Tempo = Batidas, BPM 120.
2. Digite Duração 2000 e Hold 1000 em um passo.
3. Meça a passagem dos passos e compare com o esperado em segundos.

## Proposta

**UI-only**, copiando o padrão do `EfxEditor`:

- em `tempo === "Beats"`, mostrar os campos em **batidas** (`value / 1000`,
  `suffix="batidas"`, `step=0.25`) e enviar `Math.round(value * 1000)` no
  `chaser.set_property`/`chaser.set_step`;
- em `Tempo`, manter ms;
- os três campos comuns (FadeIn/FadeOut/Duração) e os três do passo (FadeIn/
  Hold/FadeOut) precisam do mesmo tratamento.

## Aceite

- [ ] Em Batidas, a Duração/Hold mostram “batidas” e o valor em batidas; um
  campo “2 batidas” a 120 BPM leva 1 s.
- [ ] Trocar Tempo preserva o tempo musical (não multiplica/divide sozinho).
- [ ] EM Tempo, os valores e o sufixo `ms` continuam como hoje.
- [ ] Teste: `chaser.set_step` recebe `hold: 2000` para “2 batidas”.

## Answer

UI: em `tempo === "Beats"` o `ChaserEditor` mostra e envia os seis campos em batidas (`value / 1000`, sufixo “batidas”, step 0,25) — FadeIn/FadeOut/Duração comuns e FadeIn/Hold/FadeOut dos passos; em Tempo seguem ms. Trocar o Tempo só muda a unidade exibida, sem converter o valor gravado. Teste verifica `hold: 2000` para “2 batidas”, além dos demais campos.
