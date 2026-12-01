//! Header do SETUP (referência quadro 04): VOLTAR AO SHOW, dropdown do show
//! (nome + novo/abrir/salvar/cenas), toggle SIMPLES/TÉCNICO/DESK e SAÍDAS
//! DMX/REDE. O DESK é o override por canal do SETUP (issue 27); o salvar e o
//! estado da conexão entram aqui (issues 37/44).

import { useState } from "react";
import { ContextMenu, type MenuItem } from "@openlights/context-menu";

export type SetupMode = "simples" | "tecnico" | "desk" | "fixtures" | "funcoes";

export function SetupHeader({
  projectName,
  dirty,
  mode,
  online,
  connected,
  onMode,
  onBack,
  onOutputs,
  onSave,
  onOpen,
  onNew,
  onScenes,
  onBootstrap,
}: {
  projectName: string;
  dirty: boolean;
  mode: SetupMode;
  online: boolean;
  connected: boolean;
  onMode: (mode: SetupMode) => void;
  onBack: () => void;
  onOutputs: () => void;
  onSave: () => void;
  onOpen: () => void;
  onNew: () => void;
  onScenes: () => void;
  onBootstrap: () => void;
}) {
  const [showMenu, setShowMenu] = useState<{ x: number; y: number } | null>(null);
  const showItems: MenuItem[] = [
    { label: "Novo show…", onSelect: onNew },
    { label: "Abrir show…", onSelect: onOpen },
    { label: "Salvar", onSelect: onSave, disabled: !dirty },
    { label: "Cenas…", onSelect: onScenes, className: "text-accent" },
    { label: "Base do show", onSelect: onBootstrap },
  ];

  return (
    <header className="flex h-[60px] shrink-0 items-center gap-3 border-b border-line bg-surface px-4">
      <div className="flex flex-1 items-center gap-3">
        <button
          onClick={onBack}
          className="h-[34px] cursor-pointer rounded-md border border-accent/60 px-4 text-[10.5px] font-medium tracking-[0.08em] text-accent uppercase hover:bg-accent/10"
        >
          ← Voltar ao show
        </button>

        <button
          onClick={(event) => {
            const rect = event.currentTarget.getBoundingClientRect();
            setShowMenu({ x: rect.left, y: rect.bottom + 4 });
          }}
          aria-haspopup="menu"
          aria-expanded={showMenu !== null}
          title={`${projectName} — ações do show (novo, abrir, salvar, cenas)`}
          className="flex h-[34px] max-w-[420px] cursor-pointer items-stretch overflow-hidden rounded-md border border-line bg-control text-left hover:border-hover"
        >
          <span className="flex items-center border-r border-line bg-field px-3 text-[9px] tracking-[0.1em] text-muted uppercase">
            Show
          </span>
          <span className="flex min-w-0 items-center gap-2 px-3">
            <span className="truncate text-[12px] text-ink">{projectName}</span>
            {dirty && (
              <span
                className="h-4 w-[3px] shrink-0 rounded-full bg-edit"
                title="Projeto alterado"
              />
            )}
            <span aria-hidden className="text-[9px] text-dim">
              ▾
            </span>
          </span>
        </button>
      </div>

      <div className="flex items-center gap-[3px] rounded-lg border border-line bg-field p-[3px]">
        <ModePill active={mode === "simples"} onClick={() => onMode("simples")}>
          Simples
        </ModePill>
        <ModePill active={mode === "tecnico"} onClick={() => onMode("tecnico")} tone="edit">
          Técnico
        </ModePill>
        <ModePill active={mode === "desk"} onClick={() => onMode("desk")} tone="edit">
          Desk
        </ModePill>
        <ModePill active={mode === "fixtures"} onClick={() => onMode("fixtures")} tone="edit">
          Fixtures
        </ModePill>
        <ModePill active={mode === "funcoes"} onClick={() => onMode("funcoes")} tone="edit">
          Funções
        </ModePill>
      </div>

      <div className="flex flex-1 items-center justify-end gap-3">
        {!connected && (
          <span
            role="status"
            className="flex items-center gap-1.5 text-[9px] tracking-[0.1em] text-danger uppercase"
          >
            <span aria-hidden>●</span> Engine offline · reconectando
          </span>
        )}
        <span
          title="Status real das saídas (output.state — issue 18)"
          className={`flex items-center gap-1.5 text-[9px] tracking-[0.1em] uppercase ${
            online ? "text-accent" : "text-dim"
          }`}
        >
          <span aria-hidden>{online ? "●" : "○"}</span>
          {online ? "Saída ativa" : "Sem saída"}
        </span>
        <button
          onClick={onOutputs}
          className="flex h-[34px] cursor-pointer items-center gap-2 rounded-md border border-accent/60 bg-accent/10 px-4 text-[10.5px] font-medium tracking-[0.08em] text-accent uppercase hover:bg-accent/20"
        >
          <span aria-hidden>●</span> Saídas DMX / Rede
        </button>
      </div>

      {showMenu && (
        <ContextMenu
          x={showMenu.x}
          y={showMenu.y}
          items={showItems}
          label="Show"
          onClose={() => setShowMenu(null)}
        />
      )}
    </header>
  );
}

function ModePill({
  active,
  tone = "neutral",
  onClick,
  children,
}: {
  active: boolean;
  tone?: "neutral" | "edit";
  onClick: () => void;
  children: React.ReactNode;
}) {
  const activeClass = tone === "edit" ? "bg-edit/20 text-edit" : "bg-track text-ink";
  return (
    <button
      onClick={onClick}
      className={`h-[26px] cursor-pointer rounded-md px-4 text-[10.5px] font-medium tracking-[0.08em] uppercase ${
        active ? activeClass : "text-dim hover:text-muted"
      }`}
    >
      {children}
    </button>
  );
}