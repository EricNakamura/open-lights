// Conecta no `serve`, pede o layout e grava o fixture da UI (evidência real).
// Uso: node dump-layout.mjs <port> <token> <saida.json>
const [port, token, out] = process.argv.slice(2);
const { writeFileSync } = await import("node:fs");
const ws = new WebSocket(`ws://127.0.0.1:${port}`);
ws.onopen = () => ws.send(JSON.stringify({ cmd: "hello", token, protocol: 1 }));
ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  if (message.event === "welcome") {
    ws.send(JSON.stringify({ cmd: "query.widgets" }));
    ws.send(JSON.stringify({ cmd: "query.state" }));
  }
  if (message.event === "widgets.list") {
    writeFileSync(out, JSON.stringify({ width: message.width, height: message.height, widgets: message.widgets }, null, 1));
    console.log("layout:", message.widgets.length, "widgets →", out);
    ws.close();
    process.exit(0);
  }
};
setTimeout(() => process.exit(1), 5000);
