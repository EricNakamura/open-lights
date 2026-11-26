#!/usr/bin/env node
// Gera docs/graph/graph.json a partir do workspace Cargo + o frontend (ui/).
// Derivado — não editar à mão. Rode: node docs/graph/generate.mjs
// O mapa curado (docs/graph/PROJECT_GRAPH.md) é escrito à parte.

import { execSync } from "node:child_process";
import { existsSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const out = join(root, "docs/graph/graph.json");

const meta = JSON.parse(
  execSync("cargo metadata --format-version 1 --no-deps", { cwd: root, encoding: "utf8" }),
);

function listFiles(dir, exts) {
  const found = [];
  const walk = (d) => {
    let entries;
    try {
      entries = readdirSync(d, { withFileTypes: true });
    } catch {
      return;
    }
    for (const entry of entries) {
      const path = join(d, entry.name);
      if (entry.isDirectory()) walk(path);
      else if (exts.some((ext) => entry.name.endsWith(ext))) found.push(relative(dir, path));
    }
  };
  walk(dir);
  return found.sort();
}

const nodes = meta.packages.map((pkg) => {
  const crateDir = dirname(pkg.manifest_path);
  return {
    name: pkg.name,
    manifest: relative(root, pkg.manifest_path),
    modules: listFiles(join(crateDir, "src"), [".rs"]),
    deps: pkg.dependencies
      .filter((dep) => dep.path)
      .map((dep) => dep.name)
      .sort(),
  };
});

// Frontend: não é pacote Cargo; fala com o engine pelo protocolo (WebSocket),
// não por dependência de build. O npm não entra como nó (lockfile, não código).
const uiDir = join(root, "ui");
if (existsSync(join(uiDir, "package.json"))) {
  nodes.push({
    name: "ui",
    manifest: "ui/package.json",
    // `src/` (app) + `packages/` (libs locais em fonte TS, ex. context-menu).
    modules: ["src", "packages"]
      .flatMap((dir) =>
        listFiles(join(uiDir, dir), [".ts", ".tsx"]).map((file) => `${dir}/${file}`),
      )
      .sort(),
    deps: [],
  });
}

nodes.sort((a, b) => a.name.localeCompare(b.name));

const edges = nodes.flatMap((node) =>
  node.deps.map((dep) => ({ from: node.name, to: dep, via: "path" })),
);
if (nodes.some((node) => node.name === "ui")) {
  edges.push({ from: "ui", to: "openlights-protocol", via: "websocket" });
}

const graph = {
  note: "gerado por docs/graph/generate.mjs — não editar à mão",
  nodes,
  edges,
};

writeFileSync(out, JSON.stringify(graph, null, 2) + "\n");
console.log(`graph.json: ${nodes.length} nós, ${edges.length} arestas → ${relative(root, out)}`);
