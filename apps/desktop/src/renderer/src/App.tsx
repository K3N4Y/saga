import { Sidebar } from "@saga/ui/sidebar";

export function App() {
  return (
    <div className="flex h-screen bg-paper text-ink antialiased">
      <Sidebar />
      <main className="flex-1" />
    </div>
  );
}
