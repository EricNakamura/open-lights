# 07 · Efeito inline do drawer aparece “ativo” mas não sai na saída

Type: task
Status: resolved
Severity: ergonomia
Effort: M

## Relato

O drawer do EDIT oferece a seção **+ MOVIMENTO / EFEITO** (Circle, Figure 8,
Tilt Sine, Pan Sweep, Dimmer Sine, Sparkle, Color Pulse) com Size, Speed, Phase,
Direction e “Remover”. A UI trata o efeito como um estado ativo do programmer
(`aria-pressed`, `effect?.kind`, sliders que reenviam quando `effect` existe).

`ui/src/console/drawer/ProgrammerDrawer.tsx:242-251` e `:280-299`
```ts
/// Efeito inline do programmer (E7): gera um EFX junto com a cena no STORE.
const EFFECTS: ... = [
  { kind: "circle", label: "Circle" }, ...
];
...
<button ... aria-pressed={effect?.kind === entry.kind}
  onClick={() => apply(entry.kind)} ...>{entry.label}</button>
```
No engine, o efeito é só **guardado** — nunca consultado no cálculo:

`packages/engine/src/programmer.rs:34-40,108-118`
```rust
pub struct ProgrammerEffect {
    pub kind: String, pub size: f64, pub speed: f64,
    pub phase: f64, pub direction: String,
}
...
pub fn effect(&self) -> Option<&ProgrammerEffect> { self.effect.as_ref() }
pub fn set_effect(&mut self, effect: ProgrammerEffect) { self.effect = Some(effect); }
```
`packages/engine/src/mastertimer.rs:1057-1085` (`programmer_tick`) percorre
apenas `self.programmer.values()`; não há leitura de `programmer.effect()`.
`programmer_set_effect` (`mastertimer.rs:849-851`) só delega para o `set_effect`
e **não** marca `programmer_changed`.

O único consumidor real é o STORE: com `effect`, o host cria um EFX e uma
Collection (`apps/cli/src/lib.rs:2022-2058` e `:2121-2157`). Ou seja: até
gravar, apertar Circle não move nada; mexer em Size/Speed/Phase/Direction não
muda o palco. O operador não vê na tela que o efeito é “intenção de STORE”.

**Cenário real:** no busking, o LD quer um círculo rápido nos movings para o
refrão; clica Circle e sobe o Size. Nada acontece no palco. Ele mexe no Size de
novo, troca para Figure 8 — nada. Só descobre o comportamento quando grava e
dispara a cena, já com o efeito diferente do que achava que estava vendo.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** Controle “ativo” que não produz saída: o operador
  perde tempo tentando ver o movimento ao vivo e pode gravar um efeito
  diferente do que imaginava.
- **[ERGONOMIA / LENTIDAO]** Size/Speed/Phase reenviam comandos que não mudam
  nada até o STORE; a impressão é de travamento.
- **Sugestão MA3 modernizada:** na MA3 o efeito no programmer é uma camada
  viva; se a intenção é só “empacotar no STORE”, a UI deve dizer isso e não
  parecer um efeito rodando.

**Cenário de Teste Prático:**
1. Selecione 4 movings, clique Circle e ajuste Size/Speed.
2. Olhe o palco/Stage View: o movimento aparece?
3. Grave numa célula e dispare: o movimento só aparece agora?

## Proposta

Decidir o contrato e alinhar a UI; duas opções:

- **Engine (intenção “efeito no programmer”):** em `programmer_tick`, aplicar o
  `ProgrammerEffect` aos canais Pan/Tilt (ou RGB) da seleção, como uma camada
  acima do staged, e marcar `programmer_changed` em `programmer_set_effect`.
  Reaproveitar o cálculo de `Efx::point`/`efx_preview` que o editor já usa.
- **UI-only (intenção “só no STORE”):** renomear a seção para “Efeito para
  gravar (STORE)” e **remover** o estado de “ativo”/“Remover” e o ajuste ao
  vivo que não faz nada; mostrar o badge “vai virar EFX na cena ao gravar”.

Menor conserto: a segunda opção (S), porque não promete o que o motor não faz.
Se o painel quiser ser instrumento de busk, a primeira é a correta (M).

## Aceite

- [ ] Clicar Circle/Figure 8/… ou mover Size/Speed/Phase tem efeito imediato no
  palco **ou** a UI deixa explícito, sem estado “ativo”, que o efeito só é
  gravado no STORE (uma das duas, nunca a promessa falsa).
- [ ] O `EffectSection` não mostra `aria-pressed`/“Remover” para um efeito que
  não está aplicado.
- [ ] Teste: aplicar efeito e verificar o canal Pan/Tilt na saída (engine) ou
  que não há controle de “ativo” (UI-only).

## Answer

Opção engine: o `ProgrammerEffect` agora vale na saída. `ProgrammerEffect::to_efx` monta o EFX efêmero com as mesmas escalas do STORE e `MasterTimer::programmer_tick` aplica um ponto de `Efx::point` por tick nas fixtures da seleção (Pan/Tilt; RGB quando o aparelho não tem posição; Dimmer nos efeitos de dimmer). `programmer_set_effect` marca `programmer_changed`. Teste de engine em `mastertimer.rs` verifica o canal RGB mudando na saída a cada tick.
