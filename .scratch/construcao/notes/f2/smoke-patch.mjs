// Smoke do patch (F2): saída Art-Net, fixture editar/adicionar/apagar/modo,
// limpeza de referências e save. Roda com `--fixtures <dir>` que tenha
// Generic/MiniLED com os modos "6ch" e "3ch" (o run-gate prepara o dir).
// Uso: node smoke-patch.mjs <port> <token>
const [port, token] = process.argv.slice(2);
const ws = new WebSocket(`ws://127.0.0.1:${port}`);
const send = (message) => ws.send(JSON.stringify(message));
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const queue = [];
let wakes = [];
ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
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
const dirty = () => next("project.state", (m) => m.dirty === true);
const errors = [];
ws.addEventListener("message", (event) => {
  const message = JSON.parse(event.data);
  if (message.event === "error") errors.push(message.reason);
});

async function run() {
  await next("welcome");
  const checks = {};

  // ── saída Art-Net no universo 1 ──────────────────────────────────────────
  send({ cmd: "patch.set_output", universe: 1, output_ip: "127.0.0.1", output_uni: 1, transmit_mode: "Full" });
  await dirty();
  send({ cmd: "query.patch" });
  const patch = await next("patch.list");
  const entry = patch?.universes.find((u) => u.universe === 1);
  checks.patch = entry?.plugin === "ArtNet" && entry.output_ip === "127.0.0.1" && entry.output_uni === 1;
  checks.unpatched = patch?.universes.some((u) => u.universe === 2 && u.plugin === null);

  // ── editar a fixture 1 ───────────────────────────────────────────────────
  send({ cmd: "fixture.set_patch", id: 1, address: 32, name: "F1 movida" });
  await dirty();
  send({ cmd: "query.fixtures" });
  let fixtures = await next("fixtures.list");
  let fixture = fixtures?.fixtures.find((f) => f.id === 1);
  checks.fixture = fixture?.address === 32 && fixture.name === "F1 movida";
  checks.defs_info = fixture?.manufacturer === "Generic" && fixture.model === "MiniLED";

  // ── definições e adicionar (sobrepondo o endereço 0) ─────────────────────
  send({ cmd: "query.fixture_defs" });
  const defs = await next("fixture_defs.list");
  const mini = defs?.defs.find((d) => d.manufacturer === "Generic" && d.model === "MiniLED");
  checks.defs = mini?.modes.some((m) => m.name === "6ch" && m.channels === 6) && mini.modes.some((m) => m.name === "3ch");

  send({ cmd: "fixture.add", manufacturer: "Generic", model: "MiniLED", mode: "6ch", universe: 0, address: 0, name: "Sobreposta" });
  fixtures = await next("fixtures.list", (m) => m.fixtures.some((f) => f.name === "Sobreposta"));
  const added = fixtures?.fixtures.find((f) => f.name === "Sobreposta");
  checks.added = added !== undefined && added.address === 0 && added.channels === 6;
  await dirty();

  // ── trocar o modo (3ch) e um modo inválido → error ───────────────────────
  send({ cmd: "fixture.set_mode", id: added.id, mode: "3ch" });
  fixtures = await next("fixtures.list", (m) => m.fixtures.find((f) => f.id === added.id)?.channels === 3);
  checks.mode = fixtures?.fixtures.find((f) => f.id === added.id)?.mode === "3ch";
  send({ cmd: "fixture.set_mode", id: added.id, mode: "9ch" });
  await next("error", (m) => m.reason.includes("9ch"));
  checks.mode_error = errors.some((reason) => reason.includes("9ch"));

  // ── definição inexistente → error ────────────────────────────────────────
  send({ cmd: "fixture.add", manufacturer: "X", model: "Y", mode: "m", universe: 0, address: 200, name: "" });
  await next("error", (m) => m.reason.includes("X/Y"));
  checks.add_error = errors.some((reason) => reason.includes("X/Y"));

  // ── apagar a sobreposta e a fixture 0 (limpa os valores de cena) ─────────
  send({ cmd: "fixture.delete", id: added.id });
  fixtures = await next("fixtures.list", (m) => !m.fixtures.some((f) => f.id === added.id));
  checks.deleted = fixtures !== null;
  await dirty();

  send({ cmd: "query.scene", id: 5 });
  const before = await next("scene.state", (m) => m.id === 5);
  checks.scene_before = before?.values.some((v) => v.fixture === 0) ?? false;
  send({ cmd: "fixture.delete", id: 0 });
  fixtures = await next("fixtures.list", (m) => !m.fixtures.some((f) => f.id === 0));
  checks.deleted_used = fixtures !== null;
  await dirty();
  send({ cmd: "query.scene", id: 5 });
  const after = await next("scene.state", (m) => m.id === 5);
  checks.scene_cleaned = (after?.values ?? []).every((v) => v.fixture !== 0);

  // ── salvar ───────────────────────────────────────────────────────────────
  send({ cmd: "engine.save_project" });
  checks.saved = (await next("project.state", (m) => m.dirty === false)) !== null;

  const ok = Object.values(checks).every(Boolean);
  console.log(ok ? "SMOKE-PATCH OK" : "SMOKE-PATCH FALHOU", JSON.stringify(checks));
  process.exit(ok ? 0 : 1);
}

ws.onopen = () => send({ cmd: "hello", token, protocol: 1 });
ws.onerror = () => process.exit(2);
run();
setTimeout(() => { console.log("SMOKE-PATCH TIMEOUT"); process.exit(3); }, 15000);
