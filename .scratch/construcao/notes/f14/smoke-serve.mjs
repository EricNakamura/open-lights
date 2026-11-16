// Smoke do `serve`: handshake, modo, queries, widget e stream do Monitor.
// Uso: node smoke-serve.mjs <port> <token> [uqwx ...]
const [port, token] = process.argv.slice(2);
const ws = new WebSocket(`ws://127.0.0.1:${port}`);
const seen = { welcome: false, state: false, widgets: false, button: null, channels: null, stream: 0 };
let step = 0;

const send = (message) => ws.send(JSON.stringify(message));

ws.onopen = () => send({ cmd: "hello", token, protocol: 1 });
ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  switch (message.event) {
    case "welcome":
      seen.welcome = message.role === "control";
      send({ cmd: "query.state" });
      break;
    case "state":
      seen.state = message.mode === "operate" && message.project.path.endsWith(".qxw");
      if (!seen.widgets) {
        seen.widgets = true;
        send({ cmd: "query.widgets" });
        send({ cmd: "widget.press", id: 2 }); // "MiniLED ON" (Toggle da Scene 5)
        setTimeout(() => send({ cmd: "query.channels", universe: 0, from: 16, count: 1 }), 200);
        setTimeout(() => send({ cmd: "subscribe", channels: [0], channels_hz: 25 }), 400);
        setTimeout(() => {
          send({ cmd: "simpledesk.set_channel", universe: 0, channel: 16, value: 200 });
        }, 600);
        setTimeout(() => {
          const ok =
            seen.welcome && seen.state && seen.widgets && seen.button === 255 &&
            seen.channels === 255 && seen.stream > 3 && seen.streamOverride === 200;
          console.log(ok ? "SMOKE OK" : "SMOKE FALHOU", JSON.stringify(seen));
          ws.close();
          process.exit(ok ? 0 : 1);
        }, 1500);
      }
      break;
    case "widgets.list":
      seen.widgetsList = message.widgets.length;
      break;
    case "widget.button":
      if (message.id === 2) seen.button = message.state;
      break;
    case "channels.values":
      if (message.from === 16) {
        if (message.values[0] === 255 && !seen.channels) seen.channels = 255; // query
      } else if (message.from === 0) {
        // Stream do Monitor: conta e guarda o canal 16 (Simple Desk → 200).
        seen.stream += 1;
        if (message.values[16] === 200) seen.streamOverride = 200;
      }
      break;
    case "error":
      console.error("erro:", message);
      break;
  }
};
ws.onerror = (error) => {
  console.error("ws error", error.message ?? error);
  process.exit(2);
};
setTimeout(() => {
  console.log("SMOKE TIMEOUT", JSON.stringify(seen));
  process.exit(3);
}, 8000);
