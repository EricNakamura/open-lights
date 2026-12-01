//! Dock direito do console (STORE/UPDATE/CLEAR/BLIND). STORE arma a gravação;
//! CLEAR limpa o programmer; UPDATE grava as alterações na cena carregada
//! (issue 13 — habilitado só com origem). BLIND é duplo (issue 20): no LIVE
//! congela a saída (`engine.blind`); no EDIT é o blind de edição
//! (`programmer.blind`) — o programmer não sai, o show continua.

import type { EngineClient } from "../protocol";
import { useConsole } from "./ConsoleContext";

export function SideDock({
  client,
  blind,
  blindProgrammer,
  origin,
  originName,
  activeTarget,
  activeTargetName,
}: {
  client: EngineClient;
  blind: boolean;
  blindProgrammer: boolean;
  origin: number | null;
  originName?: string;
  /// Última cena disparada (alvo do UPDATE rápido, E1).
  activeTarget: number | null;
  activeTargetName?: string;
}) {
  const {
    storeArmed,
    setStoreArmed,
    updateArmed,
    setUpdateArmed,
    mode,
    shortcutMode,
    setShortcutMode,
  } = useConsole();
  const editing = mode === "edit";
  const blindOn = editing ? blindProgrammer : blind;
  const updateTarget = origin ?? activeTarget;
  const updateName = origin !== null ? originName : activeTargetName;
  return (
    <aside className="flex w-[80px] shrink-0 flex-col items-center gap-2 bg-surface pt-3">
      <DockButton
        label="Store"
        active={storeArmed}
        tone="edit"
        onClick={() => setStoreArmed(!storeArmed)}
      >
        <StoreIcon />
      </DockButton>
      <DockButton
        label="Update"
        active={updateArmed}
        tone="edit"
        disabled={updateTarget === null}
        title={
          updateTarget === null
            ? "UPDATE: carregue uma cena no programmer (menu da célula)"
            : `UPDATE: gravar as alterações em «${updateName ?? `cena ${updateTarget}`}»`
        }
        onClick={() => {
          if (origin !== null) {
            client.send({ cmd: "programmer.update" });
          } else {
            setUpdateArmed(!updateArmed);
          }
        }}
      >
        <UpdateIcon />
      </DockButton>
      <DockButton
        label="Clear"
        title="Limpar o programmer (valores + seleção)"
        onClick={() => {
          client.send({ cmd: "programmer.clear" });
          client.send({ cmd: "programmer.clear_selection" });
        }}
      >
        <ClearIcon />
      </DockButton>
      <DockButton
        label="Blind"
        active={blindOn}
        tone="danger"
        title={
          editing
            ? "Blind de edição: o programmer não sai na saída; o show continua"
            : "Blind: congela a saída Art-Net"
        }
        onClick={() =>
          client.send(
            editing
              ? { cmd: "programmer.blind", on: !blindProgrammer }
              : { cmd: "engine.blind", on: !blind },
          )
        }
      >
        <BlindIcon />
      </DockButton>
      <div className="mt-1 h-px w-8 bg-line" />
      <DockButton
        label="Teclas"
        active={shortcutMode === "configure"}
        tone="edit"
        title={
          shortcutMode === "configure"
            ? "Sair da configuração de teclas"
            : "Configurar teclas: clique numa cena e pressione a tecla"
        }
        onClick={() =>
          setShortcutMode(shortcutMode === "configure" ? null : "configure")
        }
      >
        <KeyboardIcon />
      </DockButton>
      <DockButton
        label="Atalhos"
        active={shortcutMode === "play"}
        tone="accent"
        title={
          shortcutMode === "play"
            ? "Desligar os atalhos (volta a digitar normalmente)"
            : "Usar os atalhos: as teclas disparam as cenas e a digitação é bloqueada"
        }
        onClick={() => setShortcutMode(shortcutMode === "play" ? null : "play")}
      >
        <PlayIcon />
      </DockButton>
    </aside>
  );
}

function DockButton({
  label,
  children,
  onClick,
  active,
  tone,
  disabled,
  title,
}: {
  label: string;
  children: React.ReactNode;
  onClick?: () => void;
  active?: boolean;
  tone?: "edit" | "danger" | "accent";
  disabled?: boolean;
  title?: string;
}) {
  const activeClass =
    tone === "edit"
      ? "border-edit text-edit"
      : tone === "accent"
        ? "border-accent text-accent"
        : "border-danger text-danger";
  return (
    <button
      onClick={onClick}
      disabled={disabled}
      title={title ?? label}
      className={`flex h-[60px] w-[58px] cursor-pointer flex-col items-center justify-center gap-1.5 rounded-lg border bg-control ${
        active ? activeClass : "border-line text-muted hover:text-ink-label"
      } ${disabled ? "cursor-not-allowed opacity-40" : ""}`}
    >
      {children}
      <span className="text-[10px] tracking-[0.1em] uppercase">{label}</span>
    </button>
  );
}

function StoreIcon() {
  return (
    <svg width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden>
      <circle cx="8" cy="8" r="6.25" stroke="currentColor" strokeWidth="1.5" />
      <circle cx="8" cy="8" r="2" fill="currentColor" />
    </svg>
  );
}

function UpdateIcon() {
  return (
    <svg width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden>
      <path
        d="M3 13h2.2L13 5.2 10.8 3 3 10.8V13Z"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinejoin="round"
      />
    </svg>
  );
}

function ClearIcon() {
  return (
    <svg width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden>
      <path d="M10 3 5 8l5 5" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
    </svg>
  );
}

function BlindIcon() {
  return (
    <svg width="18" height="16" viewBox="0 0 18 16" fill="none" aria-hidden>
      <path
        d="M4.2 4.2C2.7 5.3 1.6 6.8 1 8c1.3 2.6 4.4 4.5 8 4.5 1.5 0 2.9-.4 4.1-1M7 3.8A9.6 9.6 0 0 1 9 3.5c3.6 0 6.7 1.9 8 4.5-.6 1.2-1.6 2.5-3 3.5"
        stroke="currentColor"
        strokeWidth="1.4"
        strokeLinecap="round"
      />
      <path d="M2.5 2.5l13 11" stroke="currentColor" strokeWidth="1.4" strokeLinecap="round" />
    </svg>
  );
}
function KeyboardIcon() {
  return (
    <svg width="18" height="18" viewBox="0 0 18 18" fill="none" aria-hidden>
      <rect x="1.5" y="4" width="15" height="10" rx="2" stroke="currentColor" strokeWidth="1.4" />
      <path d="M4 7h1M7 7h1M10 7h1M13 7h1M4 10h1M7 10h1M10 10h1M13 10h1M6 12.5h6" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" />
    </svg>
  );
}

function PlayIcon() {
  return (
    <svg width="18" height="18" viewBox="0 0 18 18" fill="none" aria-hidden>
      <path d="M6 4.5v9l7.5-4.5L6 4.5Z" stroke="currentColor" strokeWidth="1.5" strokeLinejoin="round" />
    </svg>
  );
}
