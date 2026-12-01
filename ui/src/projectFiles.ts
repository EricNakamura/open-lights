//! Arquivos do show: diálogos nativos do sistema no shell Tauri
//! (`tauri-plugin-dialog`). Sem shell (browser de dev/testes) o chamador abre o
//! modal de caminho — `fallback`.

import type { EngineClient } from "./protocol";

export const NEW_SHOW_FILE = "Novo Show.qxw";

export function hasNativeFileDialog(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function openProjectPath(defaultPath?: string): Promise<string | null> {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({
    title: "Abrir show",
    multiple: false,
    directory: false,
    defaultPath: defaultPath || undefined,
    filters: [{ name: "Open Lights", extensions: ["qxw"] }],
  });
  return typeof selected === "string" ? selected : null;
}

async function saveProjectPath(defaultPath: string): Promise<string | null> {
  const { save } = await import("@tauri-apps/plugin-dialog");
  const selected = await save({
    title: "Salvar show",
    defaultPath,
    filters: [{ name: "Open Lights", extensions: ["qxw"] }],
  });
  if (!selected) return null;
  return /\.qxw$/i.test(selected) ? selected : `${selected}.qxw`;
}

export async function openProject(
  client: EngineClient,
  defaultPath: string,
  fallback: () => void,
): Promise<void> {
  if (!hasNativeFileDialog()) {
    fallback();
    return;
  }
  try {
    const path = await openProjectPath(defaultPath);
    if (path) client.send({ cmd: "engine.load_project", path });
  } catch {
    fallback();
  }
}

/// Salva agora; projeto novo (sem caminho) pede o arquivo pelo diálogo nativo.
export async function saveProject(
  client: EngineClient,
  projectPath: string,
  fallback: () => void,
): Promise<void> {
  if (projectPath) {
    client.send({ cmd: "engine.save_project" });
    return;
  }
  if (!hasNativeFileDialog()) {
    fallback();
    return;
  }
  try {
    const path = await saveProjectPath(NEW_SHOW_FILE);
    if (path) client.send({ cmd: "engine.save_project", path });
  } catch {
    fallback();
  }
}
