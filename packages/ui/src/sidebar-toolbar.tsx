import {
  CheckIcon,
  FolderIcon,
  MagnifyingGlassIcon,
  NotePencilIcon,
  PlusIcon,
  StackIcon,
} from "@phosphor-icons/react";
import { useRef, useState } from "react";
import { ProjectLogo } from "./project-logo";

const filterMenuId = "project-filter-menu";

export function SidebarToolbar({
  projects,
  projectFilter,
  onProjectFilterChange,
  onNewThread,
}: {
  projects: ReadonlyArray<string>;
  projectFilter: string | null;
  onProjectFilterChange: (project: string | null) => void;
  onNewThread: () => void;
}) {
  const [query, setQuery] = useState("");
  const searchRef = useRef<HTMLInputElement>(null);
  const normalizedQuery = query.trim().toLowerCase();
  const options: ReadonlyArray<{ value: string | null; label: string }> = [
    { value: null, label: "All projects" },
    ...projects
      .filter((project) => project.toLowerCase().includes(normalizedQuery))
      .map((project) => ({ value: project, label: project })),
  ];

  return (
    <div className="flex items-center gap-1 px-3 pt-14">
      <label className="flex h-8 min-w-0 flex-1 items-center gap-2 rounded-lg bg-ink/5 px-2.5 text-ink/60 shadow-xs">
        <MagnifyingGlassIcon size={16} className="shrink-0" />
        <input
          type="search"
          placeholder="Search"
          className="min-w-0 flex-1 bg-transparent text-sm text-ink outline-none placeholder:text-ink/50"
        />
      </label>
      <button
        type="button"
        aria-label="Filter by project"
        popoverTarget={filterMenuId}
        className="rounded-md p-1.5 text-ink/60 transition-colors [anchor-name:--project-filter] hover:bg-ink/5 hover:text-ink"
      >
        {projectFilter === null ? (
          <FolderIcon size={18} />
        ) : (
          <ProjectLogo name={projectFilter} size={18} />
        )}
      </button>
      <button
        type="button"
        aria-label="New thread"
        onClick={onNewThread}
        className="rounded-md p-1.5 text-ink/60 transition-colors hover:bg-ink/5 hover:text-ink"
      >
        <NotePencilIcon size={18} />
      </button>
      <div
        id={filterMenuId}
        popover="auto"
        role="menu"
        onToggle={(event) => {
          if (event.newState === "open") searchRef.current?.focus();
          else setQuery("");
        }}
        className="m-0 mt-1 inset-auto min-w-48 rounded-xl bg-paper p-1 text-sm text-ink shadow-lg ring-1 ring-ink/10 [position-anchor:--project-filter] [position-area:bottom_span-right]"
      >
        <label className="mb-1 flex h-8 items-center gap-2 rounded-lg bg-ink/5 px-2.5 text-ink/60">
          <MagnifyingGlassIcon size={14} className="shrink-0" />
          <input
            ref={searchRef}
            type="search"
            placeholder="Search projects"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            className="min-w-0 flex-1 bg-transparent text-sm text-ink outline-none placeholder:text-ink/50"
          />
        </label>
        {options.map(({ value, label }) => (
          <button
            key={label}
            type="button"
            role="menuitemradio"
            aria-checked={value === projectFilter}
            popoverTarget={filterMenuId}
            popoverTargetAction="hide"
            onClick={() => onProjectFilterChange(value)}
            className="flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 text-left outline-none hover:bg-ink/5 focus-visible:bg-ink/5"
          >
            {value === null ? (
              <StackIcon size={16} className="text-ink/60" />
            ) : (
              <ProjectLogo name={value} size={16} />
            )}
            <span className="min-w-0 flex-1 truncate">{label}</span>
            {value === projectFilter && (
              <CheckIcon size={14} className="text-ink/60" />
            )}
          </button>
        ))}
        <div className="my-1 h-px bg-ink/10" />
        <button
          type="button"
          role="menuitem"
          className="flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 text-left text-ink/70 outline-none hover:bg-ink/5 hover:text-ink focus-visible:bg-ink/5"
        >
          <PlusIcon size={16} />
          Add project
        </button>
      </div>
    </div>
  );
}
