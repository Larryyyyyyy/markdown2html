use std::borrow::Cow;
use crate::grammar::Alignment;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    /// '-', '*', '+'
    Unordered(char),
    /// '.', ')'
    Ordered { delim: char },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockPrefix {
    BlockQuote,
    ListItem {
        kind: ListKind,
        start: u64,
        /// 标记之后内容起始的视觉列宽
        content_indent: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeafStart<'a> {
    Blank,
    ThematicBreak,
    AtxHeading { level: u8, content: &'a str },
    CodeFenceOpen { ch: char, len: usize, info: &'a str },
    /// 多行 $$ 围栏的开始或结束
    DisplayMathFence,
    /// 单行闭合的 $$...$$ 块级公式
    DisplayMathSingleLine { content: &'a str },
    /// GFM 表格分隔行
    TableDelimiterRow { alignments: Vec<Alignment> },
    /// 普通文本行
    Text(&'a str),
}

#[derive(Debug, Clone, Copy)]
pub struct LineCursor<'a> {
    line: &'a str,
    /// 当前字节偏移
    pos: usize,
    /// 当前视觉列号
    col: usize,
    /// 当一个 \t 被容器边界劈开时，剩余的虚拟空格数
    partial_tab: usize,
}

impl<'a> LineCursor<'a> {
    pub fn new(line: &'a str) -> Self {
        Self { line, pos: 0, col: 0, partial_tab: 0 }
    }

    pub fn rest(&self) -> &'a str {
        &self.line[self.pos..]
    }

    /// 若一个 \t 刚好被容器边界劈开，自动把剩余的虚拟空格补回行首
    pub fn rest_with_tab_spaces(&self) -> Cow<'a, str> {
        if self.partial_tab == 0 {
            Cow::Borrowed(self.rest())
        } else {
            let mut s = String::with_capacity(self.partial_tab + self.rest().len());
            for _ in 0..self.partial_tab {
                s.push(' ');
            }
            s.push_str(self.rest());
            Cow::Owned(s)
        }
    }

    pub fn col(&self) -> usize {
        self.col
    }

    pub fn partial_tab(&self) -> usize {
        self.partial_tab
    }

    pub fn is_blank(&self) -> bool {
        self.rest().bytes().all(|b| b == b' ' || b == b'\t')
    }

    pub fn peek_indent(&self) -> usize {
        let mut indent = self.partial_tab;
        let mut cur_col = self.col + self.partial_tab;
        for b in self.rest().bytes() {
            match b {
                b' ' => {
                    indent += 1;
                    cur_col += 1;
                }
                b'\t' => {
                    let tab_w = 4 - (cur_col % 4);
                    indent += tab_w;
                    cur_col += tab_w;
                }
                _ => break,
            }
        }
        indent
    }

    pub fn advance_columns(&mut self, mut count: usize) -> bool {
        let saved = *self;
        while count > 0 {
            if self.partial_tab > 0 {
                let take = count.min(self.partial_tab);
                self.partial_tab -= take;
                self.col += take;
                count -= take;
                continue;
            }
            match self.rest().as_bytes().first() {
                Some(b' ') => {
                    self.pos += 1;
                    self.col += 1;
                    count -= 1;
                }
                Some(b'\t') => {
                    let tab_w = 4 - (self.col % 4);
                    self.pos += 1;
                    if tab_w <= count {
                        self.col += tab_w;
                        count -= tab_w;
                    } else {
                        self.col += count;
                        self.partial_tab = tab_w - count;
                        count = 0;
                    }
                }
                _ => {
                    *self = saved;
                    return false;
                }
            }
        }
        true
    }

    /// 消费当前位置起所有连续空格/Tab，返回消费的视觉列数
    fn skip_all_indent(&mut self) -> usize {
        let mut skipped = self.partial_tab;
        self.col += self.partial_tab;
        self.partial_tab = 0;
        while let Some(&b) = self.rest().as_bytes().first() {
            match b {
                b' ' => {
                    self.pos += 1;
                    self.col += 1;
                    skipped += 1;
                }
                b'\t' => {
                    let tab_w = 4 - (self.col % 4);
                    self.pos += 1;
                    self.col += tab_w;
                    skipped += tab_w;
                }
                _ => break,
            }
        }
        skipped
    }

    pub fn try_consume_blockquote(&mut self) -> bool {
        if self.peek_indent() > 3 {
            return false;
        }
        let saved = *self;
        let _ = self.skip_all_indent();
        if self.rest().as_bytes().first() != Some(&b'>') {
            *self = saved;
            return false;
        }
        self.pos += 1;
        self.col += 1;
        let _ = self.advance_columns(1);
        true
    }

    pub fn is_thematic_break(&self) -> bool {
        if self.peek_indent() > 3 {
            return false;
        }
        let s = self.rest().trim_start_matches(|c| c == ' ' || c == '\t');
        let Some(&marker) = s.as_bytes().first() else {
            return false;
        };
        if !matches!(marker, b'-' | b'*' | b'_') {
            return false;
        }
        let mut count = 0usize;
        for &b in s.as_bytes() {
            if b == marker {
                count += 1;
            } else if b != b' ' && b != b'\t' {
                return false;
            }
        }
        count >= 3
    }

    pub fn try_consume_list_marker(&mut self) -> Option<BlockPrefix> {
        if self.peek_indent() > 3 || self.is_thematic_break() {
            return None;
        }
        let saved = *self;
        let marker_indent = self.skip_all_indent();
        let bytes = self.rest().as_bytes();
        let Some(&first) = bytes.first() else {
            *self = saved;
            return None;
        };
        let (kind, start, marker_width) = match first {
            b'-' | b'*' | b'+' => (ListKind::Unordered(first as char), 0, 1),
            b'0'..=b'9' => {
                let digit_len = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
                if digit_len == 0 || digit_len > 9 {
                    *self = saved;
                    return None;
                }
                let Some(&delim) = bytes.get(digit_len) else {
                    *self = saved;
                    return None;
                };
                if delim != b'.' && delim != b')' {
                    *self = saved;
                    return None;
                }
                let Ok(num) = self.rest()[..digit_len].parse::<u64>() else {
                    *self = saved;
                    return None;
                };
                (
                    ListKind::Ordered {
                        delim: delim as char,
                    },
                    num,
                    digit_len + 1,
                )
            }
            _ => {
                *self = saved;
                return None;
            }
        };
        self.pos += marker_width;
        self.col += marker_width;
        if !self.rest().is_empty() && !matches!(self.rest().as_bytes()[0], b' ' | b'\t') {
            *self = saved;
            return None;
        }
        let spaces_after = self.peek_indent();
        let padding = if self.is_blank() {
            if spaces_after > 0 {
                let _ = self.advance_columns(1);
            }
            1
        } else if spaces_after >= 5 {
            let _ = self.advance_columns(1);
            1
        } else {
            let _ = self.advance_columns(spaces_after);
            spaces_after
        };
        let content_indent = marker_indent + marker_width + padding;
        Some(BlockPrefix::ListItem {
            kind,
            start,
            content_indent,
        })
    }

    pub fn scan_leaf_start(&mut self) -> LeafStart<'a> {
        if self.is_blank() {
            return LeafStart::Blank;
        }
        if self.is_thematic_break() {
            self.pos = self.line.len();
            return LeafStart::ThematicBreak;
        }
        if let Some(h) = self.try_atx_heading() {
            return h;
        }
        if let Some(f) = self.try_code_fence_open() {
            return f;
        }
        if let Some(m) = self.try_display_math() {
            return m;
        }
        if let Some(t) = self.try_table_delimiter_row() {
            return t;
        }
        LeafStart::Text(self.rest())
    }

    pub fn is_code_fence_close(&self, fence_ch: char, min_len: usize) -> bool {
        if self.peek_indent() > 3 {
            return false;
        }
        let s = self.rest().trim_start_matches(|c| c == ' ' || c == '\t');
        let target = fence_ch as u8;
        let count = s.bytes().take_while(|&b| b == target).count();
        count >= min_len && s[count..].bytes().all(|b| b == b' ' || b == b'\t')
    }

    pub fn is_math_fence_close(&self) -> bool {
        if self.peek_indent() > 3 {
            return false;
        }
        self.rest().trim_matches(|c| c == ' ' || c == '\t') == "$$"
    }

    fn try_atx_heading(&mut self) -> Option<LeafStart<'a>> {
        if self.peek_indent() > 3 {
            return None;
        }
        let saved = *self;
        self.skip_all_indent();
        let rest = self.rest();
        let level = rest.bytes().take_while(|&b| b == b'#').count();
        if level == 0 || level > 6 {
            *self = saved;
            return None;
        }
        let after_hashes = &rest[level..];
        if !after_hashes.is_empty() && !matches!(after_hashes.as_bytes()[0], b' ' | b'\t') {
            *self = saved;
            return None;
        }
        let content = strip_closing_hashes(after_hashes.trim_start_matches(|c| c == ' ' || c == '\t'));
        self.pos = self.line.len();
        Some(LeafStart::AtxHeading {
            level: level as u8,
            content,
        })
    }

    fn try_code_fence_open(&mut self) -> Option<LeafStart<'a>> {
        if self.peek_indent() > 3 {
            return None;
        }
        let saved = *self;
        self.skip_all_indent();
        let rest = self.rest();
        let Some(&first) = rest.as_bytes().first() else {
            *self = saved;
            return None;
        };
        if first != b'`' && first != b'~' {
            *self = saved;
            return None;
        }
        let len = rest.bytes().take_while(|&b| b == first).count();
        if len < 3 {
            *self = saved;
            return None;
        }
        let after = &rest[len..];
        if first == b'`' && after.contains('`') {
            *self = saved;
            return None;
        }
        let info = after.trim_matches(|c| c == ' ' || c == '\t');
        self.pos = self.line.len();
        Some(LeafStart::CodeFenceOpen {
            ch: first as char,
            len,
            info,
        })
    }

    fn try_display_math(&mut self) -> Option<LeafStart<'a>> {
        if self.peek_indent() > 3 {
            return None;
        }
        let saved = *self;
        self.skip_all_indent();
        let rest = self.rest();
        if !rest.starts_with("$$") {
            *self = saved;
            return None;
        }
        let trimmed = rest[2..].trim_matches(|c| c == ' ' || c == '\t');
        if trimmed.is_empty() {
            self.pos = self.line.len();
            return Some(LeafStart::DisplayMathFence);
        }
        if let Some(inner) = trimmed.strip_suffix("$$") {
            let inner_trimmed = inner.trim_matches(|c| c == ' ' || c == '\t');
            if !inner_trimmed.is_empty() && !ends_with_odd_backslashes(inner) {
                self.pos = self.line.len();
                return Some(LeafStart::DisplayMathSingleLine {
                    content: inner_trimmed,
                });
            }
        }
        *self = saved;
        None
    }

    fn try_table_delimiter_row(&mut self) -> Option<LeafStart<'a>> {
        if self.peek_indent() > 3 {
            return None;
        }
        let saved = *self;
        self.skip_all_indent();
        let trimmed = self.rest().trim_matches(|c| c == ' ' || c == '\t');
        if trimmed.is_empty() || !trimmed.contains('|') {
            *self = saved;
            return None;
        }
        let inner = trimmed.strip_prefix('|').unwrap_or(trimmed);
        let inner = inner.strip_suffix('|').unwrap_or(inner);
        if inner.is_empty() {
            *self = saved;
            return None;
        }
        let mut alignments = Vec::new();
        for seg in inner.split('|') {
            let s = seg.trim_matches(|c| c == ' ' || c == '\t');
            let bytes = s.as_bytes();
            if bytes.is_empty() {
                *self = saved;
                return None;
            }
            let left = bytes[0] == b':';
            let right = bytes.len() > 1 && bytes[bytes.len() - 1] == b':';
            let start = usize::from(left);
            let end = bytes.len() - usize::from(right);
            if start >= end || !bytes[start..end].iter().all(|&b| b == b'-') {
                *self = saved;
                return None;
            }
            let align = match (left, right) {
                (false, false) => Alignment::None,
                (true, false) => Alignment::Left,
                (false, true) => Alignment::Right,
                (true, true) => Alignment::Center,
            };
            alignments.push(align);
        }
        self.pos = self.line.len();
        Some(LeafStart::TableDelimiterRow { alignments })
    }
}

fn strip_closing_hashes(s: &str) -> &str {
    let trimmed = s.trim_end_matches(|c| c == ' ' || c == '\t');
    let without_hashes = trimmed.trim_end_matches('#');
    if without_hashes.len() == trimmed.len() {
        return trimmed;
    }
    if without_hashes.is_empty() {
        return "";
    }
    if without_hashes.ends_with(' ') || without_hashes.ends_with('\t') {
        without_hashes.trim_end_matches(|c| c == ' ' || c == '\t')
    } else {
        trimmed
    }
}

fn ends_with_odd_backslashes(s: &str) -> bool {
    let count = s.bytes().rev().take_while(|&b| b == b'\\').count();
    count % 2 == 1
}

fn find_closing_backticks(s: &str, open_len: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            let start = i;
            while i < bytes.len() && bytes[i] == b'`' {
                i += 1;
            }
            if i - start == open_len {
                return Some(i);
            }
        } else {
            i += 1;
        }
    }
    None
}

fn find_closing_inline_math(s: &str) -> Option<usize> {
    let first = s.chars().next()?;
    if first.is_whitespace() || first == '$' {
        return None;
    }
    for (idx, ch) in s.char_indices() {
        if ch == '$' && idx > 0 {
            let prev = s[..idx].chars().next_back();
            if prev.map_or(true, |c| c.is_whitespace()) {
                continue;
            }
            if !ends_with_odd_backslashes(&s[..idx]) {
                return Some(idx + 1);
            }
        }
    }
    None
}

pub fn split_table_cells(line: &str) -> Vec<&str> {
    let s = line.trim_matches(|c| c == ' ' || c == '\t');
    if s.is_empty() {
        return Vec::new();
    }
    let s = s.strip_prefix('|').unwrap_or(s);
    let bytes = s.as_bytes();
    let mut cells = Vec::new();
    let mut cell_start = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                i += 1;
                if let Some(next_ch) = s[i..].chars().next() {
                    i += next_ch.len_utf8();
                }
            }
            b'`' => {
                let start = i;
                while i < bytes.len() && bytes[i] == b'`' {
                    i += 1;
                }
                let run_len = i - start;
                if let Some(rel_end) = find_closing_backticks(&s[i..], run_len) {
                    i += rel_end;
                }
            }
            b'$' => {
                if let Some(rel_end) = find_closing_inline_math(&s[i + 1..]) {
                    i += 1 + rel_end;
                } else {
                    i += 1;
                }
            }
            b'|' => {
                cells.push(s[cell_start..i].trim_matches(|c| c == ' ' || c == '\t'));
                i += 1;
                cell_start = i;
            }
            _ => {
                let ch = s[i..].chars().next().unwrap();
                i += ch.len_utf8();
            }
        }
    }
    if cell_start < bytes.len() {
        cells.push(s[cell_start..].trim_matches(|c| c == ' ' || c == '\t'));
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_nested_prefix_consumption() {
        let mut cur = LineCursor::new(">   - > ### 5.1.1 标题 ###");
        assert!(cur.try_consume_blockquote());
        assert_eq!(
            cur.try_consume_list_marker(),
            Some(BlockPrefix::ListItem {
                kind: ListKind::Unordered('-'),
                start: 0,
                content_indent: 4,
            })
        );
        assert!(cur.try_consume_blockquote());
        assert_eq!(
            cur.scan_leaf_start(),
            LeafStart::AtxHeading {
                level: 3,
                content: "5.1.1 标题",
            }
        );
    }
    #[test]
    fn test_thematic_break_beats_list_marker() {
        let mut cur = LineCursor::new("- - -");
        assert_eq!(cur.try_consume_list_marker(), None);
        assert_eq!(cur.scan_leaf_start(), LeafStart::ThematicBreak);
    }
    #[test]
    fn test_display_math_single_vs_fence() {
        let mut single = LineCursor::new("$$E = mc^2$$");
        assert_eq!(
            single.scan_leaf_start(),
            LeafStart::DisplayMathSingleLine {
                content: "E = mc^2"
            }
        );

        let mut fence = LineCursor::new("  $$  ");
        assert_eq!(fence.scan_leaf_start(), LeafStart::DisplayMathFence);
        assert!(LineCursor::new("$$").is_math_fence_close());
    }
    #[test]
    fn test_table_delimiter_and_cells_protection() {
        let mut delim = LineCursor::new("| ---- | :--- | :---: | ---: |");
        assert_eq!(
            delim.scan_leaf_start(),
            LeafStart::TableDelimiterRow {
                alignments: vec![
                    Alignment::None,
                    Alignment::Left,
                    Alignment::Center,
                    Alignment::Right,
                ]
            }
        );
        let row = r"| $E\to E+T|T$ | `a|b` | c\|d | $5 美元 |";
        assert_eq!(
            split_table_cells(row),
            vec![r"$E\to E+T|T$", "`a|b`", r"c\|d", "$5 美元"]
        );
    }
    #[test]
    fn test_tab_split_across_blockquote() {
        let mut cur = LineCursor::new(">\tcode");
        assert!(cur.try_consume_blockquote());
        assert_eq!(cur.partial_tab(), 2);
        assert_eq!(cur.rest_with_tab_spaces(), "  code");
    }
}