# 08 · Speed Master promete EFX/Chaser/RGBMatrix e não mexe nos cue lists

Type: task
Status: resolved
Severity: ergonomia
Effort: M

## Relato

O `FaderConfigModal` descreve o Speed Master como global para os três tipos:

`ui/src/console/bank/FaderConfigModal.tsx:36-40`
```ts
{
  value: "speed_master",
  label: "Speed Master",
  hint: "Escala a velocidade de todos os EFX/Chaser/RGBMatrix (50% = 1×, 0% = freeze).",
},
```
No tick, o master só é aplicado a `RunningFunction::Efx` e
`RunningFunction::RgbMatrix`; qualquer outro tipo cai em `_ => {}`:

`packages/engine/src/mastertimer.rs:1753-1775`
```rust
// Speed/Size Masters (E3): aplicados aos geradores dinâmicos.
match &mut entry.function {
    RunningFunction::Efx(run) => {
        run.set_speed_multiplier(speed_master);
        run.set_size_multiplier(size_master);
    }
    RunningFunction::RgbMatrix(matrix) => {
        let base = matrix_defs.get(&id).map(|t| t.speed_multiplier).unwrap_or(1.0);
        matrix.speed_multiplier = base * speed_master;
        matrix.paused = speed_master <= 0.0;
    }
    _ => {}
}
```
O `Chaser` não tem `set_speed_multiplier` nem equivalente
(`grep` em `packages/engine/src/chaser.rs` por `speed_master`/`speed_multiplier`
não retorna nada); o runner usa os tempos do template
(`chaser.rs:330-350`). O Speed Master “0% = freeze” de um cue list, que é o
gesto clássico de busk, não existe.

O mesmo já acontece com o fader de modo `Velocidade` (por função): o contrato
diz “cena/matriz” (`README.md:149`), então ali é coerente; o problema é o
**master global** e o hint.

**Cenário real:** o show tem uma cue list de strobo/variação rodando. No
refrão o operador desce o Speed Master para segurar a sequência e depois sobe
no drop. As cenas/efeitos desaceleram, mas a cue list continua no mesmo tempo —
o gesto não tem o efeito esperado e o palco mistura ritmos.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** O master de velocidade mais importante do busk
  (cue list) não responde; o operador tenta “segurar” e não segura.
- **[SUGESTAO MA3 MODERNIZADA]** Speed Master na MA3 é um master de rate para
  todos os executores temporizados; a implementação deveria cobrir Chaser.

**Cenário de Teste Prático:**
1. Suba um Speed Master a 50% (1×).
2. Rode um EFX Circle, uma RGBMatrix e um cue list de 4 passos.
3. Desça o Speed Master a 25% e a 0%; confira qual dos três muda/para.

## Proposta

**Engine + UI.** Duas opções:

- **Engine (correto):** aplicar o `speed_master` ao `Chaser` no mesmo ponto:
  escalar `fade_in/hold/fade_out`/`duration` efetivos do runner por
  `speed_master` (e `0` = pausar, como a matriz). O `Chaser` já calcula
  duração efetiva por `tempo` (`Time`/`Beats`), então o fator entra na mesma
  conta.
- **UI-only (menor):** tirar “Chaser” do hint e declarar a limitação no
  tooltip, deixando claro que o master global cobre EFX/matriz.

Se o produto quer busk de cue list (e o #05 aponta para isso), a opção engine é
a que fecha o recurso.

## Aceite

- [ ] Com Speed Master a 0%, cue list, EFX e matriz param; a 50%, rodam a 1×;
  a 100%, aceleram — ou o hint não promete cue list.
- [ ] Teste de engine: chaser com 4 passos e Speed Master 0.5/0/1 tem durações
  proporcionais; `beats` e `time` cobertos.

## Answer

Opção engine: `ChaserRun::set_speed_multiplier` recebe o `speed_master` global no mesmo ponto dos EFX/matriz. O relógio do passo (ms no Tempo, milésimos de batida no Beats) anda `× master` e os FadeIn/FadeOut efetivos são divididos pelo master; 0 congela o passo atual. O hint do `FaderConfigModal` passa a ser verdadeiro. Teste cobre 0,5×/1×/2× e 0 nos dois tempos.
