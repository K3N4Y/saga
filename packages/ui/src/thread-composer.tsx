import { Claude } from "@lobehub/icons";
import {
  ArrowsOutSimpleIcon,
  CaretDownIcon,
  CaretUpIcon,
  GitBranchIcon,
} from "@phosphor-icons/react";
import { ProjectLogo } from "./project-logo";

export function ThreadComposer({ project, branch }: { project: string; branch: string }) {
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex flex-1 justify-center overflow-y-auto px-6 pt-[18vh]">
        <div className="flex w-full max-w-2xl flex-col gap-4">
          <div className="flex items-center gap-3 text-sm text-ink/50">
            <span className="flex items-center gap-2">
              <ProjectLogo name={project} size={16} />
              {project}
            </span>
            <button type="button" aria-label="Expand" className="transition-colors hover:text-ink">
              <ArrowsOutSimpleIcon size={14} />
            </button>
            <button
              type="button"
              className="flex items-center gap-1 transition-colors hover:text-ink"
            >
              <GitBranchIcon size={14} />
              {branch}
              <CaretDownIcon size={10} />
            </button>
          </div>
          <textarea
            autoFocus
            rows={6}
            placeholder="What should Claude do?"
            className="w-full resize-none bg-transparent text-base text-ink caret-ink outline-none placeholder:text-ink/35"
          />
        </div>
      </div>
      <footer className="flex h-11 shrink-0 items-center justify-end gap-4 px-4 text-xs text-ink/50">
        <button type="button" className="transition-colors hover:text-ink">
          Auto review
        </button>
        <button
          type="button"
          className="flex items-center gap-1.5 transition-colors hover:text-ink"
        >
          <Claude.Color size={14} />
          Claude · Opus 5.5 · High
          <CaretUpIcon size={10} />
        </button>
      </footer>
    </div>
  );
}
