import { Claude } from "@lobehub/icons";
import { CheckIcon, ClockIcon } from "@phosphor-icons/react";
import { ProjectLogo } from "./project-logo";

export function SidebarCard({ project, title }: { project: string; title: string }) {
  return (
    <div className="group flex flex-col gap-1.5 rounded-xl bg-paper px-3 py-2.5 shadow-xs">
      <div className="flex items-center gap-3 text-sm text-ink/50">
        <span className="flex min-w-0 flex-1 items-center gap-2">
          <ProjectLogo name={project} size={16} />
          <span className="truncate">{project}</span>
        </span>
        <button
          type="button"
          aria-label="Snooze"
          className="opacity-0 transition group-focus-within:opacity-100 group-hover:opacity-100 hover:text-ink"
        >
          <ClockIcon size={16} />
        </button>
        <button
          type="button"
          className="flex items-center gap-1 opacity-0 transition group-focus-within:opacity-100 group-hover:opacity-100 hover:text-ink"
        >
          <CheckIcon size={14} />
          Settle
        </button>
      </div>
      <div className="flex items-center gap-3">
        <p className="min-w-0 flex-1 truncate text-sm font-medium text-ink">{title}</p>
        <Claude.Color size={16} />
      </div>
    </div>
  );
}
