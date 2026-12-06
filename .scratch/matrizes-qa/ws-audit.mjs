// Auditoria WS real da tela de matrizes (somente diagnóstico).
// Uso: node ws-audit.mjs <port> <token> <project.qxw>
// Mede: velocidade live, opção live, SingleShot sem evento, persistência.
import { readFileSync } from "node:fs";

const [port, token, project] = process.argv.slice(2);
const ws = new WebSocket(`ws://127.0.0.1:${port}`);
const send = (message) => ws.send(JSON.stringify(message));
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const inbox = [];
const events = [];
let wakes = [];
let subscribed = [];
const checks = {};
const notes = {};

ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  inbox.push(message);
  events.push(message);
  for (const wake of wakes) wake();
  wakes = [];
};

async function next(name, predicate = () => true, timeoutMs = 4000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const index = inbox.findIndex((message) => message.event === name && predicate(message));
    if (index >= 0) return inbox.splice(index, 1)[0];
    await Promise.race([new Promise((resolve) => wakes.push(resolve)), wait(50)]);
  }
  return null;
}

function channel(universe, address) {
  const frame = subscribed.filter((f) => f.universe === universe).at(-1);
  return frame ? frame.values[address] : null;
}

/// Fase observável: canais RGB do MiniLED (2=red, 3=green, 4=blue) da fixture 0.
const RGB = [2, 3, 4];
const WHITE = 5;
const DIM = 0;

async function sample(ms) {
  subscribed = [];
  const until = Date.now() + ms;
  while (Date.now() < until) {
    const frame = await next("channels.values", () => true, 200);
    if (frame) subscribed.push(frame);
    else await wait(10);
  }
}

function spread(addresses) {
  const seen = addresses.flatMap((address) =>
    subscribed.map((frame) => frame.values[address] ?? 0),
  );
  return Math.max(...seen) - Math.min(...seen);
}

function cycles(address) {
  const values = subscribed.map((frame) => frame.values[address] ?? 0);
  let edges = 0;
  for (let i = 1; i < values.length; i++) {
    if (values[i - 1] < 128 && values[i] >= 128) edges++;
  }
  return { edges, ms: subscribed.length > 1 ? subscribed.length * 40 : 0 };
}

async function main() {
  send({ cmd: "hello", token, protocol: 1 });
  const welcome = await next("welcome");
  console.log("ROLE", welcome.role);
  send({ cmd: "query.functions" });
  const functions = await next("functions.list");
  const matrix = functions.functions.find((fn) => fn.kind === "RGBMatrix" && fn.name === "Sine");
  const white = functions.functions.find((fn) => fn.name === "White Pulse");
  checks.matrices = Boolean(matrix && white);
  notes.matrix = matrix;

  send({ cmd: "query.rgbmatrix_scripts" });
  const catalog = await next("rgbmatrix.scripts");
  checks.catalog = catalog.scripts.length > 0 && catalog.matrices.length > 0;
  notes.catalog = { scripts: catalog.scripts, matrices: catalog.matrices };

  send({ cmd: "query.groups" });
  const groups = await next("groups.list");
  notes.groups = (groups.groups || []).map((group) => ({
    id: group.id,
    name: group.name,
    matrix: group.matrix,
    size: group.size,
    fixtures: group.fixtures.length,
  }));

  send({ cmd: "subscribe", channels: [0], channels_hz: 25 });
  await wait(200);

  // 1) Matriz 8 (White, grupo 0): roda e o canal branco anima.
  send({ cmd: "function.set_status", id: 8, status: "running" });
  await next("function.state", (m) => m.id === 8 && m.running);
  await sample(700);
  checks.runs = spread([WHITE]) > 20 || spread(RGB) > 20;
  notes.run_spread = spread([WHITE]);

  // 2) Velocidade a 0.25× com a matriz rodando (engine prova a fase; aqui o
  // comando e o estado de volta).
  send({ cmd: "rgbmatrix.set_speed_multiplier", id: 8, multiplier: 0.25 });
  const speedState = await next("rgbmatrix.state", (m) => m.speed_multiplier === 0.25);
  checks.speed_state = Boolean(speedState);
  await sample(700);
  notes.speed_slow_edges = cycles(WHITE);
  send({ cmd: "rgbmatrix.set_speed_multiplier", id: 8, multiplier: 2 });
  await next("rgbmatrix.state", (m) => m.speed_multiplier === 2);

  // 3) ControlMode trocado com a matriz rodando: o estado volta, a saída não muda.
  send({ cmd: "rgbmatrix.set_option", id: 8, tag: "ControlMode", value: "Dimmer" });
  const modeState = await next("rgbmatrix.state", (m) => m.control_mode === "dimmer");
  checks.controlmode_state = Boolean(modeState);
  await wait(300);
  await sample(700);
  notes.running_after_controlmode = { white: spread([WHITE]), dim: spread([DIM]) };
  checks.controlmode_live = spread([DIM]) > 20; // esperado: false

  // 4) Reiniciar aplica o modo novo (prova causal).
  send({ cmd: "function.set_status", id: 8, status: "stopped" });
  await next("function.state", (m) => m.id === 8 && !m.running);
  await wait(200);
  send({ cmd: "function.set_status", id: 8, status: "running" });
  await next("function.state", (m) => m.id === 8 && m.running);
  await sample(700);
  notes.restart_after_controlmode = { white: spread([WHITE]), dim: spread([DIM]) };
  checks.controlmode_after_restart = spread([DIM]) > 20;
  send({ cmd: "function.set_status", id: 8, status: "stopped" });

  // 5) SingleShot (White Pulse): o engine para sozinho. Nenhum function.state
  // sai do tick — a UI nunca sabe.
  const before = events.length;
  send({ cmd: "function.set_status", id: 15, status: "running" });
  await next("function.state", (m) => m.id === 15 && m.running);
  const started = Date.now();
  let stopped = false;
  while (Date.now() - started < 12000) {
    send({ cmd: "query.functions" });
    const list = await next("functions.list", () => true, 2000);
    const current = list?.functions.find((fn) => fn.id === 15);
    if (current && !current.running) {
      stopped = true;
      break;
    }
    await wait(400);
  }
  checks.singleshot_stops = stopped;
  const emitted = events
    .slice(before)
    .filter((message) => message.event === "function.state" && message.id === 15);
  notes.singleshot_state_events = emitted;
  checks.singleshot_event = emitted.length > 0; // esperado: false

  // 6) Criar matriz idempotente + vincular célula.
  send({ cmd: "rgbmatrix.create", name: "MiniLED H · Onda Sine Continua", group: 0, script: "Onda Sine Continua" });
  const created1 = await next("rgbmatrix.created");
  send({ cmd: "rgbmatrix.create", name: "MiniLED H · Onda Sine Continua", group: 0, script: "Onda Sine Continua" });
  const created2 = await next("rgbmatrix.created");
  checks.create_first = created1?.created === true;
  checks.create_reuse = created2?.created === false && created2.id === created1.id;
  notes.created = { first: created1, second: created2 };

  send({ cmd: "query.console" });
  const consoleList = await next("console.list");
  if (!consoleList) {
    console.log("ERROS", JSON.stringify(events.filter((entry) => entry.event === "error")));
    console.log("CHECKS-PARCIAL", JSON.stringify(checks, null, 2));
    console.log("NOTES-PARCIAL", JSON.stringify(notes, null, 2));
    process.exit(5);
  }
  // Mesma escolha da galeria (`freeCell`): sem página, página 0 + próximo
  // slot sequencial; com páginas, a página "Matrizes" (se existir).
  let pageId;
  let slot;
  if (consoleList.pages.length === 0) {
    pageId = 0;
    slot = functions.functions.length;
  } else {
    const page = consoleList.pages.find((entry) => entry.name.toLowerCase() === "matrizes") ?? consoleList.pages[0];
    pageId = page.id;
    const used = new Set(page.cells.map((cell) => cell.slot));
    slot = 0;
    while (used.has(slot)) slot++;
  }
  send({ cmd: "console.set_cell", page: pageId, slot, function: created2.id });
  const bound = await next("console.list", () => true, 3000);
  checks.bound = Boolean(
    bound?.pages
      .find((entry) => entry.id === pageId)
      ?.cells.find((cell) => cell.slot === slot && cell.function === created2.id),
  );
  notes.bound = { page: pageId, slot, id: created2.id, pages_after: bound?.pages };

  // 7) Persistência: parâmetros + vínculo + salvar.
  const id = created2.id;
  send({ cmd: "rgbmatrix.set_speed_multiplier", id, multiplier: 2.5 });
  await next("rgbmatrix.state", (m) => m.id === id && m.speed_multiplier === 2.5);
  send({ cmd: "rgbmatrix.set_property", id, name: "tempo", value: "Beats" });
  await next("rgbmatrix.state", (m) => m.id === id && m.tempo === "beats");
  send({ cmd: "function.set_speed", id, duration: 2500 });
  await next("rgbmatrix.state", (m) => m.id === id && m.duration === 2500);
  send({ cmd: "rgbmatrix.set_color", id, index: 1, argb: 0xffff0000 });
  await next("rgbmatrix.state", (m) => m.id === id && m.colors[1]?.argb === 0xffff0000);
  send({ cmd: "rgbmatrix.set_property", id, name: "resolution", value: "20" });
  await next("rgbmatrix.state", (m) => m.id === id && m.properties.some((p) => p.name === "resolution" && p.value === "20"));
  send({ cmd: "rgbmatrix.set_option", id, tag: "RunOrder", value: "PingPong" });
  await next("rgbmatrix.state", (m) => m.id === id && m.run_order === "ping_pong");
  send({ cmd: "rgbmatrix.set_option", id, tag: "BlendMode", value: "Additive" });
  await next("rgbmatrix.state", (m) => m.id === id && m.blend_mode === "additive");
  send({ cmd: "rgbmatrix.set_option", id, tag: "Direction", value: "Backward" });
  await next("rgbmatrix.state", (m) => m.id === id && m.backward === true);
  send({ cmd: "engine.save_project" });
  const saved = await next("project.state", (m) => m.dirty === false, 5000);
  checks.saved = Boolean(saved);
  notes.saved_path = saved?.path;

  const xml = readFileSync(project, "utf8");
  const block = xml.slice(xml.indexOf(`<Function ID="${id}"`), xml.indexOf(`<Function ID="${id}"`) + 900);
  notes.saved_xml = block.split("\n").slice(0, 20);
  checks.xml_speed = /<SpeedMultiplier>2\.5<\/SpeedMultiplier>/.test(block);
  checks.xml_tempo = /<Tempo>Beats<\/Tempo>/.test(block);
  checks.xml_duration = /Duration="2500"/.test(block);
  checks.xml_color = /<Color Index="1">/.test(block);
  checks.xml_property = /Name="resolution" Value="20"/.test(block);
  checks.xml_runorder = /<RunOrder>PingPong<\/RunOrder>/.test(block);
  checks.xml_blend = /BlendMode="Additive"/.test(block);
  checks.xml_direction = /<Direction>Backward<\/Direction>/.test(block);
  checks.xml_binding = new RegExp(`<Cell Slot="${slot}" Function="${id}"`).test(xml);

  console.log("CHECKS", JSON.stringify(checks, null, 2));
  console.log("NOTES", JSON.stringify(notes, null, 2));
  process.exit(0);
}

ws.onopen = () => main();
ws.onerror = (error) => {
  console.error("ws error", error.message ?? error);
  process.exit(2);
};
setTimeout(() => {
  console.log("TIMEOUT", JSON.stringify(checks));
  process.exit(3);
}, 60000);
