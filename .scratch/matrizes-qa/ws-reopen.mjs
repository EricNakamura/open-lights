// Round-trip: reabrir o projeto salvo e conferir parâmetros + vínculo.
// Uso: node ws-reopen.mjs <port> <token>
const [port, token] = process.argv.slice(2);
const ws = new WebSocket(`ws://127.0.0.1:${port}`);
const inbox = [];
let wakes = [];
const checks = {};
ws.onmessage = (event) => {
  inbox.push(JSON.parse(event.data));
  for (const wake of wakes) wake();
  wakes = [];
};
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
async function next(name, predicate = () => true, timeoutMs = 4000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const index = inbox.findIndex((m) => m.event === name && predicate(m));
    if (index >= 0) return inbox.splice(index, 1)[0];
    await Promise.race([new Promise((resolve) => wakes.push(resolve)), wait(50)]);
  }
  return null;
}

async function main() {
  ws.send(JSON.stringify({ cmd: "hello", token, protocol: 1 }));
  const welcome = await next("welcome");
  console.log("ROLE", welcome.role);

  ws.send(JSON.stringify({ cmd: "query.rgbmatrix", id: 4 }));
  const state = await next("rgbmatrix.state");
  checks.speed = state?.speed_multiplier === 2.5;
  checks.tempo = state?.tempo === "beats";
  checks.duration = state?.duration === 2500;
  checks.color1 = state?.colors?.[1]?.argb === 0xffff0000;
  checks.property = state?.properties?.some((p) => p.name === "resolution" && p.value === "20");
  checks.run_order = state?.run_order === "ping_pong";
  checks.blend = state?.blend_mode === "additive";
  checks.backward = state?.backward === true;
  checks.control_mode = state?.control_mode === "dimmer";

  ws.send(JSON.stringify({ cmd: "query.console" }));
  const consoleList = await next("console.list");
  checks.binding = Boolean(
    consoleList?.pages?.[0]?.cells?.some((cell) => cell.slot === 21 && cell.function === 4),
  );

  // Criar um par novo (grupo 1) e repetir: created true → false.
  ws.send(JSON.stringify({ cmd: "rgbmatrix.create", name: "miniled hard H · Varredura Lua", group: 1, script: "Varredura Lua" }));
  const first = await next("rgbmatrix.created");
  ws.send(JSON.stringify({ cmd: "rgbmatrix.create", name: "miniled hard H · Varredura Lua", group: 1, script: "Varredura Lua" }));
  const second = await next("rgbmatrix.created");
  checks.create_new = first?.created === true;
  checks.create_reuse = second?.created === false && second.id === first.id;
  console.log("CREATE", JSON.stringify({ first, second }));

  // Matriz criada no meio do show: aparece no catálogo (descoberta).
  ws.send(JSON.stringify({ cmd: "query.rgbmatrix_scripts" }));
  const catalog = await next("rgbmatrix.scripts");
  checks.catalog_has_new = catalog.matrices.some((m) => m.group === 1 && m.script === "Varredura Lua");

  console.log("CHECKS", JSON.stringify(checks, null, 2));
  console.log("STATE", JSON.stringify(state));
  console.log("CONSOLE", JSON.stringify(consoleList));
  process.exit(0);
}
ws.onopen = () => main();
ws.onerror = () => process.exit(2);
setTimeout(() => {
  console.log("TIMEOUT", JSON.stringify(checks));
  process.exit(3);
}, 15000);
