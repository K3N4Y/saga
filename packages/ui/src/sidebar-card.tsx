import { Claude } from "@lobehub/icons";
import { CheckIcon, ClockIcon } from "@phosphor-icons/react";
import { ProjectLogo } from "./project-logo";

export function SidebarCard({
  project,
  title,
  selected,
  onSelect,
}: {
  project: string;
  title: string;
  selected: boolean;
  onSelect: () => void;
}) {
  return (
    <div
      className={`group relative flex flex-col gap-1.5 rounded-xl px-3 py-2.5 transition-colors ${selected ? "bg-paper shadow-xs" : "bg-paper/45 hover:bg-paper/75"}`}
    >
      <div className="flex items-center gap-3 text-sm text-ink/50">
        <span className="flex min-w-0 flex-1 items-center gap-2">
          <ProjectLogo name={project} size={16} />
          <span className="truncate">{project}</span>
        </span>
        <button
          type="button"
          aria-label="Snooze"
          className="relative z-10 opacity-0 transition group-has-[:focus-visible]:opacity-100 group-hover:opacity-100 hover:text-ink"
        >
          <ClockIcon size={16} />
        </button>
        <button
          type="button"
          className="relative z-10 flex items-center gap-1 opacity-0 transition group-has-[:focus-visible]:opacity-100 group-hover:opacity-100 hover:text-ink"
        >
          <CheckIcon size={14} />
          Settle
        </button>
      </div>
      <div className="flex items-center gap-3">
        <button
          type="button"
          aria-current={selected}
          onClick={onSelect}
          className="min-w-0 flex-1 truncate text-left text-sm font-medium text-ink outline-none after:absolute after:inset-0 after:rounded-xl focus-visible:after:ring-2 focus-visible:after:ring-ink/20"
        >
          {title}
        </button>
        <Claude.Color size={16} />
      </div>
    </div>
  );
}
