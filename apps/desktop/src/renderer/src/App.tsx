import { Sidebar } from "@saga/ui/sidebar";
import { SidebarCard } from "@saga/ui/sidebar-card";
import { SidebarToolbar } from "@saga/ui/sidebar-toolbar";
import { ThreadComposer } from "@saga/ui/thread-composer";
import { ThreadMessages, type ThreadMessage } from "@saga/ui/thread-messages";
import { ThreadReply } from "@saga/ui/thread-reply";
import { Topbar } from "@saga/ui/topbar";
import { useState } from "react";
import { demoMessages } from "./demo-messages";

type Thread = {
  id: string;
  project: string;
  title: string;
  messages: ReadonlyArray<ThreadMessage>;
};

const threads: ReadonlyArray<Thread> = [
  {
    id: "saga-design",
    project: "Saga",
    title: "How is the new design going?",
    messages: demoMessages,
  },
  { id: "atlas-auth", project: "Atlas", title: "Fix flaky auth tests in CI", messages: [] },
];

const projects = [...new Set(threads.map((thread) => thread.project))];

export function App() {
  const [selectedId, setSelectedId] = useState(threads[0]!.id);
  const [drafting, setDrafting] = useState(false);
  const [projectFilter, setProjectFilter] = useState<string | null>(null);
  const selected = threads.find((thread) => thread.id === selectedId)!;

  function select(id: string) {
    setSelectedId(id);
    setDrafting(false);
  }

  return (
    <div className="flex h-screen bg-paper text-ink antialiased">
      <Sidebar>
        <SidebarToolbar
          projects={projects}
          projectFilter={projectFilter}
          onProjectFilterChange={setProjectFilter}
          onNewThread={() => setDrafting(true)}
        />
        <div className="flex flex-col gap-1 overflow-y-auto px-3 pt-3">
          {threads
            .filter((thread) => projectFilter === null || thread.project === projectFilter)
            .map((thread) => (
              <SidebarCard
                key={thread.id}
                project={thread.project}
                title={thread.title}
                selected={!drafting && thread.id === selectedId}
                onSelect={() => select(thread.id)}
              />
            ))}
        </div>
      </Sidebar>
      <main className="flex min-w-0 flex-1 flex-col peer-data-[open=false]:pl-10">
        <Topbar project={selected.project} title={drafting ? "New thread" : selected.title} />
        {drafting ? (
          <ThreadComposer project={selected.project} branch="main" />
        ) : (
          <>
            <ThreadMessages messages={selected.messages} />
            <ThreadReply />
          </>
        )}
      </main>
    </div>
  );
}
