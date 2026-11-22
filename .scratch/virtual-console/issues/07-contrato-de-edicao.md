# Contrato de edição UI ↔ engine

Type: grilling
Status: resolved
Blocked by: 02, 04

## Question

Desenhar o contrato de edição da VC:

- comandos para add/delete/duplicate/copy-paste, geometria, caption, função, estilo, páginas, z-order, grid/VC settings e criação por tipo;
- eventos, respostas, alocação de IDs, erros, atomicidade e borda de tick;
- queries de layout e estado por tipo;
- dirty/save;
- representação de Knob e matrizes (widgets comuns vs tags);
- se a UI troca comandos semânticos ou o XML/documento inteiro;
- resolver as decisões D2 (persistência de z-order), D12 (`WindowState Visible` no XML) e D13 (defaults QSettings vs construtor), herdadas da pesquisa do ticket 04 §9–10;
- emitir as extensões do fork (`<Grid X Y Visible Snap>`, `<SliderMode>GlobalTransition</SliderMode>`, `<Preset ID Factor>`) e decidir o que fazer com tags desconhecidas no round-trip.

## Answer

Decidido em 17/nov/2026 (Q1–Q7, todas as recomendações):

- **Forma**: comandos semânticos — o engine valida, muta o documento e devolve o layout/estado. A UI nunca manda XML/documento.
- **Payload tipado por `kind`** (base comum + campos por tipo) e um `widget.state` único, substituindo `widget.button/slider/speed_dial/frame`; `widgets.list` segue entregando o layout.
- **IDs e defaults no engine**: IDs monotônicos, nunca reciclados, preservados em undo/save e reload; defaults de criação num conjunto único (Button 50×50, Slider 60×200, Knob 60×90, SpeedDial 200×180, Label 100×30, XY 230×230, CueList 300×220, Frame/Solo 200×200, AudioTriggers 300×200, Animation 160×120, Clock 150×50) — resolve **D13**.
- **D2/D12 por paridade**: sem `z` no XML (ordem de criação; raise/lower só em memória) e `Visible` recomputado no save; limitação documentada em vez de extensão que o fork descarta.
- **Atomicidade**: cada comando é atômico e devolve o layout; agrupamento e histórico ficam no ticket 13.
- **Dirty/save**: toda mutação suja; save explícito (`engine.save_project`); troca de página e valores persistidos (`Slider/Level Value`, `XYPad Pan/Tilt`, `SpeedDial Time`) também sujam, como no fork.
- **Knob e matrizes**: Knob é Slider com `WidgetStyle="Knob"` (sem tipo novo); matriz é um comando atômico (`vc.add_matrix`) que cria Frame + filhos comuns — um passo de undo, XML indistinguível do fork.
- Extensões do fork a emitir: `<Grid X Y Visible Snap>`, `<SliderMode>GlobalTransition</SliderMode>`, `<Preset ID Factor>`.
- Sem `z` nem metadados da web no `.qxw`: tags/atributos desconhecidos são descartados no save do fork.

Este contrato é a base de biblioteca, inspetor, canvas e undo.