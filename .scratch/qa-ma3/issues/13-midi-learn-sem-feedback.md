# 13 · MIDI Learn sem estado de escuta e mapa global por dispositivo

Type: task
Status: resolved
Severity: sugestao
Effort: S

## Relato

**a) Ninguém mostra que o Learn está armado.** `MidiManager.learn` abre uma
janela de 5 s e expõe `learning`, mas nenhum componente lê esse getter (grep em
`ui/src/console` só encontra a definição):

`ui/src/console/midi/MidiManager.ts:104-119`
```ts
/// Entra em escuta por 5 s; o próximo CC/Note vira o vínculo do alvo.
learn(target: MidiTarget): boolean {
  if (!this.available) return false;
  this.learnTarget = target;
  ...
  this.learnTimer = setTimeout(() => {
    this.learnTarget = null;
    this.notify();
  }, 5000);
  ...
}
get learning(): MidiTarget | null { return this.learnTarget; }
```
O item de menu “MIDI Learn (fader)…” (`Bank.tsx:261-270`) e “MIDI Learn…” da
paleta (`Pools.tsx:685-695`) fecham o menu e não deixam rastro; o operador não
sabe se deve mexer no controlador agora nem se o tempo expirou. O comentário do
próprio manager diz “a UI mostra o aviso no StatusBar/ErrorToast”
(`MidiManager.ts:5-7`), mas nem o `StatusBar` nem o `ErrorToast` usam `midi`.

**b) O mapa é por dispositivo, não por show.** As bindings vão para
`localStorage` com a chave do **nome do dispositivo**:

`ui/src/console/midi/MidiManager.ts:208-229`
```ts
localStorage.setItem(STORAGE_PREFIX + this.deviceName, JSON.stringify(this.bindings));
...
load(deviceName: string) {
  this.deviceName = deviceName;
  const raw = localStorage.getItem(STORAGE_PREFIX + deviceName);
  this.bindings = raw ? (JSON.parse(raw) as MidiBinding[]) : [];
}
```
Como as bindings guardam `palette_id` e `function_id`, abrir outro show no
mesmo controlador reaplica os IDs antigos: paletas/funções que não existem
naquele show (ou que mudaram de ID) disparam `error` no engine
(“paleta não existe”/“função não existe”) quando o pad é tocado. Nada indica
que o mapa veio do show anterior.

**Cenário real:** o operador faz MIDI Learn de 8 paletas no ensaio, mas o pad
não acende nenhum badge porque ele não sabia que tinha que tocar em 5 s; no
show seguinte, abre outro `.qxw` e os pads disparam erros em vez das cores
novas.

## Parecer

**Veredito de Palco:** Sugestão MA3 Modernizada.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** Learn sem feedback: o operador repete o gesto,
  perde a janela e não sabe por quê.
- **[SUGESTAO MA3 MODERNIZADA]** Mapa de MIDI como parte do show (por
  projeto), como atalhos/`<ConsoleShortcuts>`, com “Learn” mostrando o alvo e
  o tempo restante.

**Cenário de Teste Prático:**
1. Abra “MIDI Learn (fader)…” num fader e observe a tela por 6 s.
2. Toque um CC no controlador: aparece badge? Se demorar >5 s, algo avisa?
3. Troque para outro `.qxw` e toque o mesmo pad.

## Proposta

**UI-only** (a) e **UI-only + persistência** (b):

1. Um banner/badge enquanto `learning` != null (“MIDI Learn: Fader 3 — mova um
   controle (5 s)”) e um toast quando expira; usar `midi.learning` via
   `useSyncExternalStore` (o `version` já notifica).
2. Escopar o mapa por projeto: `openlights.midi.<projeto>.<device>` (ou
   persistir no `.qxw` como os atalhos; fora do v1 se preferir), e ao carregar
   filtrar bindings cujo `function`/`palette` não existe mais no show, avisando.
3. Se WebMIDI não estiver disponível, dizer isso no StatusBar (o comentário já
   promete) em vez de só desabilitar itens de menu.

## Aceite

- [ ] Ao escolher MIDI Learn, a UI mostra alvo e contagem/expiração; ao expirar,
  avisa.
- [ ] Bindings não vazam entre projetos: abrir outro show não dispara IDs
  antigos (ou dispara um aviso claro de “mapa de outro show”).
- [ ] Sem WebMIDI, a UI explica no StatusBar/toast por que o Learn está
  desabilitado.
- [ ] Teste de `MidiManager`: learn com timeout, load/save por projeto,
  binding órfão filtrado.

## Answer

O SHOW mostra `MIDI Learn: <alvo> — mova um controle (N s)` com contagem e um
aviso quando expira (ou cancelar); ao voltar, `learnExpired` vira banner com
**Fechar**. O mapa passou a ser `openlights.midi.<projeto>.<device>`; trocar de
show carrega outro mapa e `reconcile` remove vínculos para funções/paletas
inexistentes com aviso, além do aviso de mapa antigo por dispositivo. Sem
WebMIDI o StatusBar explica (`MIDI INDISPONÍVEL · SEM WEBMIDI NESTE APP`).
Testes do manager cobrem timeout, escopo por projeto, órfãos e mapa legado; o
teste da tela cobre banner/contagem e o aviso do StatusBar.
