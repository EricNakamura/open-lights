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

**Virtual Console** (VC):
A tela de operação ao vivo — widgets (sliders, botões, cue lists, XY pad) que leem e injetam valores no engine a cada tick.
_Avoid_: console, mesa, painel

**Modo Design**:
A VC em autoria: clique seleciona e arrasta, toolbar/biblioteca/inspetor ativos; as funções seguem rodando. No Open Lights não existe live edit separado.
_Avoid_: modo de edição, live edit

**Modo Operate**:
A VC em show: os widgets operam e as teclas deles valem; o chrome de edição fica escondido.
_Avoid_: modo play, modo de execução
