import { Claude } from "@lobehub/icons";
import { CaretUpIcon } from "@phosphor-icons/react";

export function ModelPicker() {
  return (
    <button type="button" className="flex items-center gap-1.5 transition-colors hover:text-ink">
      <Claude.Color size={14} />
      Claude · Opus 5.5 · High
      <CaretUpIcon size={10} />
    </button>
  );
}
