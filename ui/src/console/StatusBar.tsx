//! Barra de status do console (drawer colapsado da referência): mensagem à
//! esquerda, contagem à direita; variante vermelha no blind.

export function StatusBar({
  message,
  count,
  tone = "normal",
}: {
  message: string;
  count?: string;
  tone?: "normal" | "blind";
}) {
  const blind = tone === "blind";
  return (
    <div className="flex h-[24px] shrink-0 items-center justify-between border-t border-line bg-field-alt px-3 font-mono text-[10px] tracking-wide">
      <span className={blind ? "text-danger" : "text-dim"}>{message}</span>
      {count && <span className={blind ? "text-danger" : "text-dim"}>{count}</span>}
    </div>
  );
}
