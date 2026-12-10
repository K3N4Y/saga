import { SidebarSimpleIcon } from "@phosphor-icons/react";
import { useState, type ReactNode } from "react";

export function Sidebar({ children }: { children?: ReactNode }) {
  const [open, setOpen] = useState(true);

  return (
    <div data-open={open} className="peer relative h-full shrink-0">
      <button
        type="button"
        aria-label={open ? "Close sidebar" : "Open sidebar"}
        aria-expanded={open}
        onClick={() => setOpen(!open)}
        className="absolute top-3 left-3 z-10 rounded-md p-1.5 text-ink/60 transition-colors hover:bg-ink/5 hover:text-ink"
      >
        <SidebarSimpleIcon size={20} />
      </button>
      <aside
        className={`relative flex h-full flex-col overflow-hidden bg-paper-shade text-ink after:pointer-events-none after:absolute after:inset-y-0 after:right-0 after:w-4 after:bg-linear-to-l after:from-ink/5 after:to-transparent ${open ? "w-[260px]" : "w-0"}`}
      >
        {children}
      </aside>
    </div>
  );
}
