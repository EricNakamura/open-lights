// Driver de edição do gate da F2: cria a cena "Gate F2" com os dimmers das 8
// mini-LEDs, FadeIn de 1000 ms, dump do DMX e salva o projeto.
// Uso: node edit-driver.mjs <port> <token> <saida.json>
const [port, token, out] = process.argv.slice(2);
const fs = await import("node:fs");
const ws = new WebSocket(`ws://127.0.0.1:${port}`);
const send = (message) => ws.send(JSON.stringify(message));
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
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

// Dimmers das fixtures 0..6 e 9 (canal 0), valores distintos para o diff.
const DIMMERS = [10, 40, 90, 130, 170, 210, 240, 255];
const FIXTURES = [0, 1, 2, 3, 4, 5, 6, 9];

async function run() {
  await next("welcome");
  send({ cmd: "scene.create", name: "Gate F2" });
  const created = await next("scene.state");
  for (let i = 0; i < FIXTURES.length; i++) {
    send({ cmd: "scene.set_value", id: created.id, fixture: FIXTURES[i], channel: 0, value: DIMMERS[i] });
    await next("scene.state", (message) => message.values.length === i + 1);
  }
  send({ cmd: "function.set_speed", id: created.id, fade_in: 1000 });
  await next("project.state", (message) => message.dirty === true);

  // Simple Desk alimenta o dump (o valor entra no próximo tick).
  send({ cmd: "simpledesk.set_channel", universe: 0, channel: 0, value: 77 });
  await wait(150);
  send({ cmd: "dmxdump.to_scene", name: "Gate F2 Dump", nonzero_only: true, universe: 0 });
  const dumped = await next("scene.state", (message) => message.name === "Gate F2 Dump");

  send({ cmd: "engine.save_project" });
  const saved = await next("project.state", (message) => message.dirty === false);
  fs.writeFileSync(
    out,
    JSON.stringify({
      scene: created.id,
      dump: dumped ? dumped.id : null,
      dumped_values: dumped ? dumped.values.length : 0,
      path: saved.path,
    }),
  );
  console.log("edit-driver ok:", fs.readFileSync(out, "utf8"));
  process.exit(0);
}

ws.onopen = () => send({ cmd: "hello", token, protocol: 1 });
ws.onerror = () => process.exit(2);
run();
setTimeout(() => { console.log("edit-driver TIMEOUT"); process.exit(3); }, 12000);
