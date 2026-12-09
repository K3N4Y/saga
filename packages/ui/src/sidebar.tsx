import type { ReactNode } from "react";

export function Sidebar({ children }: { children?: ReactNode }) {
  return (
    <aside className="relative flex h-full w-[260px] shrink-0 flex-col bg-paper-shade text-ink after:pointer-events-none after:absolute after:inset-y-0 after:right-0 after:w-4 after:bg-linear-to-l after:from-ink/5 after:to-transparent">
      {children}
    </aside>
  );
}
