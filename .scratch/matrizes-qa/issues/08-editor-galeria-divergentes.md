# 08 · Galeria × modal: dois editores de matriz com recursos divergentes, ambos gravando direto

Type: task
Status: needs-triage
Severity: sugestao
Effort: M

## Relato

Existem **dois** editores para a mesma matriz: a galeria
(`SETUP › Funções › Matrizes`) e o `MatrixEditor` (modal aberto pela célula no
SHOW). Eles emitem os mesmos comandos nos controles que os dois têm (teste de UI),
então **um lê o que o outro grava** — o problema é a divergência de recursos:

- a galeria **não** tem `FadeIn`/`FadeOut` (o modal tem);
- o modal **não** tem criar/reusar, catálogo de scripts, vincular célula, nem
  "Rodar agora" (a galeria tem);
- os dois têm prévia com o mesmo problema (issue 02);
- **não há staging**: qualquer mudança na galeria/modal grava no show na hora
  (`option`, `property`, `set_color` enviam no `onChange`; os numéricos no
  blur/Enter). O botão "Aplicar" só **cria** — o nome sugere que ele confirma o
  painel da direita. Não há cancelar/undo para um ajuste de parâmetro.

Evidência:

- `ui/src/setup/functions/MatrixGallery.tsx:374-413` (sem fade), `:162-169`
  (`option`/`property` enviam direto), `:462-469` (cor no `onChange`),
  `:520-526` ("Vincular"), `:171-175` ("Aplicar" = `rgbmatrix.create`).
- `ui/src/console/modals/MatrixEditor.tsx:95-106` (fades), `:36-45` (prévia),
  `:70-263` (sem criar/vincular).
- `ui/src/console/menus/CellMenu.tsx:44-46` — "Editar matriz…" abre o modal.
- Teste de UI (client falso): os dois emitem os mesmos comandos para Velocidade,
  Duração, Modo e Ordem; a galeria nunca tem FadeIn/FadeOut e o modal nunca tem
  `rgbmatrix.create`/`console.set_cell`.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**O que funciona bem:** a divisão de lugar (SETUP cria/visualiza; SHOW ajusta) é
coerente com a decisão de produto; os comandos são compartilhados.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** O operador procura o fade na galeria (onde cria) e
  não acha; abre o modal no SHOW e não consegue criar/vincular.
- **[SUGESTAO MA3 MODERNIZADA]** Um único painel da função (como o `EfxEditor`) com
  criar quando vazio e todos os parâmetros, aberto pelo SETUP **e** pelo SHOW.

**Cenário de Teste Prático:**
1. Crie a matriz na galeria e queira dar um fade de 0,5 s.
2. Volte ao SHOW, abra "Editar matriz…", ajuste o FadeIn (gravou direto).
3. Volte à galeria: o fade não aparece em lugar nenhum e o painel não informa que
   a matriz tem fade.

## Proposta (menor conserto)

**UI, sem engine:**

1. Renomear "Aplicar" para **"Criar matriz"** (e "Criar/reusar") — deixa claro que
   os parâmetros da direita já estão valendo.
2. Adicionar `FadeIn`/`FadeOut` à galeria (reusar `SpeedInput`, como o modal) — 2
   campos.
3. Ou, se o objetivo é um painel único: extrair o corpo do `MatrixEditor` para um
   `MatrixPanel` usado pela galeria e pelo SHOW (como o `EfxEditor`), com o bloco
   de criação só quando não há matriz selecionada. É o M de verdade.

**Copy:** "as mudanças já valem no palco; não há cancelar" no rodapé do painel.

## Aceite

- [ ] FadeIn/FadeOut editáveis também a partir da galeria (mesma mensagem
      `function.set_speed`), refletidos no modal.
- [ ] O texto "Aplicar" não sugere commit de parâmetros (ou o painel ganha
      Cancelar/Aplicar de verdade, com staging).
- [ ] A matriz criada pela galeria pode ser ajustada de qualquer um dos dois
      lugares, sem sumir recurso.
