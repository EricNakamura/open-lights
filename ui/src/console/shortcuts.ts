//! Atalhos de teclado do console (SHOW): tecla → id de função. Ficam no
//! `localStorage` por projeto (o mesmo show reabre com as mesmas teclas).

const PREFIX = "openlights.shortcuts";

/// Tecla física: letras normalizadas para minúsculas (`q`, `1`); o resto fica
/// como o `KeyboardEvent.key` (`F1`, `ArrowUp`).
export function normalizeShortcutKey(event: KeyboardEvent): string {
  return event.key.length === 1 ? event.key.toLowerCase() : event.key;
}

/// Rótulo curto do badge/célula.
export function displayShortcutKey(key: string): string {
  if (key === " ") return "Space";
  return key.length === 1 ? key.toUpperCase() : key;
}

function storageKey(project: string): string {
  return `${PREFIX}:${project || "default"}`;
}

export function loadShortcuts(project: string): Record<string, number> {
  try {
    const raw = localStorage.getItem(storageKey(project));
    if (!raw) return {};
    const parsed = JSON.parse(raw) as Record<string, unknown>;
    const map: Record<string, number> = {};
    for (const [key, value] of Object.entries(parsed)) {
      if (typeof value === "number" && Number.isFinite(value)) map[key] = value;
    }
    return map;
  } catch {
    return {};
  }
}

export function saveShortcuts(project: string, shortcuts: Record<string, number>): void {
  try {
    localStorage.setItem(storageKey(project), JSON.stringify(shortcuts));
  } catch {
    /* localStorage cheio/indisponível: atalhos só desta sessão */
  }
}
