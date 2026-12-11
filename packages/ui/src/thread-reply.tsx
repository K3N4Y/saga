import { ArrowBendDownLeftIcon, PlusIcon } from "@phosphor-icons/react";
import { ModelPicker } from "./model-picker";

export function ThreadReply() {
  return (
    <div className="mx-auto flex w-full max-w-3xl shrink-0 flex-col px-4">
      <div className="flex h-11 items-center gap-3 rounded-2xl border border-ink/10 bg-paper-shade/50 px-4 text-ink/50 transition-colors focus-within:border-ink/20">
        <button type="button" aria-label="Attach" className="transition-colors hover:text-ink">
          <PlusIcon size={16} />
        </button>
        <input
          type="text"
          placeholder="Reply"
          className="min-w-0 flex-1 bg-transparent text-base text-ink caret-ink outline-none placeholder:text-ink/45"
        />
        <button type="button" aria-label="Send" className="transition-colors hover:text-ink">
          <ArrowBendDownLeftIcon size={18} />
        </button>
      </div>
      <footer className="flex h-11 items-center justify-end px-1 text-xs text-ink/50">
        <ModelPicker />
      </footer>
    </div>
  );
}
