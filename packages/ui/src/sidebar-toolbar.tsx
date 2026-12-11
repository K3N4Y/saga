import {
  FolderIcon,
  MagnifyingGlassIcon,
  NotePencilIcon,
  type Icon,
} from "@phosphor-icons/react";

export function SidebarToolbar({ onNewThread }: { onNewThread: () => void }) {
  const actions: ReadonlyArray<{ label: string; icon: Icon; onClick?: () => void }> = [
    { label: "New folder", icon: FolderIcon },
    { label: "New thread", icon: NotePencilIcon, onClick: onNewThread },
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
      {actions.map(({ label, icon: ActionIcon, onClick }) => (
        <button
          key={label}
          type="button"
          aria-label={label}
          onClick={onClick}
          className="rounded-md p-1.5 text-ink/60 transition-colors hover:bg-ink/5 hover:text-ink"
        >
          <ActionIcon size={18} />
        </button>
      ))}
    </div>
  );
}
