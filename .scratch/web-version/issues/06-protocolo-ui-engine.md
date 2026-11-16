# Protocolo UI ↔ engine

Type: grilling
Status: resolved
Blocked by: 05

## Question

Definir o protocolo local entre a UI (React) e o engine (Rust): transporte (IPC/websocket local), formato de mensagens, comandos e subscrições de estado, taxa de atualização da UI e modelo de sessão única (1 operador por máquina). Depende da arquitetura do engine (ticket 05).

## Answer

Desenho em `research/06-protocolo-ui-engine.md`. Decisões carimbadas:

- **WebSocket local** — loopback `127.0.0.1:9765`, token de sessão; a UI remota futura (ADR-0001) reusa o mesmo protocolo.
- **Vocabulário espelhando o webaccess** — as primitivas que a PoC do oráculo já dirige (`setFunctionStatus`, `getChannelsValues`, `CH`, `GM_VALUE`, valores de widget) têm equivalente; o harness roda roteiros equivalentes nos dois engines.
- **1 sessão de controle + observadores em leitura** (comandos de observador rejeitados).

Comandos aplicados na **borda do tick** com `ack {applied_tick}`; eventos coalescidos (UI ~20 Hz, canais ~25 Hz); `commands.jsonl` para replay tick-exato no harness; o runner headless expõe o mesmo servidor (sem caminho privilegiado). Pendências de construção (schema final, porta definitiva, Origin, defaults de taxa) na §8 do desenho.
