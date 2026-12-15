use crate::grammar::{Alignment, Block, Document, Inline, ListItem, TableCell};
use crate::render::RenderOptions;
use crate::transform::extract_plain_text;

pub fn render_html(doc: &Document) -> String {
    render_html_with_options(doc, &RenderOptions::default())
}

pub fn render_html_with_options(doc: &Document, options: &RenderOptions) -> String {
    let mut renderer = HtmlRenderer::new(options.clone());
    renderer.render_document(doc);
    renderer.finish()
}

pub struct HtmlRenderer {
    out: String,
    options: RenderOptions,
}

impl HtmlRenderer {
    pub fn new(options: RenderOptions) -> Self {
        Self {
            out: String::with_capacity(4096),
            options,
        }
    }

    pub fn render_document(&mut self, doc: &Document) {
        self.render_blocks(&doc.blocks);
    }

    pub fn finish(self) -> String {
        self.out
    }

    fn render_blocks(&mut self, blocks: &[Block]) {
        for block in blocks {
            self.render_block(block);
        }
    }

    fn render_block(&mut self, block: &Block) {
        match block {
            Block::BlockQuote(children) => {
                self.out.push_str("<blockquote>\n");
                self.render_blocks(children);
                self.out.push_str("</blockquote>\n");
            }
            Block::Callout {
                kind,
                title,
                children,
            } => {
                self.out.push_str("<div class=\"callout callout-");
                escape_html(&mut self.out, kind);
                self.out.push_str("\">\n<div class=\"callout-title\">");
                match title {
                    Some(t) => escape_html(&mut self.out, t),
                    None => escape_html(&mut self.out, default_callout_label(kind)),
                }
                self.out.push_str("</div>\n<div class=\"callout-body\">\n");
                self.render_blocks(children);
                self.out.push_str("</div>\n</div>\n");
            }
            Block::List {
                ordered,
                start,
                tight,
                items,
            } => {
                if *ordered {
                    if *start == 1 {
                        self.out.push_str("<ol>\n");
                    } else {
                        self.out.push_str(&format!("<ol start=\"{}\">\n", start));
                    }
                } else {
                    self.out.push_str("<ul>\n");
                }

                for item in items {
                    self.render_list_item(item, *tight);
                }

                if *ordered {
                    self.out.push_str("</ol>\n");
                } else {
                    self.out.push_str("</ul>\n");
                }
            }
            Block::Heading { level, id, inlines } => {
                let tag = (*level).clamp(1, 6);
                self.out.push_str(&format!("<h{}", tag));
                if let Some(slug) = id {
                    self.out.push_str(" id=\"");
                    escape_html(&mut self.out, slug);
                    self.out.push('"');
                }
                self.out.push('>');
                self.render_inlines(inlines);
                self.out.push_str(&format!("</h{}>\n", tag));
            }
            Block::ThematicBreak => {
                self.out.push_str("<hr />\n");
            }
            Block::CodeBlock { info, literal } => {
                self.out.push_str("<pre><code");
                if let Some(info_str) = info {
                    if let Some(lang) = info_str.split_whitespace().next() {
                        self.out.push_str(" class=\"language-");
                        escape_html(&mut self.out, lang);
                        self.out.push('"');
                    }
                }
                self.out.push('>');
                escape_html(&mut self.out, literal);
                if !literal.is_empty() && !literal.ends_with('\n') {
                    self.out.push('\n');
                }
                self.out.push_str("</code></pre>\n");
            }
            Block::DisplayMath { literal } => {
                // 使用 \[...\] 并对内部 HTML 元字符（如 align 环境里的 &）做转义
                self.out.push_str("<div class=\"math-display\">\\[\n");
                escape_html(&mut self.out, literal);
                self.out.push_str("\n\\]</div>\n");
            }
            Block::Table {
                alignments,
                head,
                rows,
            } => {
                self.render_table(alignments, head, rows);
            }
            Block::Paragraph(inlines) => {
                self.out.push_str("<p>");
                self.render_inlines(inlines);
                self.out.push_str("</p>\n");
            }
            Block::Custom {
                kind,
                attrs,
                children,
            } => {
                self.out.push_str("<div class=\"custom-");
                escape_html(&mut self.out, kind);
                self.out.push('"');
                for (k, v) in attrs {
                    if is_safe_attr_name(k) {
                        self.out.push_str(" data-");
                        self.out.push_str(k);
                        self.out.push_str("=\"");
                        escape_html(&mut self.out, v);
                        self.out.push('"');
                    }
                }
                self.out.push_str(">\n");
                self.render_blocks(children);
                self.out.push_str("</div>\n");
            }
        }
    }

    fn render_list_item(&mut self, item: &ListItem, tight: bool) {
        self.out.push_str("<li>");
        if tight {
            for (idx, child) in item.blocks.iter().enumerate() {
                match child {
                    Block::Paragraph(inlines) => {
                        if idx > 0 {
                            self.out.push('\n');
                        }
                        self.render_inlines(inlines);
                    }
                    other => {
                        if idx == 0 || !self.out.ends_with('\n') {
                            self.out.push('\n');
                        }
                        self.render_block(other);
                    }
                }
            }
            self.out.push_str("</li>\n");
        } else {
            if !item.blocks.is_empty() {
                self.out.push('\n');
                self.render_blocks(&item.blocks);
            }
            self.out.push_str("</li>\n");
        }
    }

    fn render_table(
        &mut self,
        alignments: &[Alignment],
        head: &[TableCell],
        rows: &[Vec<TableCell>],
    ) {
        self.out.push_str("<div class=\"table-wrap\">\n<table>\n<thead>\n<tr>\n");
        for (i, cell) in head.iter().enumerate() {
            self.out.push_str("<th");
            self.write_align_attr(alignments.get(i).copied().unwrap_or(Alignment::None));
            self.out.push('>');
            self.render_inlines(&cell.inlines);
            self.out.push_str("</th>\n");
        }
        self.out.push_str("</tr>\n</thead>\n");

        if !rows.is_empty() {
            self.out.push_str("<tbody>\n");
            for row in rows {
                self.out.push_str("<tr>\n");
                for (i, cell) in row.iter().enumerate() {
                    self.out.push_str("<td");
                    self.write_align_attr(alignments.get(i).copied().unwrap_or(Alignment::None));
                    self.out.push('>');
                    self.render_inlines(&cell.inlines);
                    self.out.push_str("</td>\n");
                }
                self.out.push_str("</tr>\n");
            }
            self.out.push_str("</tbody>\n");
        }
        self.out.push_str("</table>\n</div>\n");
    }

    fn write_align_attr(&mut self, align: Alignment) {
        match align {
            Alignment::None => {}
            Alignment::Left => self.out.push_str(" style=\"text-align: left;\""),
            Alignment::Center => self.out.push_str(" style=\"text-align: center;\""),
            Alignment::Right => self.out.push_str(" style=\"text-align: right;\""),
        }
    }

    fn render_inlines(&mut self, inlines: &[Inline]) {
        for inline in inlines {
            self.render_inline(inline);
        }
    }

    fn render_inline(&mut self, inline: &Inline) {
        match inline {
            Inline::Text(text) => escape_html(&mut self.out, text),
            Inline::CodeSpan(code) => {
                self.out.push_str("<code>");
                escape_html(&mut self.out, code);
                self.out.push_str("</code>");
            }
            Inline::InlineMath(math) => {
                self.out.push_str("<span class=\"math-inline\">\\(");
                escape_html(&mut self.out, math);
                self.out.push_str("\\)</span>");
            }
            Inline::Emphasis(children) => {
                self.out.push_str("<em>");
                self.render_inlines(children);
                self.out.push_str("</em>");
            }
            Inline::Strong(children) => {
                self.out.push_str("<strong>");
                self.render_inlines(children);
                self.out.push_str("</strong>");
            }
            Inline::Strikethrough(children) => {
                self.out.push_str("<del>");
                self.render_inlines(children);
                self.out.push_str("</del>");
            }
            Inline::Link {
                dest,
                title,
                children,
            } => {
                self.out.push_str("<a href=\"");
                let safe = if self.options.sanitize_urls {
                    sanitize_url(dest)
                } else {
                    dest.as_str()
                };
                escape_html(&mut self.out, safe);
                self.out.push('"');
                if let Some(t) = title {
                    self.out.push_str(" title=\"");
                    escape_html(&mut self.out, t);
                    self.out.push('"');
                }
                self.out.push('>');
                self.render_inlines(children);
                self.out.push_str("</a>");
            }
            Inline::Image { dest, title, alt } => {
                self.out.push_str("<img src=\"");
                let safe = if self.options.sanitize_urls {
                    sanitize_url(dest)
                } else {
                    dest.as_str()
                };
                escape_html(&mut self.out, safe);
                self.out.push_str("\" alt=\"");
                let alt_text = extract_plain_text(alt);
                escape_html(&mut self.out, &alt_text);
                self.out.push('"');
                if let Some(t) = title {
                    self.out.push_str(" title=\"");
                    escape_html(&mut self.out, t);
                    self.out.push('"');
                }
                self.out.push_str(" />");
            }
            Inline::SoftBreak => {
                if self.options.hard_breaks {
                    self.out.push_str("<br />\n");
                } else {
                    self.out.push('\n');
                }
            }
            Inline::HardBreak => {
                self.out.push_str("<br />\n");
            }
        }
    }
}

pub fn escape_html(out: &mut String, input: &str) {
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
}

fn sanitize_url(url: &str) -> &str {
    let trimmed = url.trim();
    let cleaned: String = trimmed
        .chars()
        .filter(|c| !c.is_control() && !c.is_whitespace())
        .collect();
    let lower = cleaned.to_ascii_lowercase();
    if let Some(colon) = lower.find(':') {
        let scheme = &lower[..colon];
        if !scheme.contains('/') && !scheme.contains('?') && !scheme.contains('#') {
            let allowed = matches!(scheme, "http" | "https" | "mailto" | "tel" | "ftp")
                || lower.starts_with("data:image/");
            if !allowed {
                return "";
            }
        }
    }
    trimmed
}

fn is_safe_attr_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn default_callout_label(kind: &str) -> &str {
    match kind {
        "tip" => "Tip",
        "warning" => "Warning",
        "note" => "Note",
        "important" => "Important",
        "caution" => "Caution",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;
    use crate::transform::Pipeline;
    #[test]
    fn test_escaping_and_xss_url_sanitization() {
        let md = "文本 `<script>a&b</script>` 与 [恶意](javascript:alert(1)) 与 [安全](https://example.com \"a&b\")";
        let mut doc = parse(md);
        Pipeline::default_blog().run(&mut doc);
        let html = render_html(&doc);
        assert!(html.contains("<code>&lt;script&gt;a&amp;b&lt;/script&gt;</code>"));
        assert!(html.contains("<a href=\"\">恶意</a>"));
        assert!(html.contains("<a href=\"https://example.com\" title=\"a&amp;b\">安全</a>"));
    }
    #[test]
    fn test_mathjax_escaping_and_tight_vs_loose_list() {
        let md = "\
- 第一项 $a < b$
- 第二项

$$
E &\\to T
$$
";
        let mut doc = parse(md);
        Pipeline::default_blog().run(&mut doc);
        let html = render_html(&doc);
        assert!(html.contains("<li>第一项 <span class=\"math-inline\">\\(a &lt; b\\)</span></li>"));
        assert!(html.contains("<li>第二项</li>"));
        assert!(html.contains("<div class=\"math-display\">\\[\nE &amp;\\to T\n\\]</div>"));
    }
    #[test]
    fn test_callout_and_table_rendering() {
        let md = "\
> [!tip]
>
> | 编号 | 规则 |
> | :--: | ---: |
> | 1 | $L\\to E$ |
";
        let mut doc = parse(md);
        Pipeline::default_blog().run(&mut doc);
        let html = render_html(&doc);
        assert!(html.contains("<div class=\"callout callout-tip\">"));
        assert!(html.contains("<div class=\"callout-title\">Tip</div>"));
        assert!(html.contains("<th style=\"text-align: center;\">编号</th>"));
        assert!(html.contains("<th style=\"text-align: right;\">规则</th>"));
    }
}