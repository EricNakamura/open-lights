//! SETUP · patch — esqueleto do S0; Library/patch/régua chegam no S3 (issue 08)
//! e os modais no S4 (issue 09).

export function SetupScreen({ onBack }: { onBack: () => void }) {
  return (
    <div className="flex h-full flex-col bg-app font-ui text-ink">
      <header className="flex h-[60px] shrink-0 items-center gap-3 border-b border-line bg-surface px-4">
        <button
          onClick={onBack}
          className="h-[34px] cursor-pointer rounded-md border border-accent/60 px-4 text-[10.5px] font-medium tracking-[0.08em] text-accent uppercase hover:bg-accent/10"
        >
          ← Voltar ao show
        </button>
      </header>
      <div className="min-h-0 flex-1" />
    </div>
  );
}
