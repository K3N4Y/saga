import { CheckIcon, CopyIcon } from "@phosphor-icons/react";
import { useEffect, useState } from "react";
import {
  bundledLanguages,
  createJavaScriptRegexEngine,
  getSingletonHighlighter,
  type BundledLanguage,
  type ThemedToken,
} from "shiki";

const theme = "github-light";
const engine = createJavaScriptRegexEngine();

function isBundledLanguage(lang: string): lang is BundledLanguage {
  return Object.hasOwn(bundledLanguages, lang);
}

async function highlight(code: string, lang: BundledLanguage) {
  const highlighter = await getSingletonHighlighter({ themes: [theme], langs: [lang], engine });
  return highlighter.codeToTokensBase(code, { lang, theme });
}

export function CodeBlock({ code, lang }: { code: string; lang: string | undefined }) {
  const [lines, setLines] = useState<ThemedToken[][] | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (lang === undefined || !isBundledLanguage(lang)) return;
    let active = true;
    void highlight(code, lang).then((tokens) => {
      if (active) setLines(tokens);
    });
    return () => {
      active = false;
    };
  }, [code, lang]);

  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), 1500);
    return () => clearTimeout(timer);
  }, [copied]);

  return (
    <div className="group relative my-4 rounded-xl border border-ink/10 bg-paper-shade/50">
      {lang && (
        <div className="flex h-9 items-center px-4 font-mono text-xs text-ink/50">{lang}</div>
      )}
      <button
        type="button"
        aria-label={copied ? "Copied" : "Copy code"}
        onClick={() => void navigator.clipboard.writeText(code).then(() => setCopied(true))}
        className={`absolute right-3 rounded-md bg-paper-shade p-1 text-ink/50 opacity-0 transition hover:text-ink focus-visible:opacity-100 group-hover:opacity-100 ${lang ? "top-[7px]" : "top-3"}`}
      >
        {copied ? <CheckIcon size={14} /> : <CopyIcon size={14} />}
      </button>
      <pre
        className={`overflow-x-auto px-4 pb-3 font-mono text-[13px] leading-relaxed ${lang ? "" : "pt-3"}`}
      >
        <code>
          {lines
            ? lines.map((line, lineIndex) => (
                <span key={lineIndex} className="block">
                  {line.map((token, tokenIndex) => (
                    <span key={tokenIndex} style={{ color: token.color }}>
                      {token.content}
                    </span>
                  ))}
                  {line.length === 0 && "\n"}
                </span>
              ))
            : code}
        </code>
      </pre>
    </div>
  );
}
