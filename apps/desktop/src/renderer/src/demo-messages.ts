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

\`\`\`tsx
export function Counter() {
  const [count, setCount] = useState(0);

  return <button onClick={() => setCount(count + 1)}>Clicked {count} times</button>;
}
\`\`\`

\`\`\`rust
fn main() {
    let names = vec!["saga", "atlas"];
    for name in &names {
        println!("Hello, {name}!");
    }
}
\`\`\`

\`\`\`python
def fib(n: int) -> int:
    return n if n < 2 else fib(n - 1) + fib(n - 2)
\`\`\`

\`\`\`json
{ "name": "saga", "private": true, "workspaces": ["apps/*"] }
\`\`\`

\`\`\`diff
- const theme = "dark";
+ const theme = "github-light";
\`\`\`

\`\`\`bash
bun install && bun run dev
\`\`\`

\`\`\`
Plain block without a language
\`\`\`

## Table

| Company | Revenue ($B) | Revenue growth (%) | Operating margin (%) | Margin change (bps) |
| --- | --- | --- | --- | --- |
| Visa Inc. | 40.00 | 11.30 | 60.00 | −569 |
| Mastercard Inc. | 32.79 | 16.42 | 57.63 | +231 |
| American Express | 72.20 | 9.50 | n.m. | n.m. |
| PayPal Holdings | 33.17 | 4.32 | 18.28 | +154 |

| Command | Description | Time (s) |
| :------ | :---------: | -------: |
| \`dev\` | Start the dev server | 1.20 |
| \`build\` | Production build | 14.80 |
| \`typecheck\` | Run \`tsc -b\` | 3.40 |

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
