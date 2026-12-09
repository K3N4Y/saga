import { Sidebar } from "@saga/ui/sidebar";
import { SidebarToolbar } from "@saga/ui/sidebar-toolbar";

export function App() {
  return (
    <div className="flex h-screen bg-paper text-ink antialiased">
      <Sidebar>
        <SidebarToolbar />
      </Sidebar>
      <main className="flex-1" />
    </div>
  );
}
