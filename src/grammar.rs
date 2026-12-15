#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    BlockQuote(Vec<Block>),
    Callout { kind: String, children: Vec<Block> },
    List { ordered: bool, start: u64, tight: bool, items: Vec<ListItem> },
    Heading { level: u8, inlines: Vec<Inline> },
    ThematicBreak,
    CodeBlock { info: Option<String>, literal: String },
    DisplayMath { literal: String },
    Table { alignments: Vec<Alignment>, head: Vec<TableCell>, rows: Vec<Vec<TableCell>> },
    Paragraph(Vec<Inline>),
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