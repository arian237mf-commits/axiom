import { marked } from "marked";
import DOMPurify from "dompurify";
import katex from "katex";
import "katex/dist/katex.min.css";

export default function Markdown({ text }: { text: string }) {
  const parts = text.split(/(\$\$[\s\S]+?\$\$|\$[^$\n]+?\$)/g);
  return (
    <div className="markdown">
      {parts.map((s, i) => {
        if (i % 2 === 0) {
          const html = marked.parse(s, { async: false });
          return (
            <span
              key={i}
              dangerouslySetInnerHTML={{
                __html: DOMPurify.sanitize(html, {
                  ALLOWED_TAGS: [
                    "p",
                    "em",
                    "strong",
                    "ol",
                    "ul",
                    "li",
                    "pre",
                    "code",
                    "blockquote",
                    "br",
                    "h1",
                    "h2",
                    "h3",
                    "hr",
                    "table",
                    "thead",
                    "tbody",
                    "tr",
                    "td",
                    "th",
                  ],
                  ALLOWED_ATTR: [],
                }),
              }}
            />
          );
        }
        const d = s.startsWith("$$");
        const math = katex.renderToString(s.slice(d ? 2 : 1, d ? -2 : -1), {
          trust: false,
          throwOnError: false,
          displayMode: d,
          maxExpand: 500,
          maxSize: 20,
        });
        return (
          <bdi dir="ltr" key={i} dangerouslySetInnerHTML={{ __html: math }} />
        );
      })}
    </div>
  );
}
