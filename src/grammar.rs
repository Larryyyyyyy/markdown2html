#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub blocks: Vec<Block>,
    pub meta: DocumentMeta,
}

impl Document {
    pub fn new(blocks: Vec<Block>) -> Self {
        Self {
            blocks,
            meta: DocumentMeta::default(),
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DocumentMeta {
    pub toc: Vec<TocEntry>,
    pub has_math: bool,
    pub math_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TocEntry {
    pub level: u8,
    pub text: String,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    BlockQuote(Vec<Block>),
    Callout { kind: String, title: Option<String>, children: Vec<Block> },
    List { ordered: bool, start: u64, tight: bool, items: Vec<ListItem> },
    Heading { level: u8, id: Option<String>, inlines: Vec<Inline> },
    ThematicBreak,
    CodeBlock { info: Option<String>, literal: String },
    DisplayMath { literal: String },
    Table { alignments: Vec<Alignment>, head: Vec<TableCell>, rows: Vec<Vec<TableCell>> },
    Paragraph(Vec<Inline>),
    Custom { kind: String, attrs: Vec<(String, String)>, children: Vec<Block> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    /// ---
    None,
    /// :---
    Left,
    /// :---:
    Center,
    /// ---:
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableCell {
    pub inlines: Vec<Inline>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    CodeSpan(String),
    InlineMath(String),
    Emphasis(Vec<Inline>),
    Strong(Vec<Inline>),
    Strikethrough(Vec<Inline>),
    Link { dest: String, title: Option<String>, children: Vec<Inline> },
    Image { dest: String, title: Option<String>, alt: Vec<Inline> },
    SoftBreak,
    HardBreak,
}