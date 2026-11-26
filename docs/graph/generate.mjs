#!/usr/bin/env node
// Gera docs/graph/graph.json a partir do workspace Cargo.
// Derivado — não editar à mão. Rode: node docs/graph/generate.mjs
// O mapa curado (docs/graph/PROJECT_GRAPH.md) é escrito à parte.

import { execSync } from "node:child_process";
import { readdirSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const out = join(root, "docs/graph/graph.json");

const meta = JSON.parse(
  execSync("cargo metadata --format-version 1 --no-deps", { cwd: root, encoding: "utf8" }),
);

function listRs(dir) {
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
      else if (entry.name.endsWith(".rs")) found.push(relative(dir, path));
    }
  };
  walk(dir);
  return found.sort();
}

const nodes = meta.packages
  .map((pkg) => {
    const crateDir = dirname(pkg.manifest_path);
    return {
      name: pkg.name,
      manifest: relative(root, pkg.manifest_path),
      modules: listRs(join(crateDir, "src")),
      deps: pkg.dependencies
        .filter((dep) => dep.path)
        .map((dep) => dep.name)
        .sort(),
    };
  })
  .sort((a, b) => a.name.localeCompare(b.name));

const edges = nodes.flatMap((node) =>
  node.deps.map((dep) => ({ from: node.name, to: dep })),
);

const graph = {
  note: "gerado por docs/graph/generate.mjs — não editar à mão",
  nodes,
  edges,
};

writeFileSync(out, JSON.stringify(graph, null, 2) + "\n");
console.log(`graph.json: ${nodes.length} nós, ${edges.length} arestas → ${relative(root, out)}`);
