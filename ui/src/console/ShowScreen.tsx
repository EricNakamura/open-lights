//! SHOW · LIVE — pools à esquerda, workspace com a grade de cenas e bancadas,
//! barra de status. Esqueleto do S0; o conteúdo chega no S1 (issue 03).

import { useConsole } from "./ConsoleContext";
import { StatusBar } from "./StatusBar";

export function ShowScreen() {
  const { blind } = useConsole();
  return (
    <div className="flex h-full min-h-0">
      <aside className="w-[280px] shrink-0 border-r border-line bg-surface">
        {/* S1: pools GRUPOS / CORES / POSIÇÕES & EFEITOS */}
      </aside>
      <section className="flex min-w-0 flex-1 flex-col">
        <div className="min-h-0 flex-1" />
        {/* S1: grade PLAYBACK e BANCADAS · FADERS */}
        <StatusBar
          message={
            blind ? "BLIND ATIVO · NADA VAI PARA A SAÍDA DMX" : "NENHUM APARELHO SELECIONADO"
          }
          count={blind ? "SAÍDA CONGELADA" : "0 SELECIONADOS"}
          tone={blind ? "blind" : "normal"}
        />
      </section>
    </div>
  );
}
