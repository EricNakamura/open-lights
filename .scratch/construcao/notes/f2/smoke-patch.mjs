// Smoke do patch (F2): cria saída Art-Net no universo 1, edita fixture e salva.
// Uso: node smoke-patch.mjs <port> <token>
const [port, token] = process.argv.slice(2);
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

async function run() {
  await next("welcome");
  const checks = {};

  send({ cmd: "patch.set_output", universe: 1, output_ip: "127.0.0.1", output_uni: 1, transmit_mode: "Full" });
  await next("project.state", (m) => m.dirty === true);
  send({ cmd: "query.patch" });
  const patch = await next("patch.list");
  const entry = patch?.universes.find((u) => u.universe === 1);
  checks.patch = entry?.plugin === "ArtNet" && entry.output_ip === "127.0.0.1" && entry.output_uni === 1;
  // O corpus patcha o universo 0; os universos 2/3 ficam sem patch.
  checks.unpatched = patch?.universes.some((u) => u.universe === 2 && u.plugin === null);

  send({ cmd: "fixture.set_patch", id: 1, address: 32, name: "F1 movida" });
  await next("project.state", (m) => m.dirty === true);
  send({ cmd: "query.fixtures" });
  const fixtures = await next("fixtures.list");
  const fixture = fixtures?.fixtures.find((f) => f.id === 1);
  checks.fixture = fixture?.address === 32 && fixture.name === "F1 movida";

  send({ cmd: "engine.save_project" });
  const saved = await next("project.state", (m) => m.dirty === false);
  checks.saved = saved !== null;

  const ok = Object.values(checks).every(Boolean);
  console.log(ok ? "SMOKE-PATCH OK" : "SMOKE-PATCH FALHOU", JSON.stringify(checks));
  process.exit(ok ? 0 : 1);
}

ws.onopen = () => send({ cmd: "hello", token, protocol: 1 });
ws.onerror = () => process.exit(2);
run();
setTimeout(() => { console.log("SMOKE-PATCH TIMEOUT"); process.exit(3); }, 10000);
