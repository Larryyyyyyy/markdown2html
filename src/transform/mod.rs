pub use passes::{AssetPathPass, CalloutPass, MathMetaPass, TocPass};

use crate::grammar::{Block, Document, Inline};

pub trait AstPass {
    fn name(&self) -> &'static str;
    fn run(&self, doc: &mut Document);
}

pub struct Pipeline {
    passes: Vec<Box<dyn AstPass>>,
}

impl Pipeline {
    pub fn new() -> Self {
        Self { passes: Vec::new() }
    }

    pub fn default_blog() -> Self {
        Self::new()
            .add(CalloutPass)
            .add(AssetPathPass::default())
            .add(TocPass)
            .add(MathMetaPass)
    }

    pub fn add<P: AstPass + 'static>(mut self, pass: P) -> Self {
        self.passes.push(Box::new(pass));
        self
    }

    pub fn run(&self, doc: &mut Document) {
        for pass in &self.passes {
            pass.run(doc);
        }
    }
}

impl Default for Pipeline {
    fn default() -> Self {
        Self::new()
    }
}

pub fn walk_blocks_mut<F>(blocks: &mut [Block], f: &mut F)
where
    F: FnMut(&mut Block),
{
    for block in blocks.iter_mut() {
        f(block);
        match block {
            Block::BlockQuote(children)
            | Block::Callout { children, .. }
            | Block::Custom { children, .. } => {
                walk_blocks_mut(children, f);
            }
            Block::List { items, .. } => {
                for item in items.iter_mut() {
                    walk_blocks_mut(&mut item.blocks, f);
                }
            }
            _ => {}
        }
    }
}

pub fn walk_inlines_mut<F>(blocks: &mut [Block], f: &mut F)
where
    F: FnMut(&mut Inline),
{
    for block in blocks.iter_mut() {
        match block {
            Block::BlockQuote(children)
            | Block::Callout { children, .. }
            | Block::Custom { children, .. } => {
                walk_inlines_mut(children, f);
            }
            Block::List { items, .. } => {
                for item in items.iter_mut() {
                    walk_inlines_mut(&mut item.blocks, f);
                }
            }
            Block::Heading { inlines, .. } | Block::Paragraph(inlines) => {
                walk_inline_slice_mut(inlines, f);
            }
            Block::Table { head, rows, .. } => {
                for cell in head.iter_mut() {
                    walk_inline_slice_mut(&mut cell.inlines, f);
                }
                for row in rows.iter_mut() {
                    for cell in row.iter_mut() {
                        walk_inline_slice_mut(&mut cell.inlines, f);
                    }
                }
            }
            _ => {}
        }
    }
}

fn walk_inline_slice_mut<F>(inlines: &mut [Inline], f: &mut F)
where
    F: FnMut(&mut Inline),
{
    for inline in inlines.iter_mut() {
        f(inline);
        match inline {
            Inline::Emphasis(ch)
            | Inline::Strong(ch)
            | Inline::Strikethrough(ch)
            | Inline::Link { children: ch, .. }
            | Inline::Image { alt: ch, .. } => {
                walk_inline_slice_mut(ch, f);
            }
            _ => {}
        }
    }
}

pub fn extract_plain_text(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(s) | Inline::CodeSpan(s) | Inline::InlineMath(s) => out.push_str(s),
            Inline::Emphasis(ch)
            | Inline::Strong(ch)
            | Inline::Strikethrough(ch)
            | Inline::Link { children: ch, .. }
            | Inline::Image { alt: ch, .. } => out.push_str(&extract_plain_text(ch)),
            Inline::SoftBreak | Inline::HardBreak => out.push(' '),
        }
    }
    out
}

pub mod passes;