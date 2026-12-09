import { Sidebar } from "@saga/ui/sidebar";

export function App() {
  return (
    <div className="flex h-screen bg-paper text-ink antialiased">
      <Sidebar />
      <main className="flex-1 p-8">
        <h1 className="text-2xl font-semibold">Saga</h1>
        <p>{window.saga.platform}</p>
      </main>
    </div>
  );
}
