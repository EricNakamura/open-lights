// Smoke do caminho de edição (F2): cria cena, grava valores, Simple Desk,
// dump do DMX para cena, salva e recarrega conferindo o conteúdo.
// Uso: node smoke-edit.mjs <port> <token>
const [port, token] = process.argv.slice(2);
const ws = new WebSocket(`ws://127.0.0.1:${port}`);
const state = {
  sceneId: null, valueEcho: false, dumped: 0, saved: false, reloaded: false, functionsOk: false,
};
const send = (message) => ws.send(JSON.stringify(message));
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

// Fila de eventos: nada se perde entre um `await` e outro.
const queue = [];
let wakes = [];
ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  if (message.event === "error") console.error("erro:", JSON.stringify(message));
  queue.push(message);
  for (const wake of wakes) wake();
  wakes = [];
};

async function next(name, predicate = () => true, timeoutMs = 4000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const index = queue.findIndex((message) => message.event === name && predicate(message));
    if (index >= 0) return queue.splice(index, 1)[0];
    await Promise.race([new Promise((resolve) => wakes.push(resolve)), wait(100)]);
  }
  return null;
}

const finish = () => {
  const ok = state.sceneId !== null && state.valueEcho && state.dumped >= 2 && state.saved &&
    state.reloaded && state.functionsOk;
  console.log(ok ? "SMOKE-EDIT OK" : "SMOKE-EDIT FALHOU", JSON.stringify(state));
  process.exit(ok ? 0 : 1);
};

async function run() {
  await next("welcome");
  send({ cmd: "scene.create", name: "Smoke F2" });
  const created = await next("scene.state");
  state.sceneId = created.id;

  send({ cmd: "scene.set_value", id: created.id, fixture: 0, channel: 0, value: 255 });
  const echo = await next(
    "scene.state",
    (message) => message.id === created.id && message.values.some((v) => v.channel === 0 && v.value === 255),
  );
  state.valueEcho = echo !== null;

  // DMX vivo no universo 0 (Simple Desk) para o dump.
  send({ cmd: "simpledesk.set_channel", universe: 0, channel: 0, value: 200 });
  send({ cmd: "simpledesk.set_channel", universe: 0, channel: 16, value: 150 });
  await wait(150);
  send({ cmd: "dmxdump.to_scene", name: "Smoke Dump", nonzero_only: true, universe: 0 });
  const dumped = await next("scene.state", (message) => message.name === "Smoke Dump");
  state.dumped = dumped ? dumped.values.length : 0;
  state.dumpValues = dumped ? dumped.values.slice(0, 4) : [];

  send({ cmd: "engine.save_project" });
  const saved = await next("project.state", (message) => message.dirty === false);
  state.saved = saved !== null;

  send({ cmd: "engine.load_project", path: state.path ?? saved?.path ?? "" });
  const reloaded = await next("project.state", (message) => message.dirty === false);
  state.reloaded = reloaded !== null;
  queue.length = 0; // descarta os functions.list das edições anteriores
  send({ cmd: "query.functions" });
  const functions = await next("functions.list");
  state.functionsOk = functions !== null && functions.functions.some((f) => f.name === "Smoke F2") &&
    functions.functions.some((f) => f.name === "Smoke Dump");
  finish();
}

ws.onopen = () => send({ cmd: "hello", token, protocol: 1 });
ws.onerror = () => process.exit(2);
run();
setTimeout(() => { console.log("SMOKE-EDIT TIMEOUT", JSON.stringify(state)); process.exit(3); }, 12000);
