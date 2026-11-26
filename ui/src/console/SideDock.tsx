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
}: {
  client: EngineClient;
  blind: boolean;
  blindProgrammer: boolean;
  origin: number | null;
  originName?: string;
}) {
  const { storeArmed, setStoreArmed, mode } = useConsole();
  const editing = mode === "edit";
  const blindOn = editing ? blindProgrammer : blind;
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
        disabled={origin === null}
        title={
          origin === null
            ? "UPDATE: carregue uma cena no programmer (menu da célula)"
            : `UPDATE: gravar as alterações em «${originName ?? `cena ${origin}`}»`
        }
        onClick={() => client.send({ cmd: "programmer.update" })}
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
  tone?: "edit" | "danger";
  disabled?: boolean;
  title?: string;
}) {
  const activeClass =
    tone === "edit" ? "border-edit text-edit" : "border-danger text-danger";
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