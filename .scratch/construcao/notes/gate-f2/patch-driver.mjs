// Driver do gate de patch: adiciona uma fixture SOBREPOSTA (endereço 0), monta
// uma cena com valores cruzados (HTP e LTP no mesmo endereço) e salva.
// Uso: node patch-driver.mjs <port> <token> <saida.json>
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
async function next(name, predicate = () => true, timeoutMs = 5000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const index = queue.findIndex((message) => message.event === name && predicate(message));
    if (index >= 0) return queue.splice(index, 1)[0];
    await Promise.race([new Promise((resolve) => wakes.push(resolve)), wait(100)]);
  }
  return null;
}

async function run() {
  await next("welcome");

  // Sobreposição: nova fixture em universo 0, endereço 0 (divide com a fixture 0).
  send({
    cmd: "fixture.add", manufacturer: "Generic", model: "MiniLED", mode: "6ch",
    universe: 0, address: 0, name: "Gate Overlap",
  });
  const fixtures = await next("fixtures.list", (m) => m.fixtures.some((f) => f.name === "Gate Overlap"));
  const overlap = fixtures.fixtures.find((f) => f.name === "Gate Overlap");

  send({ cmd: "scene.create", name: "Gate Patch" });
  const created = await next("scene.state");
  const values = [
    // fixture 0: dimmer 200 (HTP ganha do 100 da sobreposta)
    [0, 0, 200],
    // sobreposta: dimmer 100 (perde no HTP), strobe 77 (LTP) e red 128 (HTP perde do 255)
    [overlap.id, 0, 100],
    [overlap.id, 1, 77],
    [overlap.id, 2, 128],
    // fixture 1: dimmer 90 e red 255
    [1, 0, 90],
    [1, 2, 255],
  ];
  for (let index = 0; index < values.length; index++) {
    send({ cmd: "scene.set_value", id: created.id, fixture: values[index][0], channel: values[index][1], value: values[index][2] });
    await next("scene.state", (m) => m.values.length === index + 1);
  }

  send({ cmd: "engine.save_project" });
  const saved = await next("project.state", (m) => m.dirty === false);
  fs.writeFileSync(out, JSON.stringify({ scene: created.id, overlap: overlap.id, path: saved.path }));
  console.log("patch-driver ok:", fs.readFileSync(out, "utf8"));
  process.exit(0);
}

ws.onopen = () => send({ cmd: "hello", token, protocol: 1 });
ws.onerror = () => process.exit(2);
run();
setTimeout(() => { console.log("patch-driver TIMEOUT"); process.exit(3); }, 15000);
