use crate::{grammar::Inline, lexer::inline::{InlineLexer, InlineTokenKind}};

pub fn parse_inlines(src: &str) -> Vec<Inline> {
    let mut parser = InlineParser::new(src);
    parser.parse()
}

#[derive(Debug, Clone, Copy)]
struct DelimEntry {
    ch: char,
    orig_len: usize,
    rem_len: usize,
    can_open: bool,
    can_close: bool,
    node_idx: usize,
}

#[derive(Debug, Clone, Copy)]
struct BracketEntry {
    is_image: bool,
    node_idx: usize,
    /// 该括号压栈时 delims 的长度，作为内部强调归约的隔离底线
    delim_bottom: usize,
    /// CommonMark 禁止链接内嵌链接：一旦内部闭合了 Link，外层 Link 全部失活
    active: bool,
}

struct InlineParser<'a> {
    src: &'a str,
    nodes: Vec<Inline>,
    delims: Vec<DelimEntry>,
    brackets: Vec<BracketEntry>,
}

impl<'a> InlineParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            nodes: Vec::new(),
            delims: Vec::new(),
            brackets: Vec::new(),
        }
    }

    fn parse(&mut self) -> Vec<Inline> {
        let mut lexer = InlineLexer::new(self.src);
        while let Some(tok) = lexer.next_token() {
            match tok.kind {
                InlineTokenKind::Text(s) => {
                    self.nodes.push(Inline::Text(s.to_string()));
                }
                InlineTokenKind::Escape(c) => {
                    self.nodes.push(Inline::Text(c.to_string()));
                }
                InlineTokenKind::CodeSpan(code) => {
                    self.nodes.push(Inline::CodeSpan(code.into_owned()));
                }
                InlineTokenKind::InlineMath(math) => {
                    self.nodes.push(Inline::InlineMath(math.to_string()));
                }
                InlineTokenKind::SoftBreak => {
                    self.nodes.push(Inline::SoftBreak);
                }
                InlineTokenKind::HardBreak => {
                    self.nodes.push(Inline::HardBreak);
                }
                InlineTokenKind::DelimiterRun {
                    ch,
                    len,
                    can_open,
                    can_close,
                } => {
                    let node_idx = self.nodes.len();
                    let raw = &self.src[tok.span.start..tok.span.end];
                    self.nodes.push(Inline::Text(raw.to_string()));
                    if can_open || can_close {
                        self.delims.push(DelimEntry {
                            ch,
                            orig_len: len,
                            rem_len: len,
                            can_open,
                            can_close,
                            node_idx,
                        });
                    }
                }
                InlineTokenKind::OpenBracket => {
                    let node_idx = self.nodes.len();
                    self.nodes.push(Inline::Text("[".to_string()));
                    self.brackets.push(BracketEntry {
                        is_image: false,
                        node_idx,
                        delim_bottom: self.delims.len(),
                        active: true,
                    });
                }
                InlineTokenKind::ImageStart => {
                    let node_idx = self.nodes.len();
                    self.nodes.push(Inline::Text("![".to_string()));
                    self.brackets.push(BracketEntry {
                        is_image: true,
                        node_idx,
                        delim_bottom: self.delims.len(),
                        active: true,
                    });
                }
                InlineTokenKind::CloseBracket => {
                    self.handle_close_bracket(tok.span.end, &mut lexer);
                }
            }
        }
        self.process_emphasis(0);
        compact_inlines(std::mem::take(&mut self.nodes))
    }

    fn handle_close_bracket(&mut self, after_bracket: usize, lexer: &mut InlineLexer<'a>) {
        let Some(entry) = self.brackets.pop() else {
            self.nodes.push(Inline::Text("]".to_string()));
            return;
        };
        if !entry.active {
            self.nodes.push(Inline::Text("]".to_string()));
            return;
        }
        if let Some((dest, title, consumed)) = parse_link_tail(&self.src[after_bracket..]) {
            self.process_emphasis(entry.delim_bottom);
            let children: Vec<Inline> = self.nodes.drain((entry.node_idx + 1)..).collect();
            self.nodes[entry.node_idx] = if entry.is_image {
                Inline::Image {
                    dest,
                    title,
                    alt: children,
                }
            } else {
                for b in &mut self.brackets {
                    if !b.is_image {
                        b.active = false;
                    }
                }
                Inline::Link {
                    dest,
                    title,
                    children,
                }
            };
            lexer.set_pos(after_bracket + consumed);
        } else {
            self.nodes.push(Inline::Text("]".to_string()));
        }
    }

    fn process_emphasis(&mut self, stack_bottom: usize) {
        let mut closer_idx = stack_bottom;
        while closer_idx < self.delims.len() {
            if !self.delims[closer_idx].can_close {
                closer_idx += 1;
                continue;
            }
            let closer = self.delims[closer_idx];
            let mut found_opener = None;
            for j in (stack_bottom..closer_idx).rev() {
                let opener = self.delims[j];
                if opener.can_open
                    && opener.ch == closer.ch
                    && can_match_delim(&opener, &closer)
                {
                    found_opener = Some(j);
                    break;
                }
            }
            let Some(opener_idx) = found_opener else {
                if !closer.can_open {
                    self.delims.remove(closer_idx);
                } else {
                    closer_idx += 1;
                }
                continue;
            };
            let use_delims = if closer.ch == '~' {
                2
            } else if self.delims[opener_idx].rem_len >= 2 && self.delims[closer_idx].rem_len >= 2 {
                2
            } else {
                1
            };
            self.delims[opener_idx].rem_len -= use_delims;
            self.delims[closer_idx].rem_len -= use_delims;
            let opener_empty = self.delims[opener_idx].rem_len == 0;
            let closer_empty = self.delims[closer_idx].rem_len == 0;
            let open_node = self.delims[opener_idx].node_idx;
            let close_node = self.delims[closer_idx].node_idx;
            let old_after = close_node + 1;
            let children: Vec<Inline> = self.nodes.drain((open_node + 1)..close_node).collect();
            let wrapped = match closer.ch {
                '~' => Inline::Strikethrough(children),
                _ if use_delims == 2 => Inline::Strong(children),
                _ => Inline::Emphasis(children),
            };
            let new_after = match (opener_empty, closer_empty) {
                (true, true) => {
                    self.nodes[open_node] = wrapped;
                    self.nodes.remove(open_node + 1);
                    open_node + 1
                }
                (false, true) => {
                    shrink_delim_text(&mut self.nodes[open_node], self.delims[opener_idx].rem_len);
                    self.nodes[open_node + 1] = wrapped;
                    open_node + 2
                }
                (true, false) => {
                    self.nodes[open_node] = wrapped;
                    shrink_delim_text(
                        &mut self.nodes[open_node + 1],
                        self.delims[closer_idx].rem_len,
                    );
                    self.delims[closer_idx].node_idx = open_node + 1;
                    open_node + 2
                }
                (false, false) => {
                    shrink_delim_text(&mut self.nodes[open_node], self.delims[opener_idx].rem_len);
                    shrink_delim_text(
                        &mut self.nodes[open_node + 1],
                        self.delims[closer_idx].rem_len,
                    );
                    self.nodes.insert(open_node + 1, wrapped);
                    self.delims[closer_idx].node_idx = open_node + 2;
                    open_node + 3
                }
            };
            let shift = new_after as isize - old_after as isize;
            for d in &mut self.delims[(closer_idx + 1)..] {
                d.node_idx = (d.node_idx as isize + shift) as usize;
            }
            let removed_between = closer_idx - opener_idx - 1;
            self.delims.drain((opener_idx + 1)..closer_idx);
            closer_idx -= removed_between;
            if closer_empty {
                self.delims.remove(closer_idx);
            }
            if opener_empty {
                self.delims.remove(opener_idx);
                closer_idx -= 1;
            }
        }
        self.delims.truncate(stack_bottom);
    }
}

fn can_match_delim(opener: &DelimEntry, closer: &DelimEntry) -> bool {
    if opener.ch == '~' {
        return opener.orig_len == 2 && closer.orig_len == 2;
    }
    let either_can_both =
        (opener.can_open && opener.can_close) || (closer.can_open && closer.can_close);
    if either_can_both
        && (opener.orig_len + closer.orig_len) % 3 == 0
        && (opener.orig_len % 3 != 0 || closer.orig_len % 3 != 0)
    {
        return false;
    }
    true
}

fn shrink_delim_text(node: &mut Inline, new_len: usize) {
    if let Inline::Text(s) = node {
        s.truncate(new_len);
    }
}

fn compact_inlines(nodes: Vec<Inline>) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::with_capacity(nodes.len());
    for node in nodes {
        let normalized = match node {
            Inline::Emphasis(ch) => Inline::Emphasis(compact_inlines(ch)),
            Inline::Strong(ch) => Inline::Strong(compact_inlines(ch)),
            Inline::Strikethrough(ch) => Inline::Strikethrough(compact_inlines(ch)),
            Inline::Link {
                dest,
                title,
                children,
            } => Inline::Link {
                dest,
                title,
                children: compact_inlines(children),
            },
            Inline::Image { dest, title, alt } => Inline::Image {
                dest,
                title,
                alt: compact_inlines(alt),
            },
            other => other,
        };
        if let (Some(Inline::Text(prev)), Inline::Text(curr)) = (out.last_mut(), &normalized) {
            prev.push_str(curr);
        } else {
            out.push(normalized);
        }
    }
    out
}

fn skip_link_ws(s: &str, i: &mut usize) -> Option<usize> {
    let start = *i;
    let mut seen_newline = false;
    let bytes = s.as_bytes();
    while *i < bytes.len() {
        match bytes[*i] {
            b' ' | b'\t' => *i += 1,
            b'\n' => {
                if seen_newline {
                    return None;
                }
                seen_newline = true;
                *i += 1;
            }
            _ => break,
        }
    }
    Some(*i - start)
}

fn parse_link_tail(s: &str) -> Option<(String, Option<String>, usize)> {
    let bytes = s.as_bytes();
    if bytes.first() != Some(&b'(') {
        return None;
    }
    let mut i = 1;
    skip_link_ws(s, &mut i)?;
    if bytes.get(i) == Some(&b')') {
        return Some((String::new(), None, i + 1));
    }
    let mut dest = String::new();
    if bytes.get(i) == Some(&b'<') {
        i += 1;
        let mut closed = false;
        while i < bytes.len() {
            match bytes[i] {
                b'\n' | b'<' => return None,
                b'>' => {
                    i += 1;
                    closed = true;
                    break;
                }
                b'\\' => {
                    if let Some(&next_b) = bytes.get(i + 1) {
                        if next_b.is_ascii_punctuation() {
                            dest.push(next_b as char);
                            i += 2;
                            continue;
                        }
                    }
                    dest.push('\\');
                    i += 1;
                }
                _ => {
                    let ch = s[i..].chars().next().unwrap();
                    dest.push(ch);
                    i += ch.len_utf8();
                }
            }
        }
        if !closed {
            return None;
        }
    } else {
        let mut paren_depth = 0usize;
        while i < bytes.len() {
            let b = bytes[i];
            if b <= 0x20 || b == 0x7F {
                break;
            }
            match b {
                b'\\' => {
                    if let Some(&next_b) = bytes.get(i + 1) {
                        if next_b.is_ascii_punctuation() {
                            dest.push(next_b as char);
                            i += 2;
                            continue;
                        }
                    }
                    dest.push('\\');
                    i += 1;
                }
                b'(' => {
                    paren_depth += 1;
                    dest.push('(');
                    i += 1;
                }
                b')' => {
                    if paren_depth == 0 {
                        break;
                    }
                    paren_depth -= 1;
                    dest.push(')');
                    i += 1;
                }
                _ => {
                    let ch = s[i..].chars().next().unwrap();
                    dest.push(ch);
                    i += ch.len_utf8();
                }
            }
        }
        if paren_depth != 0 {
            return None;
        }
    }
    let ws_after_dest = skip_link_ws(s, &mut i)?;
    if bytes.get(i) == Some(&b')') {
        return Some((dest, None, i + 1));
    }
    if ws_after_dest == 0 {
        return None;
    }
    let open_q = *bytes.get(i)?;
    let close_q = match open_q {
        b'"' => b'"',
        b'\'' => b'\'',
        b'(' => b')',
        _ => return None,
    };
    i += 1;
    let mut title = String::new();
    let mut closed = false;
    while i < bytes.len() {
        let b = bytes[i];
        if b == close_q {
            i += 1;
            closed = true;
            break;
        }
        if open_q == b'(' && b == b'(' {
            return None;
        }
        if b == b'\\' {
            if let Some(&next_b) = bytes.get(i + 1) {
                if next_b.is_ascii_punctuation() {
                    title.push(next_b as char);
                    i += 2;
                    continue;
                }
            }
            title.push('\\');
            i += 1;
        } else {
            let ch = s[i..].chars().next().unwrap();
            title.push(ch);
            i += ch.len_utf8();
        }
    }
    if !closed {
        return None;
    }
    skip_link_ws(s, &mut i)?;
    if bytes.get(i) != Some(&b')') {
        return None;
    }
    Some((dest, Some(title), i + 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_cjk_bold_and_nested_emphasis() {
        assert_eq!(
            parse_inlines("**语法制导定义（SDD）**是一个"),
            vec![
                Inline::Strong(vec![Inline::Text("语法制导定义（SDD）".to_string())]),
                Inline::Text("是一个".to_string()),
            ]
        );
        assert_eq!(
            parse_inlines("***加粗**斜体*"),
            vec![Inline::Emphasis(vec![
                Inline::Strong(vec![Inline::Text("加粗".to_string())]),
                Inline::Text("斜体".to_string()),
            ])]
        );
        assert_eq!(
            parse_inlines("***加粗斜体***"),
            vec![Inline::Emphasis(vec![Inline::Strong(vec![Inline::Text(
                "加粗斜体".to_string()
            )])])]
        );
    }
    #[test]
    fn test_windows_image_and_complex_links() {
        assert_eq!(
            parse_inlines(r"![image-20261103164631519](.\pictures\image-20261103164631519.png)"),
            vec![Inline::Image {
                dest: r".\pictures\image-20261103164631519.png".to_string(),
                title: None,
                alt: vec![Inline::Text("image-20261103164631519".to_string())],
            }]
        );
        assert_eq!(
            parse_inlines(r#"[*编译*](https://a.com/x_(1) "标题")"#),
            vec![Inline::Link {
                dest: "https://a.com/x_(1)".to_string(),
                title: Some("标题".to_string()),
                children: vec![Inline::Emphasis(vec![Inline::Text("编译".to_string())])],
            }]
        );
    }
    #[test]
    fn test_link_precedence_isolation_and_nesting_rules() {
        assert_eq!(
            parse_inlines("*[link](url*text)*"),
            vec![Inline::Emphasis(vec![Inline::Link {
                dest: "url*text".to_string(),
                title: None,
                children: vec![Inline::Text("link".to_string())],
            }])]
        );
        assert_eq!(
            parse_inlines("[a *b](url) c*"),
            vec![
                Inline::Link {
                    dest: "url".to_string(),
                    title: None,
                    children: vec![Inline::Text("a *b".to_string())],
                },
                Inline::Text(" c*".to_string()),
            ]
        );
        assert_eq!(
            parse_inlines("[outer [inner](u1)](u2)"),
            vec![
                Inline::Text("[outer ".to_string()),
                Inline::Link {
                    dest: "u1".to_string(),
                    title: None,
                    children: vec![Inline::Text("inner".to_string())],
                },
                Inline::Text("](u2)".to_string()),
            ]
        );
        assert_eq!(
            parse_inlines("[![pic](a.png)](https://b.com)"),
            vec![Inline::Link {
                dest: "https://b.com".to_string(),
                title: None,
                children: vec![Inline::Image {
                    dest: "a.png".to_string(),
                    title: None,
                    alt: vec![Inline::Text("pic".to_string())],
                }],
            }]
        );
    }
    #[test]
    fn test_math_code_strikethrough_and_fallback() {
        assert_eq!(
            parse_inlines(r"计算 `3*5` 与 $T'\to*FT'_1$，约 ~10ms，~~已废弃~~，[未闭合"),
            vec![
                Inline::Text("计算 ".to_string()),
                Inline::CodeSpan("3*5".to_string()),
                Inline::Text(" 与 ".to_string()),
                Inline::InlineMath(r"T'\to*FT'_1".to_string()),
                Inline::Text("，约 ~10ms，".to_string()),
                Inline::Strikethrough(vec![Inline::Text("已废弃".to_string())]),
                Inline::Text("，[未闭合".to_string()),
            ]
        );
    }
}