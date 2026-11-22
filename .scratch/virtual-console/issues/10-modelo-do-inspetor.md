# Modelo do inspetor e propriedades (M3)

Type: grilling
Status: resolved
Blocked by: 03, 08

## Question

Desenhar o inspetor não-modal:

- seções Widget/Função/Aparência/Entrada/Geometria e os campos por tipo (matriz do ticket 03);
- edição em multi-seleção, estados mistos e validação;
- "Avançado…", camadas (reordenar/bloquear/ocultar), renomear inline (F2) e localizar (Ctrl+F);
- comportamento em Design/Operate;
- o que aparece quando nada está selecionado (VC settings);
- como cada campo vira comando no contrato do ticket 07;
- resolver as decisões abertas da pesquisa do ticket 03 §19: cobertura da Aparência (cores/fonte/imagem/borda) vs campos dos diálogos, captions default vazios (Frame/Solo/Clock/AudioTriggers), semântica de `Disabled`/`Visible` e o tratamento de Knob como Slider `WidgetStyle="Knob"`.

## Answer

Decidido em 17/nov/2026 (Q1–Q6, todas as recomendações):

- **Estrutura**: seções **empilhadas** com scroll (Widget · Função · Aparência · Entrada · Geometria), mostrando por tipo só o que se aplica; **sem** "Avançado…" nem modal (a web não herda os diálogos do Qt).
- **Cobertura**: Aparência completa (fundo/imagem, cor da fonte, fonte, moldura, padrão) **e** geometria numérica (X/Y/L/A) — o fork não tem geometria em diálogo.
- **Multi-seleção**: edita propriedades comuns (legenda com estado misto, geometria em bloco, aparência, ação/função quando iguais); campos não aplicáveis desabilitados.
- **Camadas**: reordenar persiste como **ordem dos filhos no XML** (o fork respeita no load); **bloquear/ocultar** são estado de edição/sessão e não vão para o arquivo.
- **Atalhos e modos**: F2 renomeia inline (canvas ou inspetor); Ctrl+F busca/centraliza widget; em **Operate o inspetor some**; sem seleção (ou `⚙ VC`) ele mostra o **VC settings** (Size/Grid/GM), sem modal.
- **Captions default**: a UI nomeia o que o fork deixa vazio ("Moldura 3", "Relógio 2"); `Disabled` aparece como herança de Frame e `Visible` como estado de edição, sem prometer persistência no fork.