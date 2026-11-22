# Modelo da biblioteca (M2)

Type: grilling
Status: resolved
Blocked by: 07, 08

## Question

Definir a biblioteca:

- categorias e itens (Widgets/Presets/Templates), modelo de dados e catálogo dos 14 tipos + GM, com ícones e defaults;
- busca, favoritos, recentes e quick add (Ctrl+K);
- drag & drop para o canvas/frame e drag do Function Manager/Editores;
- presets: o que guardam (aparência/geometria primeiro, bindings depois?), onde persistem (projeto vs app) e como são criados;
- templates: mesma pergunta, incluindo o que um template instancia;
- resolver a decisão D15 (onde presets/templates/camadas são guardados, já que o fork descarta tags desconhecidas no `.qxw`), herdada do ticket 04 §10.

## Answer

Decidido em 17/nov/2026 (Q1–Q6, todas as recomendações):

- **Catálogo**: a aba Widgets espelha as 14 ações de criação do fork (incluindo Knob e matrizes); **GM não é item** — fica no dock e se configura no VC settings.
- **Preset** = snapshot de **aparência + geometria** aplicado a widgets existentes, criado por "Salvar seleção como preset"; bindings ficam para depois (como no TODO do fork).
- **Template** = receita de **criação** (widget(s) + propriedades), embutida ou do usuário, que instancia do zero; os presetões do M2 (Playback fader, Flash button, Cue list, Blackout, Page selector) entram como templates.
- **Persistência (D15)**: settings do app **no engine** (`settings.json` no diretório do usuário + comandos no protocolo), fora do `.qxw`; nada de preset/template no projeto.
- **Drag do Function Manager/Editores**: cria widget vinculado por regra — Scene → Button; Chaser/RGBMatrix → Slider (Playback); Cue list → CueList quando existir (senão Button com aviso); demais → Button.
- **Ícones**: glifos monocromáticos provisórios agora; conjunto real no ticket 12 (linguagem visual).
- Busca, favoritos, recentes e quick add (Ctrl+K) seguem o M2 completo decidido no charting.