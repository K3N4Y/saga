import type { ThreadMessage } from "@saga/ui/thread-messages";

const markdownShowcase = `# Heading 1
## Heading 2
### Heading 3
#### Heading 4
##### Heading 5
###### Heading 6

A paragraph with **bold**, *italic*, ***bold italic***, ~~strikethrough~~, \`inline code\` and a [link](https://example.com). Autolinks work too: https://github.com.

Line one of a paragraph
continues on the same line, while a trailing backslash\\
forces a hard break.

---

## Lists

- Unordered item
- Another item
  - Nested item
  - Nested with \`code\`
- Last item

1. First step
2. Second step
   1. Sub-step
   2. Another sub-step
3. Third step

- [x] Read the codebase
- [x] Render markdown
- [ ] Wire up the agent

## Blockquote

> The best code is no code at all.
>
> > Nested quotes are supported as well.

## Code

\`\`\`ts
export function greet(name: string): string {
  return \`Hello, \${name}!\`;
}
\`\`\`

\`\`\`bash
bun install && bun run dev
\`\`\`

## Table

| Command | Description | Time |
| :------ | :---------: | ---: |
| \`dev\` | Start the dev server | 1.2s |
| \`build\` | Production build | 14.8s |
| \`typecheck\` | Run \`tsc -b\` | 3.4s |

## Image

![Placeholder](<data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='120'%3E%3Crect width='320' height='120' fill='%23eceae5'/%3E%3Ctext x='160' y='66' font-family='sans-serif' font-size='16' fill='%231f1f1f' text-anchor='middle'%3EImage%3C/text%3E%3C/svg%3E>)
`;

export const demoMessages: ReadonlyArray<ThreadMessage> = [
  { role: "user", content: "How is the new design going?" },
  {
    role: "assistant",
    content:
      "Going well. The sidebar, topbar and composer are done. Next up is **markdown rendering** for agent replies.",
  },
  { role: "user", content: "Show me every markdown element you can render" },
  { role: "assistant", content: markdownShowcase },
  { role: "user", content: "okey quiero que quites el run de abajo a la izquierda" },
  { role: "assistant", content: "Done — removed the `Run` button from the bottom-left corner." },
];
