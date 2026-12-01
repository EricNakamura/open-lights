# 04 — E4: WebMIDI Learn

Type: task
Status: done

## Relatório — 01/dez/2026

- **`MidiManager`** (`ui/src/console/midi/MidiManager.ts`): `requestMIDIAccess`
  com fallback (`available = false`), escuta de 5 s no Learn, vínculo
  `[channel, type, number] → target`, aplicação e persistência em
  `localStorage` por nome do dispositivo.
- **Alvos**: fader (CC 0–127 → 0–255), flash (Note On/Off), paleta
  (`palette.apply`), função (GO) e Tap Tempo.
- **UI**: menu de contexto do fader (Configurar / MIDI Learn fader / MIDI Learn
  flash / Limpar MIDI) e da paleta (MIDI Learn / Limpar MIDI); itens
  desabilitados quando o WebView não expõe WebMIDI.
- **Arquivos**: `ui/src/console/midi/{MidiManager.ts,MidiManager.test.ts}`,
  `ui/src/console/{ConsoleContext,Shell}.tsx`,
  `ui/src/console/bank/Bank.tsx`, `ui/src/console/pools/Pools.tsx`.
- **Verificação**: `npm --prefix ui test` 143 (4 novos do MIDI).
- **Próximo**: validar no app real com um nanoKONTROL/APC (dois faders ao mesmo
  tempo) e conferir o aviso quando o WebMIDI não existe.
