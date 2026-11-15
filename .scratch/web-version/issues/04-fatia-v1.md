# Fatia v1 e ordem das fases

Type: grilling
Status: resolved
Blocked by: 01, 02, 03

## Question

Com o inventário (ticket 01) na mão: definir o corte **estreito-e-fiel** da fase 1 — o conjunto mínimo de features que torna o Open Lights utilizável nos rigs do Eric (VC, funções necessárias, Art-Net, `.qxw`) — e a ordem das fases seguintes, cada uma com seu gate no harness de conformidade.

## Comments

- **Uso ao vivo (Eric)**: Scene, RGBMatrix (Lua) e Simple Desk; EFX é plano futuro (moving heads), não uso ao vivo hoje.
- **Insumo do corpus (ticket 03)**: nenhum `.qxw` real contém Chaser/CueList nem 2º universo. Assumido (corrigível): um projeto (`Legacy.qxw`) para todos os shows; sem equipamento além do MiniLED por ora; scripts RGB do sistema; o arquivo em dialeto QLC5 segue abrindo (o fork já aceita essas tags).

## Answer

**Corte da v1 = "rodar os cultos" (operar, não programar):**

- **F0 (alicerce)**: engine 50 Hz (tempo/fades/HTP-LTP/GM/blackout) + universos (1–2, out Art-Net broadcast+unicast com autoconfig Easy Art-Net) + patch mínimo (load + edição simples, sobreposição incluída) + `.qxw`/`.qxf` round-trip semântico (R5: não-modelado volta opaco) + harness de conformidade.
- **F1 em modo operação**: Scene (fades do fork: CrossFade/preGMValue, transição global) + VC operável (Frame/SoloFrame, Button, Slider Level/Playback/Submaster/GlobalTransition, SpeedDial com `Factor`, Label, GrandMaster, páginas, atalhos de tecla, estados monitor/flash) + blackout/panic/fade-and-stop-all.
- **RGBMatrix em Lua rodando** (fase contínua 50 Hz + `SpeedMultiplier`) — operação via VC; editor depois.
- **Simple Desk básico** (override por canal) e **Monitor básico** (valores DMX).
- **Tela mínima** do patch de saída Art-Net (escolher plug/linha do universo).

**Fora da v1 (explicitamente)**: editores (Scene/RGBMatrix/EFX), edição de VC, DMX dump, F3 patch completo, EFX (futuro do Eric), Chaser/Cue List/Collection, Show, Script, áudio/vídeo, entradas externas (MIDI/OSC/sACN/dmxusb/etc.), RDM, webaccess, i18n.

**Aceite da v1**: rodar **um culto real** com o `Legacy.qxw`, DMX idêntico ao fork no harness (platôs exatos; rampas na tolerância do contrato do ticket 02), com o fork de banco como fallback.

**Ordem seguinte**: v1.1 = programação (editores de Scene/RGBMatrix, edição de VC, DMX dump, patch completo F3) → v2 = listas e movimento (F2: Chaser/CueList/Collection/Simple Desk completo; F5: EFX + XY Pad) → depois por demanda (F4 completo, F7 Shows, F8 Script/áudio, F9 entradas externas).

**Pendências registradas**: PC Windows do piso de teste (a definir quando a construção começar); `.qxw` de outros locais e scripts `.lua` próprios, se surgirem.
