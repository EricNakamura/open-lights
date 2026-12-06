# Módulo Art-Net nativo do engine Rust — especificação

> Ticket: insumo de [05-arquitetura-engine-rust](../issues/05-arquitetura-engine-rust.md) · Data: 2026-11-15 · Status: resolved
>
> **Fontes primárias**: fork `/Users/ericbafa/www/qlcplus-LEGACY` em modo somente-leitura (`plugins/artnet/src/*`, `engine/src/{universe,outputpatch,inputoutputmap}.cpp`, `plugins/interfaces/qlcioplugin.{h,cpp}`); hub Rust `/Users/ericbafa/www/easy-artnet-interface` (`hub/`, `firmware/`, `README.md`, `LICENSE`); especificação **Art-Net 4 Protocol Release V1.4** (rev. doc. 1.4dd, 22/01/2017, Artistic Licence); crates.io (API) para os crates candidatos; e os artefatos internos do esforço (tickets 01–04, `research/02-poc`).
>
> **Método**: leitura de código nos dois repos (nenhuma escrita), confronto com a spec Art-Net 4 e com o que o oráculo (ticket 02) já mediu. O PDF da spec não é legível nesta sessão (PDF não suportado pelo fetcher) — os pontos de spec citados foram confirmados por busca com trechos do documento oficial, e os pontos de comportamento pela linha de código do fork.
>
> **Escopo desta nota**: é o insumo do item "pipeline de saída/universos, interface de plugin de I/O (Art-Net primeiro)" do ticket 05. Não desenha o engine inteiro nem a UI.

---

## Gist

1. **Subconjunto do v1**: ArtDmx (0x5000, envio) + ArtPoll (0x2000, envio) + ArtPollReply (0x2100, parse e resposta). ArtSync, ArtNzs, ArtAddress/ArtIpProg/ArtTod*/ArtRdm e sACN ficam fora — o fork não os emite e o firmware do nó no escopo ignora tudo que não seja Poll/Dmx (`firmware/esp32_w5500_sem_int.ino:288-303`).
2. **O envelope de envio é do fork, ao byte**: cabeçalho `"Art-Net\0"`, OpCode little-endian, `ProtVer = 0x00 0x0E`, `Physical = 0`, `SubUni/Net` = byte baixo/alto do universo Art-Net, `Length` **big-endian e sempre par**, `Sequence` 1→255 com wrap para 1 (`artnetpacketizer.cpp:138-159`).
3. **Três modos de transmissão com semânticas diferentes** e todos com efeito no fio: `Standard` (default; só envia quando o universo mudou **+ refresh a cada 2 s**), `Full` (todo frame, 512 bytes), `Partial` (todo frame, só os canais usados) — `artnetcontroller.cpp:27-28`, `:305-383`. O oráculo usa `Full` (ticket 02 §5.1).
4. **Taxa**: no máximo **1 ArtDmx por universo por frame** (≈50/s) + 1 refresh por universo a cada 2 s + 1 ArtPoll por linha a cada 3 s. Nada no desenho precisa de mais que isso.
5. **Autoconfiguração Easy ArtNet** (fork): nó identificado por `oem == 0xFFFE` **ou** shortName contendo `"EasyArtNet"`; exige **mesma sub-rede** da linha; aplica o IP do nó a **todos os universos de saída daquela linha**; **nunca** sobrescreve IP definido pelo usuário; **não persiste** o IP descoberto no `.qxw`; ligado por padrão (`ArtNetPlugin/autoconf`).
6. **Dois buracos conhecidos** nessa regra (herdados do fork, valem decisão no ticket 05): com 2+ nós Easy ArtNet na sub-rede, o caminho automático aponta **todos** os universos da linha para o **primeiro nó descoberto** (o `universe` anunciado no PollReply é lido pelo parser e nunca usado — `artnetpacketizer.cpp:257-260`); e um nó que já estava na lista antes de o autoconf ser ligado não gera novo sinal (`artnetcontroller.cpp:447-451`).
7. **Seleção de linha**: `Name` = IP da interface, `Line` = índice na lista ordenada **lexicalmente** de todos os IPv4 (loopback incluído) — `artnetplugin.cpp:26-79`. O fork já resolve por UID → `Name` → `Line` (`inputoutputmap.cpp:506-518`); UID do Art-Net é vazio. Basta replicar + avisar quando a resolução cair no índice.
8. **Reuso do hub**: **não** — o hub não fala Art-Net (nenhuma menção a 6454/ArtPoll/ArtDmx no código), ele descobre o *painel HTTP* da placa por mDNS/beacon/scan e é **GPL-3.0-or-later** (`hub/Cargo.toml:6`), incompatível com o Apache-2.0 do Open Lights para copiar código. Só conhecimento (o que o firmware anuncia) é reaproveitável.
9. **Crates**: `artnet_protocol` (MIT, mantido, 0.4.4 de out/2025) é o único maduro e cobre ArtDmx + Poll + PollReply, mas **não** reproduz as quirks que o harness compara (payload de 512 no modo Standard/Full, `Sequence` 1..255, payload de 2 bytes vazio no `Partial`, ArtSync não implementado). **Recomendação: implementar direto** (~250–350 linhas) e, se quiser barato, usar o crate só como *dev-dependency* em teste diferencial.

---

## 1. Subconjunto de protocolo

| Pacote | OpCode | v1? | Por quê |
|---|---|---|---|
| **ArtDmx** (`OpOutput`) | `0x5000` | **Sim, envio** | é a saída DMX real; o fork monta um pacote por frame de universo (`artnetcontroller.cpp:335-383`) |
| **ArtPoll** | `0x2000` | **Sim, envio** | descoberta de nós; disparado ao abrir a primeira saída e a cada 3 s (`artnetcontroller.cpp:128-147,596-635`) |
| **ArtPollReply** | `0x2100` | **Sim, parse + resposta** | é dele que saem a lista de nós da UI e o gatilho do autoconf (`:434-455`); o fork também **responde** a ArtPoll recebido (`:457-477`) |
| ArtSync | `0x5200` | **Não** | ver abaixo |
| ArtNzs / ArtVlc | `0x5100` | Não | start code ≠ 0; fora do domínio (DMX puro) |
| ArtAddress / ArtIpProg | `0x6000`/`0xF800` | Não | reconfiguração remota de nó; o fork não implementa (nem o firmware) |
| ArtTod* / ArtRdm | `0x8000`–`0x8400` | Não | RDM está fora do escopo do v1 (ticket 04); o parâmetro `sendRDMCommand` do fork não será portado |
| ArtTimeCode / ArtCommand / etc. | – | Não | nunca usados pelo fork |
| sACN (E1.31) | – | **Não** | protocolo diferente, plugin separado no fork (`plugins/E1.31`), nenhum nó sACN nos rigs do escopo e o oráculo só captura Art-Net (ADR-0003: saída v1 = só Art-Net, ≤2 universos). Entra, se um dia entrar, como **outro driver de saída** na mesma abstração — nunca dentro do módulo Art-Net |

### Por que ArtSync não entra no v1 (registro)

- A spec descreve ArtSync como "force synchronous transfer of ArtDmx packets to a node's output", para aplicações de *video/media-wall*, onde o nó **bufferiza** ArtDmx e só o entrega na chegada do ArtSync, com timeout de 4 s para voltar ao modo não sincronizado (Art-Net 4, §ArtSync).
- **O fork não emite ArtSync em nenhum caminho** (não há `0x5200` no plugin) ⇒ não é requisito de paridade nem algo que o oráculo mediria.
- **O nó no escopo o ignora**: o firmware só trata `0x2000` e `0x5000` e descarta qualquer outro OpCode (`esp32_w5500_sem_int.ino:288-297`); um ArtSync extra no fio não teria efeito prático.
- Com ≤2 universos num único nó por universo, não existe o problema que o ArtSync resolve (vários ports/nós trocando de frame em momentos diferentes).
- Caminho de upgrade (se um dia houver rig com muitos universos e *tearing* visível): é **aditivo** — um pacote a mais depois do conjunto de ArtDmx do frame; nada no desenho atual impede.

---

## 2. Envio

### 2.1 Contrato com o engine (uma chamada por frame de universo)

O que o módulo Art-Net recebe, por frame, por universo patcheado (espelha `QLCIOPlugin::writeUniverse` / `Universe::processFaders`, `universe.cpp:356-361,722-738`):

```
write_universe(universo_qxw: u32, dados: &[u8] /* pós-GM, 0..usedChannels */, data_changed: bool)
```

- **`dados` = valores pós-GM** (grand master, blackout e pause já aplicados) — é o que sai no fio e o único jeito de casar com um nó real (ticket 02 §8.5).
- **`dados.len() = usedChannels`** do universo, não 512: o fork fatia o buffer em `m_usedChannels` (`universe.cpp:357`), que cresce com o maior canal já escrito (`:132-134`, `:846-849`). Em `Full`/`Standard` o plugin **completa com zeros até 512**; em `Partial` usa o tamanho recebido (`artnetcontroller.cpp:359-370`).
- **`data_changed`** = o universo mudou desde o dump anterior, comparando `m_lastPostGMValues` × `m_postGMValues` **só até `usedChannels`** (`universe.cpp:142-149`). O módulo Rust não pode inventar outra definição: é ela que decide o envio em `Standard` (e portanto o que o oráculo vê).
- **Timers dirigidos pelo contador de frames** (recomendação, ver 2.3): o módulo recebe um `frame_index` do engine (ou mantém o próprio contador incrementado a cada chamada) para refresh e poll.

Proposta de contrato mínimo (a forma exata é do ticket 05):

```rust
trait OutputDriver {
    fn write_universe(&mut self, universe: u32, data: &[u8], changed: bool);
    fn tick(&mut self); // recebe/drena o socket e aplica refresh/poll por contador de frames
}
```

Dois pontos de desenho:
- **Um driver por linha** (interface), como o `ArtNetController` do fork: socket por linha, contadores de sequência por (linha, universo Art-Net), lista de nós por linha (`artnetplugin.cpp:181-236`).
- **Um universo pode ter 0..n patches de saída** no `.qxw`; o fork mantém `m_outputPatchList` e faz `dump` em cada um (`universe.cpp:727-736`). Modelar como lista desde já, mesmo que a UI do v1 ofereça um só.
- **Threading**: recomendo **single-threaded**, com o socket não-bloqueante drenado no início de cada tick. O fork tem uma thread por universo e o recebimento chega por `QueuedConnection` — daí a coalescência e o jitter documentados no ticket 02 (§4.2). Um `recv_from` não-bloqueante por tick custa microssegundos e elimina locks. (Se o engine for multithread, o socket vira da thread dona da linha — decisão do ticket 05.)

### 2.2 Modos de transmissão (defaults do fork, todos no fio)

| Modo | Quando envia | Payload do ArtDmx | Refresh |
|---|---|---|---|
| `Standard` (**default**, ausente no `.qxw`) | só se `data_changed` | 512 bytes (zeros além de `usedChannels`) | a cada ~2 s, mesmo sem mudança |
| `Full` | todo frame de universo | 512 bytes | não precisa (já envia sempre) |
| `Partial` | todo frame de universo | `usedChannels` bytes, arredondado para par (2 bytes zeros se vazio) | não precisa |

Fontes: `artnetcontroller.cpp:254-290` (modos/strings), `:305-333` (refresh), `:335-383` (decisão), `artnetpacketizer.cpp:148-153` (padding de comprimento).

Quirks do fork que **não** vale copiar (documentar como desvio deliberado):
- o timer de refresh só começa se o **primeiro** universo de saída adicionado àquele controlador estiver em `Standard` — um universo `Standard` adicionado depois nunca é refrescado (`:139-145`);
- o timer de refresh (QTimer de 2 s) roda fora do relógio de frames; no Rust, derivar de 100 frames a 50 Hz dá o mesmo efeito no fio com determinismo (ver 2.3);
- o timer de envio nunca é parado ao remover universos (só o de poll é, `:158-164`).

### 2.3 Refresh e poll: 2 s e 3 s derivados do contador de frames

| Evento | Fork | Módulo Rust |
|---|---|---|
| Refresh dos universos `Standard` | `SEND_INTERVAL_MS = 2000`, QTimer (`:28`, `:139-145`, `:305-333`) | a cada **100 frames** (2 s a 50 Hz), por universo `Standard`: reenvia o último payload de 512 |
| ArtPoll | `POLL_INTERVAL_MS = 3000`, QTimer + um envio imediato ao abrir a primeira saída (`:27`, `:128-138`, `:596-635`) | a cada **150 frames** + imediato ao abrir a linha; destino = endereço de broadcast da linha |
| ArtPollReply (resposta) | a cada ArtPoll recebido, um reply **por universo registrado** no controlador (`:457-477`) | idem (nos universos do módulo); é barato e evita "sumir" do resto da rede |
| Orçamento total | – | ≤50 pacotes/s por universo + ~1,5 pacotes/s por linha. Irrelevante para a rede do rig |

O refresh de 2 s **não muda nenhum valor DMX** (reenvia o mesmo payload) — por isso derivá-lo do contador de frames não afeta a paridade medida e ganha determinismo no harness.

### 2.4 Bytes do ArtDmx (o que o harness compara)

Layout exato escrito pelo fork (`artnetpacketizer.cpp:26-46`, `:138-159`):

| Offset | Campo | Valor |
|---|---|---|
| 0-7 | ID | `"Art-Net\0"` |
| 8-9 | OpCode | `0x5000`, **byte baixo primeiro** (`0x00 0x50`) |
| 10-11 | ProtVer | `0x00 0x0E` (14) |
| 12 | Sequence | por universo Art-Net; começa em 1, incrementa por pacote enviado, wrap `0xff → 0x01`. Quirk do fork: o contador só é pré-iniciado em 1 para os universos Art-Net 0–3; para universos ≥ 4 o primeiro pacote sai com `Sequence = 0` (default do `QHash<uchar>`) |
| 13 | Physical | `0` |
| 14 | SubUni | `universo & 0xFF` (sub-nibble + uni-nibble do port-address) |
| 15 | Net | `universo >> 8` |
| 16-17 | Length | **big-endian**, valor par: 512 (`Full`/`Standard`), `usedChannels` (`Partial`) |
| 18..N | Data | payload, com 1 byte zero de padding se ímpar |

O `port-address` de 15 bits é escrito direto (`SubUni = low byte`, `Net = high byte`), que é a decomposição correta do campo em NetSwitch/SubSwitch/porta da spec.

### 2.5 Erros e bordas

- **Bind falha**: o fork avisa e **continua enviando** (`artnetplugin.cpp:486-494` — o socket sem bind usa porta efêmera e o `writeDatagram` funciona). O Rust deve fazer o mesmo: falha de bind no 6454 (ex.: outro programa, ou o listener do harness com semântica diferente no Windows) **não derruba a saída**.
- **IP inválido no parâmetro**: mantém o destino atual + aviso (`artnetcontroller.cpp:211-216`).
- **IP parcial legado** (`"0.10"` → completa com o prefixo da interface, `:192-209`): comportamento de compatibilidade com `.qxw` antigos; o corpus atual não exercita, mas é ~10 linhas — portar (barato, evita surpresa com arquivo antigo).
- **Blackout / universo em pause**: não são do módulo — os valores chegam já zerados/congelados (`outputpatch.cpp:208-224` repete o buffer quando `paused`).
- **Multicast**: não existe para ArtDmx; fora.
- **Falha de envio no socket**: logar e seguir; nunca bloquear nem repetir no mesmo frame (o fork só registra `errno`/`errorString`: `artnetcontroller.cpp:373-378`).

### 2.6 O que o oráculo mede (ticket 02) e o que o módulo precisa garantir

O harness compara **payload DMX por frame de universo**, capturado por UDP (`127.0.0.1:6454`, `outputIP` + `transmitMode=Full` no `.qxw` derivado) e usa o **índice de frame** como eixo de tempo. Para o lado Rust entrar no mesmo diff, o módulo precisa garantir:

1. **Pacote idêntico ao do fork** para o mesmo estado: cabeçalho, ProtVer 14, `Physical=0`, port-address, `Length` par, e **payload de 512 bytes** nos modos `Full`/`Standard` (zeros depois de `usedChannels`). Enviar payload "enxuto" em modo `Full` quebra a comparação byte a byte.
2. **`Sequence` por universo Art-Net** com a mesma progressão (1..255 → 1). Em `Full` é 1 pacote por frame ⇒ o harness consegue alinhar frames e detectar perda (wrap resolvido por timestamp, ticket 02 §3). Em `Standard`/`Partial` o `Sequence` **não** é índice de frame (só incrementa em pacote enviado) — o harness não pode tratar gap como frame perdido fora do modo `Full`; o ideal é o módulo Rust também exportar o **próprio índice de frame** (sink interno, ticket 02 §5.4-2).
3. **Mesma noção de "mudou"**: `data_changed` do universo do fork (2.1). Sem isso, um cenário `Standard` divergiria por envio a mais/a menos (o diff de valores seguia igual, mas a contagem de pacotes não).
4. **Determinismo dos timers**: refresh/poll pelo contador de frames (2.3), não por timer do SO.
5. **Nada de pacote surpresa**: em `Full`, exatamente 1 ArtDmx por universo por frame, nem a mais (poll/pollreply têm OpCode próprio e o filtro do `capture.py` já os ignora).
6. **Leitura das mesmas chaves de patch do `.qxw`**: `outputIP`, `outputUni`, `transmitMode` (nomes literais, `artnetplugin.h:46-49`), com os mesmos defaults (2.7) — é o que faz o `.qxw` derivado do harness funcionar nos dois engines.
7. **Rodar headless sem privilégio**: bind em 6454 pode falhar (ok), mas o envio tem de funcionar.
8. **Melhoria sugerida ao harness (ticket 02)**: hoje o `capture.py` grava `idx,host_ns,universe,seq,len,data_hex` — sem os bytes do cabeçalho. Gravar também o **datagrama cru** dá um *golden test* de codec de graça para o módulo Rust (comparar pacote a pacote).

### 2.7 Parâmetros de patch (formato e default)

O `.qxw` guarda, por `<Output>`: `Plugin`, `Name` (IP da linha), `UID` (**vazio** para Art-Net), `Line` (índice) e `<PluginParameters>` com os pares abaixo (`universe.cpp:1308-1350`; valores do fork em `artnetplugin.cpp:341-386`):

| Parâmetro | Significado | Default → não é gravado quando |
|---|---|---|
| `outputIP` | destino unicast; ausente = broadcast da interface | vazio, ou igual ao endereço de broadcast da linha (`:183-187`, `:222`) |
| `outputUni` | universo Art-Net do pacote | igual ao índice do universo do `.qxw` (`:249-251`) |
| `transmitMode` | `Standard`/`Full`/`Partial` (texto) | `Standard` (`:260-262`, `:282-290`) |
| `inputUni` | universo Art-Net de entrada | fora do v1 (sem entradas) |
| `UniverseChannels` | **cache** do total de canais do universo: cresce com o maior canal já escrito e é publicado ao plugin no próximo dump (`universe.cpp:729-730`), passando a aparecer no `<PluginParameters>` no save seguinte (`savePluginParametersXML`, `:1334-1351`) | cache; pode aparecer/desaparecer entre saves (ticket 03 §4.3). Pertence à camada patch/universo, não ao módulo |

Notas de fidelidade: o parâmetro é "do plugin" (o mapa `m_universesMap[...].outputParameters`, `qlcioplugin.cpp:135-179`) e é ele que o `Universe` persiste — o desenho Rust deve repetir essa propriedade (o módulo **é dono** dos seus parâmetros; a camada de patch só grava o que o módulo reportar como não-default).

---

## 3. Autoconfiguração Easy ArtNet

### 3.1 As regras exatas (fork)

| # | Regra | Fonte |
|---|---|---|
| 1 | Recurso **ligado por padrão**; persistido em `QSettings` `ArtNetPlugin/autoconf`; se ausente → `true` | `artnetplugin.cpp:44-48`, `artnetplugin.h:35-37` |
| 2 | O gatilho é um **ArtPollReply de um IP nunca visto** naquela linha (`m_nodesList` por IP): guarda o nó e emite `nodeDiscovered(line, ip, oem, shortName)` | `artnetcontroller.cpp:447-451` |
| 3 | Identificação do nó: `oem == 0xFFFE` **ou** shortName contendo `"EasyArtNet"` (case-sensitive) | `artnetpacketizer.h:70-74,91-96` |
| 4 | Exige **mesma sub-rede** da linha: `ip do nó.isInSubnet(ip da interface, prefixlen)` | `artnetplugin.cpp:427-435` |
| 5 | Aplica o IP do nó a **cada universo de saída** daquela linha (não só o que casar com o universo anunciado) | `artnetplugin.cpp:437-451` |
| 6 | **Nunca sobrescreve** um `outputIP` já definido pelo usuário naquele universo (`getParameters(...).contains(ARTNET_OUTPUTIP)`) | `artnetplugin.cpp:443-446` |
| 7 | O IP descoberto **não é persistido**: `applyDiscoveredIP` escreve direto no destino do runtime, sem `setParameter` ⇒ não aparece `<PluginParameters>` no `.qxw` | `artnetcontroller.cpp:225-241` vs `artnetplugin.cpp:382-385` |
| 8 | ArtPoll é enviado ao **broadcast da interface** (o mesmo destino do DMX), e imediatamente ao abrir a primeira saída; loopback (127.0.0.1) vira destino direto 127.0.0.1 e MAC fictícia `11:22:33:44:55:66` | `artnetcontroller.cpp:50-59`, `:596-635` |
| 9 | O parse do PollReply é tolerante: exige ≥191 bytes, short name em `[26..44)` com `\0 → espaço`, `oem` em `[20,21]`, `NumPorts` em `[172,173]`, `PortTypes[0]` em `[174]`, `SwIn[0]` em `[186]`, `SwOut[0]` em `[190]`, `universe = (NetSwitch<<8) + (SubSwitch<<4) + porta` | `artnetpacketizer.cpp:230-270` |
| 10 | **`universe` e `bindIndex` são parseados e ignorados** pela autoconfiguração (o sinal só leva linha, IP, OEM e shortName) | `artnetpacketizer.cpp:255-260`, `artnetcontroller.cpp:450` |

### 3.2 Botão manual do diálogo (o que é diferente)

- "Auto-configure now": procura o **primeiro** nó Easy ArtNet em **qualquer** controlador e joga esse IP em **todas** as linhas de saída de **todos** os universos do diálogo; se não achou, dispara um poll e tenta de novo uma vez depois de 1500 ms (`configureartnet.cpp:292-378`).
- Nesse caminho o valor vai para o campo de IP do diálogo e só entra no engine no `accept()` — ou seja, **é persistido** no `.qxw`, ao contrário do caminho automático (regra 7).
- Nó já conhecido (na lista antes do autoconf ligar) não gera sinal até um restart; o botão manual é o contorno (regra 2).

### 3.3 Mapeamento para o app Rust (equivalentes de QSettings)

Chaves do fork que tocam o módulo, com defaults e o equivalente proposto (um arquivo de config única do app, JSON/TOML, no diretório de config do usuário):

| Chave QSettings (fork) | Default | Equivalente no app Rust | Réplica? |
|---|---|---|---|
| `ArtNetPlugin/autoconf` | `true` | `artnet.autoconf` | **sim** (default `true`) |
| `ArtNetPlugin/ifacewait` | `0` (segundos) | `artnet.iface_wait_s` | sim (§4, último item) |
| `configureartnet/geometry` | – | não se aplica (UI web) | não |
| `mastertimer/frequency` | 50 | `engine.tick_hz` | sim (afeta o `FrameCount` do refresh/poll — 2.3) |
| `outputmap/universeN/plugin`, `/output`, `inputmap/...` | vazio | **recomendo não implementar** | não (ver abaixo) |

O `outputmap/*` é um "patch default" que o app grava ao patchear no I/O manager (`inputoutputmanager.cpp:334,422`) e **reinjeta em todo universo sem patch no startup** (`inputoutputmap.cpp:1230-1293`, chamado em `ui/src/app.cpp:524`). É uma armadilha para o harness (o ticket 02 §4.4 teve de neutralizá-la com `<Output Plugin="None"/>` em todo universo) e não é o fluxo real do Eric (o `Legacy.qxw` tem `<Output Plugin="ArtNet" Name="192.168.0.101" Line="2">` explícito). Manter o comportamento do arquivo como única fonte e um botão explícito de patch na UI é mais previsível.

### 3.4 Recomendações para o módulo Rust (decidir no ticket 05)

1. **Casar o universo anunciado** antes de aplicar o IP: usar `NetSwitch/SubSwitch/SwOut[0]` do PollReply e aplicar o IP ao universo de saída cujo `outputUni` casa; só cair no comportamento "aplica em todos" (regra 5) se o `outputUni` de nenhum universo casar. Custa ~15 linhas, usa um campo que o fork já parseia e evita o pior caso (2 nós na mesma sub-rede: o segundo universo ficaria apontado para o nó errado e sem saída). **Desvio consciente do fork** — vale pergunta ao Eric (fim do documento).
2. **Regra 6 (não sobrescrever IP do usuário) é intocável** e o IP descoberto continua **não persistido** (regra 7) — autoconfig é comportamento de campo, não estado do projeto.
3. **Expor a lista de nós** (IP, short/long name, universos anunciados, OEM) para a tela de patch — o fork mostra isso no diálogo do plugin (`configureartnet.cpp:83-113`); no v1 o "Nodes discovered" pode ser só informativo.
4. **Manter o poll imediato ao abrir a linha** (regra 8) e o poll de 3 s; sem poll não há descoberta nem autoconfig.
5. **Avisar** (log/UI) quando a autoconfig aplica um IP, e quando um nó aparece mas é descartado por sub-rede — o fork só faz `qDebug` (`artnetplugin.cpp:431-434`), o que é invisível em produção.

---

## 4. Seleção de interface (`Name` = IP, fallback `Line`)

**O que o fork faz**

1. Lista de linhas = **todos os endereços IPv4 de todas as interfaces** (loopback e link-local inclusive), sem duplicatas, ordenados por **comparação lexical** do texto do IP (`artnetplugin.cpp:26-29,50-79`). Consequências: `Line` é um índice posicional dessa lista, e a ordem é textual (`"127.0.0.1" < "192.168.0.101"`, `"100.x" < "11.x"`).
2. `outputs()` devolve esses IPs; o `Name` gravado no `.qxw` é o **IP atual daquela posição** (`inputoutputmap.cpp`/`outputpatch.cpp:122-133`), não um snapshot.
3. Na carga do projeto, a resolução é **UID → nome → índice**: UID vazio (Art-Net nunca define) ⇒ tenta `outputs().indexOf(Name)`; se não achar, **fica com o `Line` do arquivo** (`inputoutputmap.cpp:502-522`). O fork **não avisa** quando cai no índice.
4. `ArtNetPlugin/ifacewait` (default 0) faz o `requestLine` re-escanear as interfaces por até N segundos ao abrir uma linha que ainda não existe (`artnetplugin.cpp:109-126`) — útil quando o adaptador de rede sobe depois do app.

**O que o módulo Rust faz (implementado na F0.5/2026-11-16 — `packages/artnet/src/interface.rs`)**

- A lista e a resolução (`Line` → índice da lista lexical) replicadas, porque é o que faz o
  mesmo `.qxw` abrir igual nos dois engines. O `Name` é **rótulo**: nunca é destino (a versão
  anterior do nosso `configure_artnet` o usava como fallback de unicast — quando a máquina do
  venue não tem mais o IP do arquivo, o Art-Net ia para o endereço errado em silêncio).
- **Destino default = broadcast da interface** (`10.0.0.2/24 → 10.0.0.255`), não
  `255.255.255.255`: o kernel roteia pelo adaptador da sub-rede (o broadcast global sai pela
  rota default, que pode ser o Wi-Fi). Loopback → `127.0.0.1`. `SO_BROADCAST` é obrigatório
  no socket (sem ele o kernel recusa e o envio falha em silêncio).
- **Avisos no log** (o operador precisa ver): `Line` fora da faixa, `--artnet-interface` que
  não existe na máquina, `outputIP` inválido (mantém broadcast), patch com mais de uma `Line`,
  e a interface escolhida sendo a loopback.
- **Override explícito**: `--artnet-interface <ip>` no `serve`/`run`/app vence a `Line` do
  projeto — o índice do fork é frágil (muda com a máquina), então o runbook do venue manda
  fixar o IP do rig (ex.: `--artnet-interface 10.0.0.2`).
- Persistir sempre `Name` (IP) + `Line` + `UID` vazio, igual ao fork; a identidade para a UI é o IP.
- Expor a lista de linhas com um id estável para a UI (o IP) e o índice como detalhe — a UI do patch de saída do v1 (ticket 04) escolhe a linha por IP.
- `ifacewait`: replicar como `artnet.iface_wait_s` (default 0). Sem isso, abrir em máquina cujo adaptador Ethernet sobe depois do app dá a mesma falha silenciosa do fork.

**Evidência** (`packages/artnet/src/interface.rs` + `apps/cli`):

- 9 testes no crate (broadcast por netmask/SO, ordem lexical, `Line`, override, auto-pick,
  destino/legado/inválido, loopback ponta-a-ponta, broadcast dirigido ponta-a-ponta) + 4 no CLI
  (o `Name` não é destino; `outputIP` unicast e legado; override; aviso de loopback).
- Ao vivo nesta máquina (sem 10.0.0.x): patch do corpus (`Name="192.168.0.101"`, `Line="2"`,
  sem `outputIP`) → `interface en0 192.168.1.49 · broadcast 192.168.1.255`, 150 pacotes
  capturados em `0.0.0.0:6454` em 3 s; os gates (F1/F2/F3a) seguem verdes.
- Probe: `cargo run -p openlights-artnet --example interfaces`.

---

## 5. Reuso do hub Rust (`easy-artnet-interface`)

**O que o hub é hoje** (fontes: `hub/README.md:22-48`, `hub/src/*`, `firmware/.../*.ino`):

- Um app local (`127.0.0.1:8080`) que **descobre a interface Easy ArtNet** — por mDNS `_easyartnet._tcp.local` (`mdns-sd`), pelo beacon UDP da placa na porta **6456** (JSON a cada 2 s) e por scan de sub-rede chamando `GET /api/info` — e **faz proxy do painel HTTP de configuração da placa** com claim code + HMAC (`hub/src/discovery.rs:18-114`, `:127-179`).
- **Não fala Art-Net**: nenhuma referência a 6454, ArtPoll, ArtPollReply ou ArtDmx no código do hub; `mDNS`/beacon/scan descobrem o **painel web da placa**, não nós Art-Net.
- **Licença `GPL-3.0-or-later`** (`hub/Cargo.toml:6`, `LICENSE`), enquanto o Open Lights é Apache-2.0 (mapa) — copiar/derivar código do hub para dentro do app é incompatível sem relicenciamento (o hub é do próprio Eric, então ele *pode* fazer isso; é decisão de licença, não técnica, e seria necessária em qualquer caso).

**Avaliação para o v1**

| Pergunta do mapa ("reuso do hub na descoberta/autoconfig Art-Net") | Resposta |
|---|---|
| Protocolos Art-Net (ArtDmx/ArtPoll/PollReply) | **Nada a reusar** — não existem no hub |
| Descoberta de nós Art-Net | **Nada a reusar** — o hub descobre o painel HTTP, não nós; o módulo usa ArtPoll/PollReply, que é o mecanismo do protocolo |
| Descoberta do *painel* da placa (mDNS/beacon/scan) | Reusável só como **ideia** se um dia o Open Lights quiser configurar a placa de dentro do app (claim/HMAC/proxy); nunca com código GPL, e fora do escopo do v1 |
| Dependências genéricas (`mdns-sd`, `if-addrs`, `ipnet`) | São crates públicas; o Open Lights pode adicioná-las diretamente quando precisar de **enumeração de interfaces IPv4** — que o módulo Art-Net precisa de qualquer forma (4), sem relação com o hub |
| Conhecimento do firmware (o que a placa anuncia/responde) | **Reusável e útil**: `oem = 0xFFFE` + shortName `"EasyArtNet"` (`esp32_w5500_sem_int.ino:229-253`, `artnetpacketizer.h:70-74`), filtro de universo pelo `startUniverse` configurado, reenvio DMX a 40 Hz (`:685-686`), e o fato de o firmware **ignorar** qualquer OpCode além de Poll/Dmx (`:288-297`) |

**Recomendação**: tratar a entrada "Not yet specified" do mapa como resolvida por **não-reuso** — o hub cobre outro problema (provisionar o painel da placa) e outra licença; o módulo Art-Net do engine não depende dele. O que os dois compartilham é o *protocolo do firmware*, não código.

---

## 6. Crates Rust de Art-Net

Levantamento no crates.io (`q=artnet`, 39 crates; os candidatos reais são três):

| Crate | Versão / data | Licença | Tamanho | Cobre o quê | Veredito |
|---|---|---|---|---|---|
| **`artnet_protocol`** ([trangar](https://github.com/trangar/artnet_protocol)) | 0.4.4, out/2025 (mantido; ~9k downloads/mês) | **MIT** (compatível) | ~1.029 linhas de código, deps `byteorder` + `bitflags` | `ArtCommand` com **Output (ArtDmx)**, **Poll** (bitflags `TalkToMe` + `Priority`), **PollReply** (struct completa com `oem`, `short_name`, `swout`…), Timecode; `Sync`/`Address`/Rdm etc. listados como *not implemented* | **Bom, mas não usado no v1** — ver abaixo |
| `tiny-artnet` | 0.1.3, 2022 | MIT | 270 linhas, `no_std` | lado **nó** (receber ArtDmx, montar PollReply) para microcontrolador; parado desde 2022 | Não |
| `libferroxid-artnet` | 0.1.2, 2023 | MPL-2.0 (ok para uso) | ~105 linhas de código | pequeno, lado nó/CLI `poll`; parado | Não |
| (`sacn` 0.11.1, MIT OR Apache-2.0) | 2026 | – | 3.7k linhas | **sACN/E1.31** | Fora do v1; candidato natural à fase futura, não ao módulo Art-Net |

**Recomendação: implementar direto (~250–350 linhas de Rust + testes).** Razões verificadas:

1. **Paridade byte a byte**: o harness compara o pacote com o do fork. As quirks que importam não estão no crate e teriam de ser reescritas por cima dele — payload de 512 bytes com zeros no modo `Standard`/`Full`; `Sequence` começando em 1 e voltando a 1 no pacote seguinte ao 0xff (o crate usa `sequence: u8` com default **0**, que significa "sequência desabilitada" para o nó); payload de **2 bytes zeros** quando o `Partial` não tem dados (o crate **rejeita** payload vazio com `MessageSizeInvalid`).
2. **O que o crate economiza é pequeno**: montar/parsear ~4 estruturas fixas (ArtDmx, Poll, PollReply) com offsets documentados nas tabelas acima.
3. **Menos dependência** num engine que precisa segurar 50 Hz no piso de hardware (2015) e é a peça que não pode regredir por semver de terceiro.
4. **Teste barato e forte no lugar de dependência**: os CSVs do PoC (`research/02-poc/static1.csv`, `driven1.csv`) já dão *golden* de sequência/payload/comprimento; com a melhoria sugerida em 2.6-8 (gravar o datagrama cru) dá para fixar o pacote inteiro. Opcionalmente `artnet_protocol` como **dev-dependency** para um teste diferencial do nosso codec — se um dia quiser, é descartável.

**Escopo estimado do módulo** (o que fica de fora é o resto do plugin C++, que tem 2.564 linhas + ~330 de autoconfig — a maior parte é RDM, entrada, UI, `.ts`): codec (ArtDmx/Poll/PollReply) ~150 linhas; controlador por linha (socket, modo, sequência, refresh/poll, lista de nós) ~150; autoconfig + parâmetros ~80; testes ~150.

---

## Pergunta para o Eric

A autoconfiguração do fork aplica o IP do **primeiro** nó Easy ArtNet descoberto a **todos** os universos de saída da linha — com dois nós na mesma sub-rede (um por universo, caso plausível: o segundo nó do rig), o segundo universo passa a fazer unicast para o nó errado e simplesmente **não sai DMX**, sem aviso. A correção barata é casar pelo universo anunciado no ArtPollReply (`NetSwitch/SubSwitch/SwOut`) antes de aplicar o IP.

**Você prefere (a) replicar o fork como está (fidelidade total, inclusive o defeito), ou (b) usar a regra por universo anunciado, caindo no comportamento do fork só quando nenhum universo casar?** (b) só muda o resultado nos casos em que o fork hoje falha — e, se preferir, dá para deixar em (b) com um aviso explícito no log/UI.

---

## Fontes

Fork `/Users/ericbafa/www/qlcplus-LEGACY` (somente leitura), rev `93dbe6f7c` + working tree:

- `plugins/artnet/src/artnetcontroller.cpp`: `:27-28` (POLL 3000 / SEND 2000 ms), `:36-62` (broadcast/loopback/MAC), `:110-147` (addUniverse: defaults, timers), `:149-165` (removeUniverse), `:167-252` (inputUni / outputIP + IP legado / `applyDiscoveredIP` / outputUni), `:254-290` (modos + strings), `:305-333` (refresh de 2 s), `:335-383` (`sendDmx`), `:434-455` (PollReply → `nodeDiscovered`), `:457-477` (resposta a Poll), `:479-527` (ArtDmx de entrada), `:561-594` (dispatch por OpCode), `:596-635` (`sendPoll`)
- `plugins/artnet/src/artnetplugin.cpp`: `:26-79` (`init`: QSettings, enumeração e ordenação de interfaces), `:109-126` (`requestLine`/ifacewait), `:181-236` (open/close/write por linha), `:341-386` (`setParameter` + unset de default), `:393-404` (`autoConfigure`), `:406-452` (**`slotNodeDiscovered`**: OEM/nome, sub-rede, só se o usuário não definiu), `:475-552` (socket 6454 `ShareAddress|ReuseAddressHint`, normalização IPv4-mapped, filtro por sub-rede)
- `plugins/artnet/src/artnetpacketizer.{h,cpp}`: `h:70-74` (`EASYARTNET_OEM 0xFFFE`, `EASYARTNET_SHORTNAME`), `h:91-96` (`isEasyArtNet`), `cpp:26-46` (header comum/versão 14/sequências iniciais), `:56-64` (Poll, TalkToMe 0x02), `:66-136` (PollReply 239 bytes), `:138-159` (**ArtDmx**: sequência, SubUni/Net, length par, wrap), `:230-270` (parse do PollReply), `:272-289` (parse do ArtDmx)
- `plugins/artnet/src/configureartnet.{cpp,h,ui}`: `cpp:57-80` (diálogo), `:83-113` (árvore de nós), `:292-378` (botão manual), `ui:82-105` (checkbox "Auto-configure detected Easy ArtNet devices" + botão)
- `engine/src/universe.cpp`: `:132-149` (`usedChannels`/`hasChanged`/`m_lastPostGMValues`), `:313-318` (tick coalescido), `:356-361` (`postGM` fatiado + `dumpOutput`), `:722-738` (`dumpOutput` + cache `UniverseChannels`), `:1272-1350` (saveXML/patch/PluginParameters), `:1236-1268` (loadXMLPluginParameters)
- `engine/src/outputpatch.cpp`: `:66-107` (`set`/`reconnect`), `:122-146` (`outputName`/`outputUID`), `:148-171` (`output()`, `setPluginParameter`), `:208-224` (`dump`/pause)
- `engine/src/inputoutputmap.cpp`: `:490-531` (resolução UID → nome → índice), `:1230-1293` (`loadDefaults` via QSettings); `ui/src/app.cpp:524` (chamada), `ui/src/inputoutputmanager.cpp:334,422` (`saveDefaults`)
- `plugins/interfaces/qlcioplugin.{h,cpp}`: `h:31` (`PLUGIN_UNIVERSECHANNELS`), `:127-133` (capabilities), `cpp:46-56` (UIDs vazios por default), `:135-179` (mapa de parâmetros)
- Ticket 02 (`research/02-oraculo-de-conformidade.md`): §2.1-2.3 (captura, cadência, drive), §3 (pontos de observação, `Sequence` por universo), §4.2-4.3 (coalescência, tolerância), §5.1-5.4 (derivado do oráculo, lado Rust, sink interno), §8.4-8.6 (`dataChanged`, pós-GM, frequência configurável)
- Ticket 03 (`research/03-corpus-qxw.md`): §1.1 (corpus), §4.3 (`Output … Name/Line`, `UniverseChannels`), §6 (resolução por nome/IP nos patches Art-Net)
- Ticket 01 (`research/01-inventario-de-features.md`): §3 (plugins; autoconfig do fork), §10.6 (reuso do hub)

Hub + firmware `/Users/ericbafa/www/easy-artnet-interface` (somente leitura):

- `README.md:4-40` (proposta do projeto, mDNS, beacon, 40 FPS), `hub/README.md:22-48` (o que o MVP faz/não faz), `hub/Cargo.toml:6` (GPL-3.0-or-later), `hub/src/discovery.rs` (mDNS/beacon/scan), `hub/src/main.rs` (rotas/proxy)
- `firmware/esp32_w5500_sem_int/esp32_w5500_sem_int.ino`: `:212-217` (ArtDmx recebido, filtro por `startUniverse`), `:225-303` (porta 6454, ArtPollReply OEM `0xFFFE` + `"EasyArtNet"`, OpCodes tratados), `:305-327` (beacon 6456), `:582-591` (mDNS `_easyartnet._tcp` + TXT `id`/`fw`), `:685-686` (reenvio DMX a 25 ms)

Especificação e crates:

- **Art-Net 4 Protocol Release V1.4** (doc. rev. 1.4dd, 22/01/2017, Artistic Licence) — tabela de OpCodes (`OpOutput/OpDmx 0x5000`, `OpSync 0x5200`), ArtDmx (Sequence 0x01–0xff, 0x00 desabilita; `SubUni/Net`; length 1–512), ArtPoll (broadcast dirigido, timeout de 3 s), ArtSync (transferência síncrona, timeout de 4 s para o modo não sincronizado, ignorado em merge), Unicast Subscription (preferência por unicast a assinantes conhecidos)
- crates.io API: `artnet_protocol` 0.4.4 (MIT, 2025-10-04, 1.029 linhas), `tiny-artnet` 0.1.3 (MIT, 2022), `libferroxid-artnet` 0.1.2 (MPL-2.0, 2023), `sacn` 0.11.1 (MIT OR Apache-2.0); docs.rs e `src/command/{mod,output/mod,poll_reply}.rs` do `artnet_protocol` (cobertura de OpCodes e regras de padding)
- Artefatos internos: `.scratch/web-version/research/02-poc/{capture.py,static1.csv,driven1.csv}` (formato da captura e golden data)
