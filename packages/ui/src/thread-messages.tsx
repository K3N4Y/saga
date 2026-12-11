import { Markdown } from "./markdown";
import { UserMessage } from "./user-message";

export type ThreadMessage = { role: "user" | "assistant"; content: string };

export function ThreadMessages({ messages }: { messages: ReadonlyArray<ThreadMessage> }) {
  return (
    <div className="min-h-0 flex-1 overflow-y-auto px-4">
      <div className="mx-auto flex w-full max-w-3xl flex-col gap-8 py-6">
        {messages.map((message, index) =>
          message.role === "user" ? (
            <UserMessage key={index}>{message.content}</UserMessage>
          ) : (
            <Markdown key={index}>{message.content}</Markdown>
          ),
        )}
      </div>
    </div>
  );
}
