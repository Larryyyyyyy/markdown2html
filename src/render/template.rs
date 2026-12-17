use crate::grammar::{Document, TocEntry};
use crate::render::html::{escape_html, render_html_with_options};
use crate::render::RenderOptions;

pub fn render_full_page(doc: &Document, page_title: &str, options: &RenderOptions) -> String {
    let body_html = render_html_with_options(doc, options);
    let mut escaped_title = String::new();
    escape_html(&mut escaped_title, page_title);
    let toc_html = if options.render_toc && !doc.meta.toc.is_empty() {
        render_toc_sidebar(&doc.meta.toc)
    } else {
        String::new()
    };
    let mathjax_script = if doc.meta.has_math {
        MATHJAX_SNIPPET
    } else {
        ""
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>{title}</title>
  <style>{css}</style>
  {mathjax}
</head>
<body>
  <div class="layout">
    {toc}
    <main class="markdown-body">
{body}
    </main>
  </div>
</body>
</html>
"#,
        title = escaped_title,
        css = DEFAULT_CSS,
        mathjax = mathjax_script,
        toc = toc_html,
        body = body_html,
    )
}

fn render_toc_sidebar(entries: &[TocEntry]) -> String {
    let mut out = String::from("<aside class=\"toc\"><div class=\"toc-title\">目录</div><ul>\n");
    for entry in entries {
        let indent_level = entry.level.clamp(1, 6);
        out.push_str(&format!(
            "  <li class=\"toc-l{}\"><a href=\"#",
            indent_level
        ));
        escape_html(&mut out, &entry.id);
        out.push_str("\">");
        escape_html(&mut out, &entry.text);
        out.push_str("</a></li>\n");
    }
    out.push_str("</ul></aside>\n");
    out
}

const MATHJAX_SNIPPET: &str = r#"<script>
window.MathJax = {
  tex: {
    inlineMath: [['\\(', '\\)']],
    displayMath: [['\\[', '\\]']],
    processEscapes: false
  },
  options: {
    skipHtmlTags: ['script', 'noscript', 'style', 'textarea', 'pre', 'code']
  }
};
</script>
<script defer src="https://cdn.jsdelivr.net/npm/mathjax@3/es5/tex-mml-chtml.js"></script>"#;

const DEFAULT_CSS: &str = r#"
:root {
  --bg: #ffffff;
  --fg: #1f2328;
  --muted: #59636e;
  --border: #d0d7de;
  --code-bg: #f6f8fa;
  --accent: #0969da;
  --tip-border: #1a7f37;
  --tip-bg: #dafbe133;
  --warn-border: #9a6700;
  --warn-bg: #fff8c566;
  --important-border: #8250df;
  --important-bg: #fbefff66;
  --caution-border: #cf222e;
  --caution-bg: #ffebe966;
}
* { box-sizing: border-box; }
body {
  margin: 0;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif;
  line-height: 1.7;
  color: var(--fg);
  background: var(--bg);
}
.layout {
  display: flex;
  max-width: 1180px;
  margin: 0 auto;
  padding: 2rem 1.5rem;
  gap: 2.5rem;
}
.toc {
  width: 240px;
  flex-shrink: 0;
  position: sticky;
  top: 1.5rem;
  align-self: flex-start;
  max-height: calc(100vh - 3rem);
  overflow-y: auto;
  border-right: 1px solid var(--border);
  padding-right: 1rem;
  font-size: 0.88rem;
}
.toc-title { font-weight: 600; margin-bottom: 0.6rem; color: var(--fg); }
.toc ul { list-style: none; padding: 0; margin: 0; }
.toc li { margin: 0.25rem 0; }
.toc a { color: var(--muted); text-decoration: none; }
.toc a:hover { color: var(--accent); }
.toc-l2 { padding-left: 0.75rem; }
.toc-l3 { padding-left: 1.5rem; }
.toc-l4 { padding-left: 2.25rem; }
.markdown-body { flex: 1; min-width: 0; }
.markdown-body h1, .markdown-body h2 {
  border-bottom: 1px solid var(--border);
  padding-bottom: 0.3em;
  margin-top: 1.8em;
}
.markdown-body h3 { margin-top: 1.4em; }
.markdown-body p { margin: 0.8em 0; }
.markdown-body blockquote {
  margin: 1rem 0;
  padding: 0.25rem 1rem;
  color: var(--muted);
  border-left: 4px solid var(--border);
}
.callout {
  margin: 1rem 0;
  padding: 0.75rem 1rem;
  border-left: 4px solid var(--accent);
  border-radius: 6px;
  background: var(--code-bg);
}
.callout-tip { border-left-color: var(--tip-border); background: var(--tip-bg); }
.callout-warning { border-left-color: var(--warn-border); background: var(--warn-bg); }
.callout-important { border-left-color: var(--important-border); background: var(--important-bg); }
.callout-caution { border-left-color: var(--caution-border); background: var(--caution-bg); }
.callout-title { font-weight: 700; margin-bottom: 0.4rem; }
.callout-tip .callout-title { color: var(--tip-border); }
.callout-warning .callout-title { color: var(--warn-border); }
.callout-important .callout-title { color: var(--important-border); }
.callout-caution .callout-title { color: var(--caution-border); }
.callout-body > :first-child { margin-top: 0; }
.callout-body > :last-child { margin-bottom: 0; }
.table-wrap { overflow-x: auto; margin: 1rem 0; }
table { border-collapse: collapse; width: 100%; }
th, td { border: 1px solid var(--border); padding: 0.5rem 0.75rem; }
thead th { background: var(--code-bg); font-weight: 600; }
code {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.9em;
  background: var(--code-bg);
  padding: 0.15em 0.35em;
  border-radius: 4px;
}
pre {
  background: var(--code-bg);
  padding: 1rem;
  border-radius: 6px;
  overflow-x: auto;
}
pre code { background: none; padding: 0; }
img { max-width: 100%; height: auto; border-radius: 4px; }
.math-display { overflow-x: auto; margin: 1rem 0; }
@media (max-width: 860px) {
  .layout { flex-direction: column; }
  .toc { position: static; width: 100%; max-height: none; border-right: none; border-bottom: 1px solid var(--border); padding: 0 0 1rem; }
}
"#;