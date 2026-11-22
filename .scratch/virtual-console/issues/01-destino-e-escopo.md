# Destino e escopo do VC

Type: grilling
Status: resolved
Blocked by: —

## Question

Qual é o destino deste mapa e o que significa "deixar a tela da Virtual Console igual ao QLC"?

## Answer

Charting (17/nov/2026), 16 decisões:

1. **Referência**: o fork `qlcplus-LEGACY` — comportamento atual (M1/M1.5) + a direção do `docs/VC-REDESIGN-TODO.md` (M2 biblioteca, M3 inspetor). M2/M3 são adotados no Open Lights antes de existirem no C++.
2. **Entrega**: decisões + spec, não implementação.
3. **Alcance**: os 14 tipos de widget da VC.
4. **Fidelidade**: comportamento e layout iguais; visual adaptado ao tema do Open Lights, não pixel-perfect.
5. **Aceite**: checklist funcional sobre o `.qxw` real; sem screenshots/pixel diff.
6. **Ordem**: operação → infra de edição compartilhada → propriedades por widget.
7. **Tipos sem engine**: UI e contrato planejados; o ticket fica bloqueado pela feature de engine (F3/F4), que fica fora deste mapa.
8. **Redesenho**: adotar o layout do M2/M3 (biblioteca + inspetor) já no Open Lights, sem esperar o C++.
9. **Tela**: conteúdo da aba VC (toolbar + canvas + GM dock); o shell global (Design/Operate, Blackout, Panic) fica como está.
10. **Protocolo**: o contrato completo de edição UI↔engine entra no mapa.
11. **Propriedades**: inspetor único não-modal.
12. **Entradas**: só teclado; MIDI/OSC/HID/entrada Art-Net ficam fora.
13. **Biblioteca**: M2 completo (Widgets/Presets/Templates, busca, favoritos/recentes, quick add, drag & drop, drag do Function Manager).
14. **Inspetor**: M3 completo (seções, multi-seleção, avançado, camadas, F2, Ctrl+F).
15. **GM/inspetor**: GM fixo no dock direito; inspetor overlay colapsável por cima.
16. **Toolbar**: só ações de edição; criação migra para a biblioteca.

## Comments

- **Correção de fato (17/nov/2026)**: a pesquisa do ticket 02 mostrou que o dock do GM fica à **esquerda** no fork (`virtualconsole.cpp`, `initDockArea` antes do contents), não à direita como a decisão 15 assumiu. O ponto fica em aberto no ticket 08.
- **Resolvido (17/nov/2026)**: o ticket 08 (protótipo, variante A) fechou o ponto — **GM no dock esquerdo**, como o fork; o inspetor fica à direita, em overlay.