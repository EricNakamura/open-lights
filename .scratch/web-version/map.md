# Versão web do fork LEGACY (Open Lights)

## Destination

Arquitetura fechada + spec de implementação do Open Lights — a versão web do fork LEGACY, com engine Rust validado por um oráculo de conformidade C++, app local (shell Tauri-like + React) na LAN do rig e paridade estreito-e-fiel faseada — pronta para virar um esforço de construção separado.

## Notes

- **Mapa completo (16/nov/2026)** — 7/7 tickets resolvidos; o hand-off é `SPEC.md` + `docs/plano-de-construcao.md`. O próximo passo é o esforço de construção.
- **Domínio**: ler `GLOSSARY.md` e `docs/adr/` antes de trabalhar. ADR-0001 (entrega local na rede do rig), ADR-0002 (engine Rust + oráculo), ADR-0003 (shell Tauri + React), ADR-0004 (porte estrutural do núcleo).
- **Fonte de verdade**: o fork em `/Users/ericbafa/www/qlcplus-LEGACY` — alvo de paridade e oráculo de comportamento. Upstream e QLC+ 5 não contam.
- **Skills**: `research` (fatos), `grilling` + `domain-modeling` (decisões), `prototype` (UI e spikes). Assets de pesquisa em `.scratch/web-version/research/`.
- **Engine (desenho do ticket 05)**: porte estrutural do núcleo semântico; engine sem relógio (driver real + replay do oráculo); Lua sandbox + watchdog com JIT e fallback; Art-Net casando por universo com aviso.
- **Fixado**: estreito-e-fiel; harness de conformidade é gate por feature; o fork C++ segue em produção; ferramenta aberta (Apache 2.0); piso ~2015, 4–8 GB, Windows 10 (1803+ assumido) + macOS; UI React+Vite; entradas v1 mouse/teclado; Art-Net (≤2 universos); `.qxw`/`.qxf` round-trip; 1 operador por máquina; sem servidor central nem sync entre locais.
- **Aceite-chave**: DMX idêntico tick a tick onde o harness compara; 50 Hz sustentados no piso de hardware.

## Decisions so far

<!-- índice: uma linha por ticket resolvido, com gist + link -->

- [Inventário de features para o faseamento](issues/01-inventario-de-features.md): ~198k LOC de alvo agrupados com essencialidade e origem; delta do fork em 10 pontos que mudam o plano; fases candidatas F0–F9 com gates.
- [Oráculo de conformidade executável](issues/02-oraculo-de-conformidade.md): viável e provado — captura Art-Net em 127.0.0.1 sem patch (~50 Hz, `Sequence` = índice de frame); contrato de diff (platôs exatos, rampas com tolerância); PoC em `research/02-poc/`.
- [Corpus `.qxw`/`.qxf` real](issues/03-corpus-qxw.md): produção em `~/Documents/Legacy.qxw`; extensões do fork confirmadas por diff; round-trip semântico (XML não modelado volta opaco) como requisito.
- [Fatia v1 e ordem das fases](issues/04-fatia-v1.md): v1 = operar (F0 + F1-operação + Simple Desk/Monitor básicos + RGBMatrix-Lua); aceite = um culto real com DMX idêntico no harness; v1.1 = programação; v2 = listas/movimento.
- [Arquitetura do engine Rust](issues/05-arquitetura-engine-rust.md): engine sem relógio (driver real + replay do oráculo), porte estrutural do núcleo, `.qxw` com R5 opaco, Art-Net por universo com aviso, Lua sandbox+watchdog — desenho em `research/05-arquitetura-engine-rust.md`.
- [Protocolo UI ↔ engine](issues/06-protocolo-ui-engine.md): WebSocket local com token; vocabulário espelhando o webaccess (replay no harness); 1 controle + observadores; comandos na borda do tick — desenho em `research/06-protocolo-ui-engine.md`.
- [Spec final e plano de construção (hand-off)](issues/07-spec-e-plano-de-construcao.md): `SPEC.md` + `docs/plano-de-construcao.md` (F0/F1 em tickets com gates) — destino alcançado.

## Not yet specified

<!-- névoa em direção ao destino; graduará em tickets -->

- Desenho da UI React da Virtual Console (protótipo, biblioteca de widgets, tema) — depois da fatia v1.
- Empacotamento, assinatura e atualização dos apps; distribuição para outros técnicos (Releases, docs).
- i18n da UI; settings; logs/diagnóstico para técnicos.
- Linux e mobile, se algum dia.

## Out of scope

<!-- trabalho além do destino; fechado, nunca gradua -->

- QLC+ 5 / UI QML (`qmlui/`) — a paridade é com a linha 4.
- Servidor central, hospedagem em VPN, estado compartilhado entre locais (ADR-0001).
- Multi-operador simultâneo na mesma sessão — 1 cliente por máquina.
- Sync automático de projetos entre locais — `.qxw` na mão.
