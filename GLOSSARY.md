# Open Lights

Versão web do fork LEGACY do QLC+: uma ferramenta de controle de iluminação ao vivo que roda localmente, na rede dos equipamentos de cada local, com UI web no lugar da UI Qt original e paridade funcional com o fork.

## Language

**QLC+ LEGACY**:
A linha 4.x do Q Light Controller Plus (UI QtWidgets, versão 4.14.x). A base que o fork estende; não confundir com o QLC+ 5 (UI QML), que está fora de escopo.
_Avoid_: QLC4, QLC+ 4, "QLC antigo"

**O fork** (qlcplus-LEGACY):
O fork pessoal do Eric sobre o QLC+ LEGACY, com recursos próprios: motor RGB em LuaJIT, RGBMatrix a 50 Hz com fase contínua, redesenho da Virtual Console, overhaul de patch/fixtures e autoconfiguração Easy Art-Net. A paridade do Open Lights é com o fork, não com o upstream.

**Rig**:
O conjunto de equipamentos de iluminação de um local — nós Art-Net, dimmers, moving heads — junto do que os controla.
_Avoid_: sistema, instalação, setup

**Local**:
Um lugar com seu próprio rig independente. Cada local roda sua própria cópia do Open Lights; não existe estado compartilhado entre locais.
_Avoid_: venue, site, praça

**Universo**:
Um bloco de 512 canais DMX. Os rigs no escopo usam no máximo 2 universos Art-Net.

**Art-Net**:
O protocolo (UDP, broadcast na LAN) entre o Open Lights e os equipamentos. Quem emite Art-Net precisa estar alcançável na rede do rig.
_Avoid_: DMX (DMX é o sinal físico final; Art-Net é o transporte de rede até os nós)

**Nó Art-Net**:
O hardware de saída (ex.: Easy ArtNet Interface) que recebe Art-Net e converte para DMX físico.

**Harness de conformidade** (oráculo):
O juiz da paridade: roda o mesmo `.qxw` no fork C++ (o *oráculo*, referência executável) e no engine Rust, e compara a saída DMX tick a tick. Uma feature só conta como pronta quando passa nele.

**Engine**:
O núcleo de tempo real do QLC+ LEGACY (MasterTimer a 50 Hz, funções, universos, plugins de I/O). No Open Lights é reescrito em Rust (ADR-0002).
_Avoid_: backend, servidor, núcleo

**Atributo**:
Um parâmetro físico controlável de uma fixture (Dimmer, Pan, Tilt, Red, Zoom, Focus, Gobo wheel…), com identidade derivada do preset do `.qxf` (ADR-0005). Canais `*Fine` são o LSB do mesmo atributo (16-bit); variantes de direção (`BigSmall`/`FastSlow`) são o mesmo atributo com o DMX invertido. O programmer escreve atributos, não canais.
_Avoid_: canal (canal é o byte DMX; o atributo é o parâmetro)

**Feature group**:
O grupo de atributos que vira uma **aba do programmer** (Dimmer, Position, Color, Gobo, Beam, Focus, Control, Shapers, Video), à la grandMA3. Um atributo pertence a exatamente um feature group.
_Avoid_: grupo de canal (o `Group` do QLC+ é a classificação do `.qxf`; o feature group é o do console)

**Virtual Console** (VC):
A tela de operação ao vivo — widgets (sliders, botões, cue lists, XY pad) que leem e injetam valores no engine a cada tick. No redesenho do console a operação principal é o **Console**; a VC-canvas fica como tela clássica até a issue 22.
_Avoid_: console, mesa, painel

**Modo Design**:
A VC em autoria: clique seleciona e arrasta, toolbar/biblioteca/inspetor ativos; as funções seguem rodando. No Open Lights não existe live edit separado.
_Avoid_: modo de edição, live edit

**Modo Operate**:
A VC em show: os widgets operam e as teclas deles valem; o chrome de edição fica escondido.
_Avoid_: modo play, modo de execução

**Console** (SHOW):
A tela de operação do redesenho (`.scratch/console-redesign/`): pools à esquerda, grade de cenas, bancadas de faders, dock (STORE/UPDATE/CLEAR/BLIND) e drawer do programmer (EDIT). Substitui a VC-canvas como tela principal no fluxo do redesign.
_Avoid_: mesa, painel

**SETUP**:
A tela de patch do console: aparelhos patchados (cards, guia de endereçamento e DIP switch), régua do universo e saídas DMX/rede.
_Avoid_: configuração, ajustes

**Pool**:
As listas do console — GRUPOS, CORES e POSIÇÕES & EFEITOS — que alimentam a grade e o programmer.
_Avoid_: biblioteca (reservado ao painel da VC clássica)

**Grade do grupo**:
A matriz X×Y de heads de um grupo (`<FixtureGroup><Size/><Head X Y/>` do `.qxw`); cada célula é um head e, numa RGBMatrix, um pixel. No console é também o visualizador/editor (seleção por célula/linha/coluna, arraste para trocar).
_Avoid_: matriz (reservado à RGBMatrix)

**Célula** (cena):
Um slot da grade PLAYBACK; aponta para uma Scene/RGBMatrix. `GRAVAR AQUI` é o STORE armado gravando o programmer numa célula vazia.
_Avoid_: botão (o widget da VC clássica)

**Bancada**:
Uma coluna de fader do console (nome, valor, trilho e botão FLASH/GO/TOGGLE). Na v1 é um Slider da VC; o master por grupo é a issue 15.
_Avoid_: banco, rack

**Programmer**:
A seleção de aparelhos + valores staged do console (dimmer, cor) que vencem as funções enquanto ativos. CLEAR limpa os valores; STORE grava uma cena.
_Avoid_: buffer, rascunho

**Blind**:
O blind do console: a saída Art-Net é congelada (o nó segura o último frame) e o engine segue rodando. Não confundir com Blackout (que envia zeros).
_Avoid_: freeze (usar só como descrição)
