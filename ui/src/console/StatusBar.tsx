//! Barra de status do console (drawer colapsado da referência): mensagem à
//! esquerda, aviso de MIDI e contagem à direita; variante vermelha no blind.

export function StatusBar({
  message,
  count,
  midi,
  tone = "normal",
}: {
  message: string;
  count?: string;
  /// Explica por que o MIDI Learn está desabilitado (sem WebMIDI).
  midi?: string;
  tone?: "normal" | "blind";
}) {
  const blind = tone === "blind";
  return (
    <div className="flex h-[24px] shrink-0 items-center justify-between gap-3 border-t border-line bg-field-alt px-3 font-mono text-[10px] tracking-wide">
      <span className={blind ? "text-danger" : "text-dim"}>{message}</span>
      <span className="flex items-center gap-3">
        {midi && <span className="text-edit uppercase">{midi}</span>}
        {count && <span className={blind ? "text-danger" : "text-dim"}>{count}</span>}
      </span>
    </div>
  );
}
