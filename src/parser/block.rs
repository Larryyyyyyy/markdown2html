use crate::grammar::{Alignment, Block, Document, Inline, ListItem, TableCell};
use crate::lexer::block::{BlockPrefix, LeafStart, LineCursor, ListKind, split_table_cells};
use crate::lexer::normalize;
use crate::parser::inline::parse_inlines;

pub fn parse_blocks(input: &str) -> Document {
    parse_blocks_with_inline(input, parse_inlines)
}

pub fn parse_blocks_with_inline<F>(input: &str, inline_parser: F) -> Document
where
    F: Fn(&str) -> Vec<Inline>,
{
    let normalized = normalize(input);
    let mut parser = BlockParser::new(inline_parser);
    for line in normalized.split('\n') {
        parser.process_line(line);
    }
    parser.finish()
}

#[derive(Debug)]
enum OpenBlock {
    Document {
        blocks: Vec<Block>,
    },
    BlockQuote {
        blocks: Vec<Block>,
    },
    List {
        kind: ListKind,
        start: u64,
        tight: bool,
        /// 上一个已闭合列表项末尾是否存在空行
        pending_blank: bool,
        items: Vec<ListItem>,
    },
    ListItem {
        content_indent: usize,
        blocks: Vec<Block>,
        has_content: bool,
        ended_with_blank: bool,
        has_internal_blank: bool,
    },
    Paragraph {
        lines: Vec<String>,
    },
    CodeBlock {
        fence_ch: char,
        fence_len: usize,
        fence_indent: usize,
        info: String,
        lines: Vec<String>,
    },
    DisplayMath {
        lines: Vec<String>,
    },
    Table {
        alignments: Vec<Alignment>,
        head: Vec<String>,
        rows: Vec<Vec<String>>,
    },
}

pub struct BlockParser<F> {
    stack: Vec<OpenBlock>,
    parse_inline: F,
}

impl<F> BlockParser<F>
where
    F: Fn(&str) -> Vec<Inline>,
{
    pub fn new(parse_inline: F) -> Self {
        Self {
            stack: vec![OpenBlock::Document { blocks: Vec::new() }],
            parse_inline,
        }
    }

    pub fn process_line(&mut self, line: &str) {
        let mut cur = LineCursor::new(line);
        let mut last_matched = 0usize;
        let stack_len = self.stack.len();
        for i in 1..stack_len {
            match &self.stack[i] {
                OpenBlock::BlockQuote { .. } => {
                    if cur.try_consume_blockquote() {
                        last_matched = i;
                    } else {
                        break;
                    }
                }
                OpenBlock::List { .. } => {
                    last_matched = i;
                }
                OpenBlock::ListItem { content_indent, .. } => {
                    if cur.is_blank() || cur.advance_columns(*content_indent) {
                        last_matched = i;
                    } else {
                        break;
                    }
                }
                OpenBlock::CodeBlock {
                    fence_ch,
                    fence_len,
                    fence_indent,
                    ..
                } => {
                    let (fch, flen, findent) = (*fence_ch, *fence_len, *fence_indent);
                    if cur.is_code_fence_close(fch, flen) {
                        self.pop_and_attach();
                    } else {
                        for _ in 0..findent {
                            if !cur.advance_columns(1) {
                                break;
                            }
                        }
                        if let Some(OpenBlock::CodeBlock { lines, .. }) = self.stack.last_mut() {
                            lines.push(cur.rest_with_tab_spaces().into_owned());
                        }
                    }
                    return;
                }
                OpenBlock::DisplayMath { .. } => {
                    if cur.is_math_fence_close() {
                        self.pop_and_attach();
                    } else if let Some(OpenBlock::DisplayMath { lines }) = self.stack.last_mut() {
                        lines.push(cur.rest_with_tab_spaces().into_owned());
                    }
                    return;
                }
                OpenBlock::Paragraph { .. } | OpenBlock::Table { .. } => break,
                OpenBlock::Document { .. } => unreachable!(),
            }
        }
        let tip_is_paragraph = matches!(self.stack.last(), Some(OpenBlock::Paragraph { .. }));
        let tip_is_table = matches!(self.stack.last(), Some(OpenBlock::Table { .. }));
        let all_containers_matched = last_matched + 1 == self.stack.len()
            || (last_matched + 2 == self.stack.len() && (tip_is_paragraph || tip_is_table));
        if cur.is_blank() {
            self.close_blocks_above(last_matched);
            if let Some(OpenBlock::ListItem {
                has_content,
                ended_with_blank,
                ..
            }) = self.stack.last_mut()
            {
                if *has_content {
                    *ended_with_blank = true;
                }
            }
            return;
        }
        if all_containers_matched {
            if let Some(OpenBlock::Paragraph { lines }) = self.stack.last() {
                if lines.len() == 1 {
                    let mut probe = cur;
                    if let LeafStart::TableDelimiterRow { alignments } = probe.scan_leaf_start() {
                        let header_cells: Vec<String> = split_table_cells(&lines[0])
                            .into_iter()
                            .map(String::from)
                            .collect();
                        if !header_cells.is_empty() && header_cells.len() == alignments.len() {
                            *self.stack.last_mut().unwrap() = OpenBlock::Table {
                                alignments,
                                head: header_cells,
                                rows: Vec::new(),
                            };
                            return;
                        }
                    }
                }
            }
        }
        let matched_list_kind = match self.stack.get(last_matched) {
            Some(OpenBlock::List { kind, .. }) => Some(*kind),
            _ => None,
        };
        if !self.can_interrupt_leaf(cur, matched_list_kind) {
            if tip_is_paragraph {
                if let Some(OpenBlock::Paragraph { lines }) = self.stack.last_mut() {
                    lines.push(cur.rest().trim_start_matches(|c| c == ' ' || c == '\t').to_string());
                }
                return;
            }
            if all_containers_matched && tip_is_table && cur.rest().contains('|') {
                let raw_cells = split_table_cells(cur.rest());
                if let Some(OpenBlock::Table { head, rows, .. }) = self.stack.last_mut() {
                    let col_count = head.len();
                    let mut row: Vec<String> = raw_cells
                        .into_iter()
                        .take(col_count)
                        .map(String::from)
                        .collect();
                    while row.len() < col_count {
                        row.push(String::new());
                    }
                    rows.push(row);
                }
                return;
            }
        }
        self.close_blocks_above(last_matched);
        loop {
            if cur.try_consume_blockquote() {
                self.close_dangling_list();
                self.note_child_added_to_top();
                self.stack.push(OpenBlock::BlockQuote { blocks: Vec::new() });
                continue;
            }
            if let Some(BlockPrefix::ListItem {
                kind,
                start,
                content_indent,
            }) = cur.try_consume_list_marker()
            {
                let same_list = matches!(
                    self.stack.last(),
                    Some(OpenBlock::List { kind: existing, .. }) if *existing == kind
                );
                if same_list {
                    if let Some(OpenBlock::List {
                        tight,
                        pending_blank,
                        ..
                    }) = self.stack.last_mut()
                    {
                        if *pending_blank {
                            *tight = false;
                            *pending_blank = false;
                        }
                    }
                } else {
                    self.close_dangling_list();
                    self.note_child_added_to_top();
                    self.stack.push(OpenBlock::List {
                        kind,
                        start,
                        tight: true,
                        pending_blank: false,
                        items: Vec::new(),
                    });
                }
                self.stack.push(OpenBlock::ListItem {
                    content_indent,
                    blocks: Vec::new(),
                    has_content: false,
                    ended_with_blank: false,
                    has_internal_blank: false,
                });
                continue;
            }
            break;
        }
        self.close_dangling_list();
        let fence_indent = cur.peek_indent();
        let raw_before_leaf = cur.rest();
        match cur.scan_leaf_start() {
            LeafStart::Blank => {}
            LeafStart::ThematicBreak => {
                self.attach_block(Block::ThematicBreak);
            }
            LeafStart::AtxHeading { level, content } => {
                let inlines = (self.parse_inline)(content);
                self.attach_block(Block::Heading { level, id: None, inlines });
            }
            LeafStart::DisplayMathSingleLine { content } => {
                self.attach_block(Block::DisplayMath {
                    literal: content.to_string(),
                });
            }
            LeafStart::CodeFenceOpen { ch, len, info } => {
                self.note_child_added_to_top();
                self.stack.push(OpenBlock::CodeBlock {
                    fence_ch: ch,
                    fence_len: len,
                    fence_indent,
                    info: info.to_string(),
                    lines: Vec::new(),
                });
            }
            LeafStart::DisplayMathFence => {
                self.note_child_added_to_top();
                self.stack.push(OpenBlock::DisplayMath { lines: Vec::new() });
            }
            LeafStart::TableDelimiterRow { .. } => {
                self.note_child_added_to_top();
                self.stack.push(OpenBlock::Paragraph {
                    lines: vec![raw_before_leaf
                        .trim_start_matches(|c| c == ' ' || c == '\t')
                        .to_string()],
                });
            }
            LeafStart::Text(text) => {
                self.note_child_added_to_top();
                self.stack.push(OpenBlock::Paragraph {
                    lines: vec![text
                        .trim_start_matches(|c| c == ' ' || c == '\t')
                        .to_string()],
                });
            }
        }
    }

    pub fn finish(mut self) -> Document {
        self.close_blocks_above(0);
        match self.stack.pop() {
            Some(OpenBlock::Document { blocks }) => Document::new(blocks),
            _ => unreachable!("栈底必须始终是 Document"),
        }
    }

    fn can_interrupt_leaf(&self, cur: LineCursor<'_>, matched_list_kind: Option<ListKind>) -> bool {
        let mut probe = cur;
        if probe.try_consume_blockquote() {
            return true;
        }
        probe = cur;
        if let Some(BlockPrefix::ListItem { kind, start, .. }) = probe.try_consume_list_marker() {
            if matched_list_kind == Some(kind) {
                return true;
            }
            return !probe.is_blank() && (!matches!(kind, ListKind::Ordered { .. }) || start == 1);
        }
        probe = cur;
        matches!(
            probe.scan_leaf_start(),
            LeafStart::ThematicBreak
                | LeafStart::AtxHeading { .. }
                | LeafStart::CodeFenceOpen { .. }
                | LeafStart::DisplayMathFence
                | LeafStart::DisplayMathSingleLine { .. }
        )
    }

    fn close_blocks_above(&mut self, target_idx: usize) {
        while self.stack.len() > target_idx + 1 {
            self.pop_and_attach();
        }
    }

    fn close_dangling_list(&mut self) {
        if matches!(self.stack.last(), Some(OpenBlock::List { .. })) {
            self.pop_and_attach();
        }
    }

    fn note_child_added_to_top(&mut self) {
        if let Some(OpenBlock::ListItem {
            has_content,
            ended_with_blank,
            has_internal_blank,
            ..
        }) = self.stack.last_mut()
        {
            if *has_content && *ended_with_blank {
                *has_internal_blank = true;
            }
            *has_content = true;
            *ended_with_blank = false;
        }
    }

    fn attach_block(&mut self, block: Block) {
        self.note_child_added_to_top();
        match self.stack.last_mut() {
            Some(OpenBlock::Document { blocks })
            | Some(OpenBlock::BlockQuote { blocks })
            | Some(OpenBlock::ListItem { blocks, .. }) => blocks.push(block),
            other => unreachable!("无法将 Block 挂载到非容器节点: {:?}", other),
        }
    }

    fn pop_and_attach(&mut self) {
        let Some(top) = self.stack.pop() else {
            return;
        };
        match top {
            OpenBlock::Document { .. } => unreachable!("Document 不可在解析中途弹出"),
            OpenBlock::BlockQuote { blocks } => {
                self.attach_block(Block::BlockQuote(blocks));
            }
            OpenBlock::List {
                kind,
                start,
                tight,
                pending_blank,
                items,
            } => {
                let ordered = matches!(kind, ListKind::Ordered { .. });
                self.attach_block(Block::List {
                    ordered,
                    start: if ordered { start } else { 1 },
                    tight,
                    items,
                });
                // 将子列表末尾的空行状态向父 ListItem 综合传递
                if pending_blank {
                    if let Some(OpenBlock::ListItem {
                        ended_with_blank, ..
                    }) = self.stack.last_mut()
                    {
                        *ended_with_blank = true;
                    }
                }
            }
            OpenBlock::ListItem {
                blocks,
                ended_with_blank,
                has_internal_blank,
                ..
            } => {
                if let Some(OpenBlock::List {
                    tight,
                    pending_blank,
                    items,
                    ..
                }) = self.stack.last_mut()
                {
                    if has_internal_blank {
                        *tight = false;
                    }
                    *pending_blank = ended_with_blank;
                    items.push(ListItem { blocks });
                } else {
                    unreachable!("ListItem 的父节点必须是 List");
                }
            }
            OpenBlock::Paragraph { mut lines } => {
                if let Some(last) = lines.last_mut() {
                    let trimmed_len = last.trim_end_matches(|c| c == ' ' || c == '\t').len();
                    last.truncate(trimmed_len);
                }
                let joined = lines.join("\n");
                let inlines = (self.parse_inline)(&joined);
                self.attach_block(Block::Paragraph(inlines));
            }
            OpenBlock::CodeBlock { info, lines, .. } => {
                let info = if info.is_empty() { None } else { Some(info) };
                self.attach_block(Block::CodeBlock {
                    info,
                    literal: lines.join("\n"),
                });
            }
            OpenBlock::DisplayMath { lines } => {
                self.attach_block(Block::DisplayMath {
                    literal: lines.join("\n"),
                });
            }
            OpenBlock::Table {
                alignments,
                head,
                rows,
            } => {
                let head_cells = head
                    .into_iter()
                    .map(|c| TableCell {
                        inlines: (self.parse_inline)(&c),
                    })
                    .collect();
                let body_rows = rows
                    .into_iter()
                    .map(|r| {
                        r.into_iter()
                            .map(|c| TableCell {
                                inlines: (self.parse_inline)(&c),
                            })
                            .collect()
                    })
                    .collect();
                self.attach_block(Block::Table {
                    alignments,
                    head: head_cells,
                    rows: body_rows,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_blockquote_list_table_three_level_nesting() {
        let md = "\
> [!warning]
>
> 1. 给出一个SDD来确定类型。
>
>    | 产生式 | 语义规则 |
>    | ------ | :------: |
>    | $E\\to T$ | $E.type=T.type$ |
";
        let doc = parse_blocks(md);
        assert_eq!(doc.blocks.len(), 1);
        let Block::BlockQuote(bq) = &doc.blocks[0] else {
            panic!("预期 BlockQuote");
        };
        assert_eq!(bq.len(), 2);
        let Block::List {
            ordered,
            tight,
            items,
            ..
        } = &bq[1]
        else {
            panic!("预期 List");
        };
        assert!(*ordered);
        assert!(!*tight);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].blocks.len(), 2);
        let Block::Table {
            alignments,
            head,
            rows,
        } = &items[0].blocks[1]
        else {
            panic!("预期嵌套 Table");
        };
        assert_eq!(alignments, &[Alignment::None, Alignment::Center]);
        assert_eq!(head.len(), 2);
        assert_eq!(rows.len(), 1);
    }
    #[test]
    fn test_ordered_list_without_blank_lines_vs_year() {
        let md = "\
> 1. `(3+4)*(5+6)n`
> 2. `1*2*3*(4+5)n`
> 3. `(9+8*(7+6)+5)*4n`

今年是
2026. 这是年份不该中断段落
";
        let doc = parse_blocks(md);
        let Block::BlockQuote(bq) = &doc.blocks[0] else {
            panic!("预期 BlockQuote");
        };
        let Block::List {
            ordered,
            tight,
            items,
            ..
        } = &bq[0]
        else {
            panic!("预期有序列表");
        };
        assert!(*ordered);
        assert!(*tight);
        assert_eq!(items.len(), 3);
        assert_eq!(
            doc.blocks[1],
            Block::Paragraph(vec![
                Inline::Text("今年是".to_string()),
                Inline::SoftBreak,
                Inline::Text("2026. 这是年份不该中断段落".to_string()),
            ])
        );
    }
    #[test]
    fn test_list_item_nested_blockquote_and_tightness() {
        let md = "\
- 第一项。

  > 只要不碍事。

- 第二项。
";
        let doc = parse_blocks(md);
        let Block::List { tight, items, .. } = &doc.blocks[0] else {
            panic!("预期 List");
        };
        assert!(!*tight);
        assert_eq!(items.len(), 2);
        assert!(matches!(items[0].blocks[1], Block::BlockQuote(_)));
    }
    #[test]
    fn test_display_math_and_fenced_code_opaque_protection() {
        let md = "\
> [!tip]
> $$
> A\\to A_1Y
> $$

````markdown
```rust
# 不是标题
> 不是引用
";
        let doc = parse_blocks(md);
        let Block::BlockQuote(bq) = &doc.blocks[0] else {
            panic!("预期 BlockQuote");
        };
        assert_eq!(
            bq[1],
            Block::DisplayMath {
                literal: r"A\to A_1Y".to_string()
            }
        );
        assert_eq!(
            doc.blocks[1],
            Block::CodeBlock {
                info: Some("markdown".to_string()),
                literal: "```rust\n# 不是标题\n> 不是引用\n".to_string()
            }
        );
    }
}