use std::collections::HashMap;

use crate::grammar::{Block, Document, Inline, TocEntry};
use crate::transform::{extract_plain_text, walk_blocks_mut, walk_inlines_mut, AstPass};

pub struct CalloutPass;

impl AstPass for CalloutPass {
    fn name(&self) -> &'static str {
        "callout"
    }

    fn run(&self, doc: &mut Document) {
        walk_blocks_mut(&mut doc.blocks, &mut |block| {
            let Block::BlockQuote(children) = block else {
                return;
            };
            let Some((kind, title, strip_first_para, rest_inlines)) =
                detect_callout_header(children)
            else {
                return;
            };

            let mut new_children = std::mem::take(children);
            if strip_first_para {
                new_children.remove(0);
            } else if let Some(Block::Paragraph(inlines)) = new_children.first_mut() {
                *inlines = rest_inlines;
            }

            *block = Block::Callout {
                kind,
                title,
                children: new_children,
            };
        });
    }
}

fn detect_callout_header(
    children: &[Block],
) -> Option<(String, Option<String>, bool, Vec<Inline>)> {
    let Some(Block::Paragraph(inlines)) = children.first() else {
        return None;
    };
    let Some(Inline::Text(first_text)) = inlines.first() else {
        return None;
    };
    let trimmed = first_text.trim_start();
    let after_open = trimmed.strip_prefix("[!")?;
    let close_idx = after_open.find(']')?;
    let raw_kind = &after_open[..close_idx];
    if raw_kind.is_empty()
        || !raw_kind
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return None;
    }
    let after_close = &after_open[close_idx + 1..];
    if !after_close.is_empty() && !after_close.starts_with(|c: char| c.is_whitespace()) {
        return None;
    }
    let break_pos = inlines
        .iter()
        .position(|n| matches!(n, Inline::SoftBreak | Inline::HardBreak));

    let header_end = break_pos.unwrap_or(inlines.len());
    let mut title_buf = after_close.trim().to_string();
    if header_end > 1 {
        let extra = extract_plain_text(&inlines[1..header_end]);
        let extra_trimmed = extra.trim();
        if !extra_trimmed.is_empty() {
            if !title_buf.is_empty() {
                title_buf.push(' ');
            }
            title_buf.push_str(extra_trimmed);
        }
    }
    let title = if title_buf.is_empty() {
        None
    } else {
        Some(title_buf)
    };
    let kind = raw_kind.to_ascii_lowercase();
    match break_pos {
        None => Some((kind, title, true, Vec::new())),
        Some(pos) => {
            let rest = inlines[pos + 1..].to_vec();
            let strip_first = rest.is_empty();
            Some((kind, title, strip_first, rest))
        }
    }
}

#[derive(Default)]
pub struct AssetPathPass {
    pub base_prefix: Option<String>,
}

impl AssetPathPass {
    pub fn with_prefix(prefix: impl Into<String>) -> Self {
        Self {
            base_prefix: Some(prefix.into()),
        }
    }

    fn normalize_dest(&self, dest: &str) -> String {
        if dest.starts_with("http://")
            || dest.starts_with("https://")
            || dest.starts_with("mailto:")
            || dest.starts_with("data:")
            || dest.starts_with('#')
        {
            return dest.to_string();
        }

        let posix = dest.replace('\\', "/");
        match &self.base_prefix {
            Some(prefix) if !posix.starts_with('/') => {
                let clean_rel = posix.strip_prefix("./").unwrap_or(&posix);
                let clean_prefix = prefix.trim_end_matches('/');
                format!("{}/{}", clean_prefix, clean_rel)
            }
            _ => posix,
        }
    }
}

impl AstPass for AssetPathPass {
    fn name(&self) -> &'static str {
        "asset_path"
    }
    fn run(&self, doc: &mut Document) {
        walk_inlines_mut(&mut doc.blocks, &mut |inline| {
            if let Inline::Image { dest, .. } = inline {
                *dest = self.normalize_dest(dest);
            }
        });
    }
}

pub struct TocPass;

impl AstPass for TocPass {
    fn name(&self) -> &'static str {
        "toc"
    }

    fn run(&self, doc: &mut Document) {
        doc.meta.toc.clear();
        let mut seen: HashMap<String, usize> = HashMap::new();
        let mut toc = Vec::new();
        walk_blocks_mut(&mut doc.blocks, &mut |block| {
            let Block::Heading { level, id, inlines } = block else {
                return;
            };
            let text = extract_plain_text(inlines).trim().to_string();
            let base_slug = slugify(&text);

            let unique_id = match seen.get_mut(&base_slug) {
                None => {
                    seen.insert(base_slug.clone(), 0);
                    base_slug
                }
                Some(count) => {
                    *count += 1;
                    format!("{}-{}", base_slug, *count)
                }
            };
            *id = Some(unique_id.clone());
            toc.push(TocEntry {
                level: *level,
                text,
                id: unique_id,
            });
        });
        doc.meta.toc = toc;
    }
}

fn slugify(text: &str) -> String {
    let mut slug = String::new();
    let mut last_hyphen = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_hyphen = false;
        } else if ch.is_alphabetic() || ch.is_numeric() {
            slug.push(ch);
            last_hyphen = false;
        } else if !last_hyphen && !slug.is_empty() {
            slug.push('-');
            last_hyphen = true;
        }
    }
    let trimmed = slug.trim_end_matches('-').to_string();
    if trimmed.is_empty() {
        "section".to_string()
    } else {
        trimmed
    }
}

pub struct MathMetaPass;

impl AstPass for MathMetaPass {
    fn name(&self) -> &'static str {
        "math_meta"
    }

    fn run(&self, doc: &mut Document) {
        let mut count = 0usize;
        walk_blocks_mut(&mut doc.blocks, &mut |block| {
            if matches!(block, Block::DisplayMath { .. }) {
                count += 1;
            }
        });
        walk_inlines_mut(&mut doc.blocks, &mut |inline| {
            if matches!(inline, Inline::InlineMath(_)) {
                count += 1;
            }
        });
        doc.meta.math_count = count;
        doc.meta.has_math = count > 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;
    use crate::transform::Pipeline;
    #[test]
    fn test_callout_pass_standard_inline_and_nested_quote() {
        let md = "\
>  [!tip]
>
> 正文段落。
>
> > 内部普通引用不应变成 Callout。

> [!warning] 练习注意
> 紧跟在标题下一行的正文。
";
        let mut doc = parse(md);
        Pipeline::new().add(CalloutPass).run(&mut doc);
        assert_eq!(doc.blocks.len(), 2);
        let Block::Callout {
            kind,
            title,
            children,
        } = &doc.blocks[0]
        else {
            panic!("预期第一个块被提升为 Callout");
        };
        assert_eq!(kind, "tip");
        assert_eq!(title, &None);
        assert_eq!(children.len(), 2);
        assert!(matches!(children[1], Block::BlockQuote(_)));
        let Block::Callout {
            kind,
            title,
            children,
        } = &doc.blocks[1]
        else {
            panic!("预期第二个块被提升为带标题的 Callout");
        };
        assert_eq!(kind, "warning");
        assert_eq!(title.as_deref(), Some("练习注意"));
        assert_eq!(
            children[0],
            Block::Paragraph(vec![Inline::Text("紧跟在标题下一行的正文。".to_string())])
        );
    }
    #[test]
    fn test_asset_path_toc_and_math_pipeline() {
        let md = "\
# 5.语法制导的翻译

## 5.1语法制导定义

![图1](.\\pictures\\image-20261103164631519.png)

行内公式 $E=mc^2$。

$$
A.s = B.i
$$

## 5.1语法制导定义
";
        let mut doc = parse(md);
        Pipeline::default_blog().run(&mut doc);
        assert_eq!(doc.meta.toc.len(), 3);
        assert_eq!(doc.meta.toc[0].id, "5-语法制导的翻译");
        assert_eq!(doc.meta.toc[1].id, "5-1语法制导定义");
        assert_eq!(doc.meta.toc[2].id, "5-1语法制导定义-1");
        let Block::Paragraph(inlines) = &doc.blocks[2] else {
            panic!("预期图片段落");
        };
        let Inline::Image { dest, .. } = &inlines[0] else {
            panic!("预期图片节点");
        };
        assert_eq!(dest, "./pictures/image-20261103164631519.png");
        assert!(doc.meta.has_math);
        assert_eq!(doc.meta.math_count, 2);
    }
}
