import { createElement, type JSX } from "react";
import ReactMarkdown, {
  defaultUrlTransform,
  type Components,
  type ExtraProps,
} from "react-markdown";
import remarkGfm from "remark-gfm";
import { CodeBlock } from "./code-block";
import { rehypeNumericColumns } from "./rehype-numeric-columns";

type Tag = keyof JSX.IntrinsicElements;
type MarkdownProps<T extends Tag> = JSX.IntrinsicElements[T] & ExtraProps;

function withoutNode<T extends Tag>(props: MarkdownProps<T>): JSX.IntrinsicElements[T] {
  const rest = { ...props };
  delete rest.node;
  return rest;
}

function styled<T extends Tag>(tag: T, className: string) {
  return (props: MarkdownProps<T>) =>
    createElement(tag, {
      ...withoutNode(props),
      className: props.className ? `${className} ${props.className}` : className,
    });
}

const linkClass =
  "text-[#2f6fd6] underline decoration-[#2f6fd6]/30 underline-offset-2 transition-colors hover:decoration-[#2f6fd6]";

const components: Components = {
  h1: styled("h1", "mt-6 mb-3 text-2xl font-semibold tracking-tight first:mt-0"),
  h2: styled("h2", "mt-6 mb-2.5 text-xl font-semibold tracking-tight first:mt-0"),
  h3: styled("h3", "mt-5 mb-2 text-lg font-semibold first:mt-0"),
  h4: styled("h4", "mt-4 mb-2 text-base font-semibold first:mt-0"),
  h5: styled("h5", "mt-4 mb-2 text-sm font-semibold first:mt-0"),
  h6: styled("h6", "mt-4 mb-2 text-sm font-semibold text-ink/60 first:mt-0"),
  p: styled("p", "my-3 first:mt-0 last:mb-0"),
  a: (props) => (
    <a {...withoutNode<"a">(props)} target="_blank" rel="noreferrer" className={linkClass} />
  ),
  strong: styled("strong", "font-semibold"),
  del: styled("del", "text-ink/50"),
  ul: styled(
    "ul",
    "my-3 list-disc pl-6 first:mt-0 last:mb-0 [&.contains-task-list]:list-none [&.contains-task-list]:pl-1",
  ),
  ol: styled("ol", "my-3 list-decimal pl-6 first:mt-0 last:mb-0"),
  li: styled(
    "li",
    "my-1 pl-1 marker:text-ink/40 [&>input]:mr-2 [&>input]:accent-ink [&>ol]:my-1 [&>ul]:my-1",
  ),
  blockquote: styled("blockquote", "my-3 border-l-2 border-ink/15 pl-4 text-ink/65"),
  hr: styled("hr", "my-6 border-ink/10"),
  code: styled("code", "rounded-md bg-ink/6 px-1.5 py-0.5 font-mono text-[0.85em] text-ink/90"),
  pre: ({ node }) => {
    const code = node?.children[0];
    if (code?.type !== "element") return null;
    const classes = code.properties["className"];
    const lang = Array.isArray(classes)
      ? classes
          .map(String)
          .find((name) => name.startsWith("language-"))
          ?.slice("language-".length)
      : undefined;
    const text = code.children
      .map((child) => (child.type === "text" ? child.value : ""))
      .join("")
      .replace(/\n$/, "");
    return <CodeBlock code={text} lang={lang} />;
  },
  table: (props) => (
    <div className="my-4 overflow-x-auto rounded-xl border border-ink/15">
      <table
        {...withoutNode<"table">(props)}
        className="w-full border-collapse text-sm tabular-nums"
      />
    </div>
  ),
  thead: styled("thead", "border-b border-ink/15 bg-paper-shade"),
  tr: styled("tr", "border-b border-ink/15 last:border-b-0"),
  th: styled("th", "border-r border-ink/15 px-4 py-3 text-left font-medium last:border-r-0"),
  td: styled("td", "border-r border-ink/15 px-4 py-3 last:border-r-0"),
  img: styled("img", "my-4 max-w-full rounded-xl"),
};

export function Markdown({ children }: { children: string }) {
  return (
    <div className="text-[15px] leading-7 text-ink">
      <ReactMarkdown
        remarkPlugins={[remarkGfm]}
        rehypePlugins={[rehypeNumericColumns]}
        components={components}
        urlTransform={(url) => (url.startsWith("data:image/") ? url : defaultUrlTransform(url))}
      >
        {children}
      </ReactMarkdown>
    </div>
  );
}
