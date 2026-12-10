import { Sidebar } from "@saga/ui/sidebar";
import { SidebarCard } from "@saga/ui/sidebar-card";
import { SidebarToolbar } from "@saga/ui/sidebar-toolbar";
import { Topbar } from "@saga/ui/topbar";

const project = "Saga";
const title = "How is the new design going?";

export function App() {
  return (
    <div className="flex h-screen bg-paper text-ink antialiased">
      <Sidebar>
        <SidebarToolbar />
        <div className="px-3 pt-3">
          <SidebarCard project={project} title={title} />
        </div>
      </Sidebar>
      <main className="flex min-w-0 flex-1 flex-col peer-data-[open=false]:pl-10">
        <Topbar project={project} title={title} />
      </main>
    </div>
  );
}
