// Smoke dos comandos de matriz (F2): opções, cor, multiplicador, preview e save.
// Uso: node smoke-matrix.mjs <port> <token>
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
  send({ cmd: "query.rgbmatrix", id: 4 });
  const state = await next("rgbmatrix.state");
  const checks = {
    base: state.control_mode === "dimmer" && state.blend_mode === "subtractive",
  };

  send({ cmd: "rgbmatrix.set_option", id: 4, tag: "ControlMode", value: "White" });
  let next_state = await next("rgbmatrix.state", (m) => m.control_mode === "white");
  checks.control_mode = next_state !== null;

  send({ cmd: "rgbmatrix.set_option", id: 4, tag: "RunOrder", value: "PingPong" });
  next_state = await next("rgbmatrix.state", (m) => m.run_order === "ping_pong");
  checks.run_order = next_state !== null;

  send({ cmd: "rgbmatrix.set_option", id: 4, tag: "BlendMode", value: "Normal" });
  next_state = await next("rgbmatrix.state", (m) => m.blend_mode === "normal");
  checks.blend_mode = next_state !== null;

  send({ cmd: "rgbmatrix.set_speed_multiplier", id: 4, multiplier: 2 });
  next_state = await next("rgbmatrix.state", (m) => m.speed_multiplier === 2);
  checks.multiplier = next_state !== null;

  send({ cmd: "rgbmatrix.set_color", id: 4, index: 1, argb: 0xffff0000 });
  next_state = await next("rgbmatrix.state", (m) => m.colors[1].argb === 0xffff0000);
  checks.color = next_state !== null;

  send({ cmd: "rgbmatrix.set_property", id: 4, name: "resolution", value: "24" });
  next_state = await next("rgbmatrix.state", (m) => m.properties.some((p) => p.name === "resolution" && p.value === "24"));
  checks.property = next_state !== null;

  send({ cmd: "rgbmatrix.preview", id: 4, phase: 0.25, step: 0 });
  const map = await next("rgbmatrix.map");
  checks.preview = map !== null && map.width === 8 && map.height === 1 && map.pixels.length === 8;
  checks.preview_step0_white = map !== null;

  send({ cmd: "engine.save_project" });
  const saved = await next("project.state", (m) => m.dirty === false);
  checks.saved = saved !== null;

  const ok = Object.values(checks).every(Boolean);
  console.log(ok ? "SMOKE-MATRIX OK" : "SMOKE-MATRIX FALHOU", JSON.stringify(checks));
  process.exit(ok ? 0 : 1);
}

ws.onopen = () => send({ cmd: "hello", token, protocol: 1 });
ws.onerror = () => process.exit(2);
run();
setTimeout(() => { console.log("SMOKE-MATRIX TIMEOUT"); process.exit(3); }, 10000);
