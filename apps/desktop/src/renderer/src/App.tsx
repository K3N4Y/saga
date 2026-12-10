import { Sidebar } from "@saga/ui/sidebar";
import { SidebarCard } from "@saga/ui/sidebar-card";
import { SidebarToolbar } from "@saga/ui/sidebar-toolbar";

export function App() {
  return (
    <div className="flex h-screen bg-paper text-ink antialiased">
      <Sidebar>
        <SidebarToolbar />
        <div className="px-3 pt-3">
          <SidebarCard project="Saga" title="How is the new design going?" />
        </div>
      </Sidebar>
      <main className="flex-1" />
    </div>
  );
}
