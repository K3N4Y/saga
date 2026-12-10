export function Topbar({ project, title }: { project: string; title: string }) {
  return (
    <header className="flex h-14 shrink-0 items-center gap-3 px-4 text-sm">
      <span className="max-w-48 shrink-0 truncate text-ink/50">{project}</span>
      <span aria-hidden className="text-ink/30">
        /
      </span>
      <h1 className="min-w-0 truncate text-ink">{title}</h1>
    </header>
  );
}
