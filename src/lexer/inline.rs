use std::borrow::Cow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineToken<'a> {
    pub kind: InlineTokenKind<'a>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineTokenKind<'a> {
    Text(&'a str),
    /// '\' + ASCII 标点，保留转义后的字面字符
    Escape(char),
    /// 已剥离首尾反引号及规范首尾单空格的原始代码
    CodeSpan(Cow<'a, str>),
    InlineMath(&'a str),
    /// 已剥离首尾 $ 的原始 LaTeX
    DelimiterRun {
        /// '*', '_', '~'
        ch: char,
        len: usize,
        can_open: bool,
        can_close: bool,
    },
    /// '['
    OpenBracket,
    /// '!['
    ImageStart,
    /// ']'
    CloseBracket,
    /// '\n'
    SoftBreak,
    /// "  \n" 或 "\\\n"
    HardBreak,
}

pub struct InlineLexer<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> InlineLexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self { src, pos: 0 }
    }

    pub fn tokenize(&mut self) -> Vec<InlineToken<'a>> {
        let mut tokens = Vec::new();
        while let Some(tok) = self.next_token() {
            if let (
                Some(InlineToken {
                    kind: InlineTokenKind::Text(prev_text),
                    span: prev_span,
                }),
                InlineTokenKind::Text(_),
            ) = (tokens.last_mut(), &tok.kind)
            {
                if prev_span.end == tok.span.start {
                    prev_span.end = tok.span.end;
                    *prev_text = &self.src[prev_span.start..prev_span.end];
                    continue;
                }
            }
            tokens.push(tok);
        }
        tokens
    }

    pub fn set_pos(&mut self, pos: usize) {
        self.pos = pos;
    }

    fn peek_char(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    pub fn next_token(&mut self) -> Option<InlineToken<'a>> {
        let ch = self.peek_char()?;
        match ch {
            '\\' => Some(self.scan_backslash()),
            '`' => Some(self.scan_code_span()),
            '$' => Some(self.scan_inline_math()),
            '*' | '_' | '~' => Some(self.scan_delimiter_run(ch)),
            '[' => Some(self.emit_single(InlineTokenKind::OpenBracket, 1)),
            ']' => Some(self.emit_single(InlineTokenKind::CloseBracket, 1)),
            '!' if self.src[self.pos..].starts_with("![") => {
                Some(self.emit_single(InlineTokenKind::ImageStart, 2))
            }
            '\n' => Some(self.emit_single(InlineTokenKind::SoftBreak, 1)),
            _ => Some(self.scan_text_or_hard_break()),
        }
    }

    fn emit_single(&mut self, kind: InlineTokenKind<'a>, byte_len: usize) -> InlineToken<'a> {
        let start = self.pos;
        self.pos += byte_len;
        InlineToken { kind, span: Span { start, end: self.pos } }
    }

    fn scan_backslash(&mut self) -> InlineToken<'a> {
        let start = self.pos;
        let after = &self.src[start + 1..];
        if let Some(next_ch) = after.chars().next() {
            if next_ch == '\n' {
                self.pos = start + 2;
                return InlineToken {
                    kind: InlineTokenKind::HardBreak,
                    span: Span {
                        start,
                        end: self.pos,
                    },
                };
            }
            if next_ch.is_ascii_punctuation() {
                self.pos = start + 1 + next_ch.len_utf8();
                return InlineToken {
                    kind: InlineTokenKind::Escape(next_ch),
                    span: Span {
                        start,
                        end: self.pos,
                    },
                };
            }
        }
        self.pos += 1;
        InlineToken {
            kind: InlineTokenKind::Text(&self.src[start..self.pos]),
            span: Span {
                start,
                end: self.pos,
            },
        }
    }

    fn scan_code_span(&mut self) -> InlineToken<'a> {
        let start = self.pos;
        let rest = &self.src[start..];
        let open_len = rest.bytes().take_while(|&b| b == b'`').count();
        let search_start = start + open_len;
        let bytes = self.src.as_bytes();
        let mut i = search_start;
        while i < bytes.len() {
            if bytes[i] == b'`' {
                let run_start = i;
                while i < bytes.len() && bytes[i] == b'`' {
                    i += 1;
                }
                if i - run_start == open_len {
                    let raw = &self.src[search_start..run_start];
                    self.pos = i;
                    return InlineToken {
                        kind: InlineTokenKind::CodeSpan(normalize_code_span(raw)),
                        span: Span { start, end: i },
                    };
                }
            } else {
                i += 1;
            }
        }
        self.pos = search_start;
        InlineToken {
            kind: InlineTokenKind::Text(&self.src[start..self.pos]),
            span: Span {
                start,
                end: self.pos,
            },
        }
    }

    fn scan_inline_math(&mut self) -> InlineToken<'a> {
        let start = self.pos;
        let rest = &self.src[start..];
        let dollar_run = rest.bytes().take_while(|&b| b == b'$').count();
        if dollar_run > 1 {
            self.pos += dollar_run;
            return InlineToken {
                kind: InlineTokenKind::Text(&self.src[start..self.pos]),
                span: Span {
                    start,
                    end: self.pos,
                },
            };
        }
        let after_open = &self.src[start + 1..];
        if let Some(first) = after_open.chars().next() {
            if !first.is_whitespace() && first != '$' {
                for (idx, ch) in after_open.char_indices() {
                    if ch == '$' && idx > 0 {
                        let inner = &after_open[..idx];
                        let prev = inner.chars().next_back();
                        if prev.map_or(true, |c| c.is_whitespace()) {
                            continue;
                        }
                        if !ends_with_odd_backslashes(inner) {
                            self.pos = start + 1 + idx + 1;
                            return InlineToken {
                                kind: InlineTokenKind::InlineMath(inner),
                                span: Span {
                                    start,
                                    end: self.pos,
                                },
                            };
                        }
                    }
                }
            }
        }
        self.pos += 1;
        InlineToken {
            kind: InlineTokenKind::Text(&self.src[start..self.pos]),
            span: Span {
                start,
                end: self.pos,
            },
        }
    }

    fn scan_delimiter_run(&mut self, ch: char) -> InlineToken<'a> {
        let start = self.pos;
        while self.src[self.pos..].starts_with(ch) {
            self.pos += ch.len_utf8();
        }
        let end = self.pos;
        let len = end - start;
        let before = self.src[..start].chars().next_back();
        let after = self.src[end..].chars().next();
        let (can_open, can_close) = compute_flanking(ch, before, after);
        InlineToken {
            kind: InlineTokenKind::DelimiterRun {
                ch,
                len,
                can_open,
                can_close,
            },
            span: Span { start, end },
        }
    }

    fn scan_text_or_hard_break(&mut self) -> InlineToken<'a> {
        let start = self.pos;
        let rest = &self.src[start..];
        let leading_spaces = rest.bytes().take_while(|&b| b == b' ').count();
        if leading_spaces > 0 && rest.as_bytes().get(leading_spaces) == Some(&b'\n') {
            self.pos += leading_spaces + 1;
            let kind = if leading_spaces >= 2 {
                InlineTokenKind::HardBreak
            } else {
                InlineTokenKind::SoftBreak
            };
            return InlineToken {
                kind,
                span: Span {
                    start,
                    end: self.pos,
                },
            };
        }
        let mut i = start;
        while i < self.src.len() {
            let s = &self.src[i..];
            let b = s.as_bytes()[0];
            if i > start {
                if matches!(
                    b,
                    b'\\' | b'`' | b'$' | b'*' | b'_' | b'~' | b'[' | b']' | b'\n'
                ) {
                    break;
                }
                if b == b'!' && s.starts_with("![") {
                    break;
                }
                if b == b' ' {
                    let sp = s.bytes().take_while(|&c| c == b' ').count();
                    if s.as_bytes().get(sp) == Some(&b'\n') {
                        break;
                    }
                }
            }
            let ch = s.chars().next().unwrap();
            i += ch.len_utf8();
        }
        self.pos = i;
        InlineToken {
            kind: InlineTokenKind::Text(&self.src[start..i]),
            span: Span { start, end: i },
        }
    }
}

fn ends_with_odd_backslashes(s: &str) -> bool {
    let count = s.bytes().rev().take_while(|&b| b == b'\\').count();
    count % 2 == 1
}

fn normalize_code_span(raw: &str) -> Cow<'_, str> {
    let mut cow = if raw.contains('\n') {
        Cow::Owned(raw.replace('\n', " "))
    } else {
        Cow::Borrowed(raw)
    };
    let bytes = cow.as_bytes();
    let should_strip = bytes.len() >= 2
        && bytes[0] == b' '
        && bytes[bytes.len() - 1] == b' '
        && bytes.iter().any(|&b| b != b' ');
    if should_strip {
        cow = match cow {
            Cow::Borrowed(s) => Cow::Borrowed(&s[1..s.len() - 1]),
            Cow::Owned(mut s) => {
                s.pop();
                s.remove(0);
                Cow::Owned(s)
            }
        };
    }
    cow
}

fn is_cjk(c: char) -> bool {
    matches!(
        c as u32,
        0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0xF900..=0xFAFF | 0x3040..=0x30FF | 0xAC00..=0xD7AF
    )
}

fn is_unicode_punct(c: char) -> bool {
    c.is_ascii_punctuation() || matches!(c as u32, 0x2000..=0x206F | 0x3000..=0x303F | 0xFF00..=0xFFEF)
}

pub fn compute_flanking(ch: char, before: Option<char>, after: Option<char>) -> (bool, bool) {
    let before_ws = before.map_or(true, |c| c.is_whitespace());
    let after_ws = after.map_or(true, |c| c.is_whitespace());
    let before_punct = before.map_or(false, is_unicode_punct);
    let after_punct = after.map_or(false, is_unicode_punct);
    let before_cjk = before.map_or(false, is_cjk);
    let after_cjk = after.map_or(false, is_cjk);
    let left = !after_ws && (!after_punct || before_ws || before_punct || before_cjk);
    let right = !before_ws && (!before_punct || after_ws || after_punct || after_cjk);
    match ch {
        '*' | '~' => (left, right),
        '_' => (
            left && (!right || before_punct),
            right && (!left || after_punct),
        ),
        _ => (false, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cjk_bold_flanking_and_snake_case() {
        let tokens = InlineLexer::new("**语法制导定义（SDD）**是一个").tokenize();
        assert!(matches!(
            tokens[0].kind,
            InlineTokenKind::DelimiterRun {
                ch: '*',
                len: 2,
                can_open: true,
                can_close: false
            }
        ));
        assert!(matches!(
            tokens[2].kind,
            InlineTokenKind::DelimiterRun {
                ch: '*',
                len: 2,
                can_open: true,
                can_close: true
            }
        ));
        let snake = InlineLexer::new("snake_case_name").tokenize();
        assert!(matches!(
            snake[1].kind,
            InlineTokenKind::DelimiterRun {
                ch: '_',
                len: 1,
                can_open: false,
                can_close: false
            }
        ));
    }
    #[test]
    fn test_code_span_normalization_and_fallback() {
        let tokens = InlineLexer::new("`` `a` `` 与 ```unclosed``").tokenize();
        assert_eq!(tokens[0].kind, InlineTokenKind::CodeSpan(Cow::Borrowed("`a`")));
        assert_eq!(tokens[1].kind, InlineTokenKind::Text(" 与 ```unclosed``"));
    }
    #[test]
    fn test_inline_math_protection_and_currency_fallback() {
        let math = InlineLexer::new(r"$E.type=T.type\\E.code=T.code$ 和 $0$、$1$").tokenize();
        assert_eq!(
            math[0].kind,
            InlineTokenKind::InlineMath(r"E.type=T.type\\E.code=T.code")
        );
        assert_eq!(math[2].kind, InlineTokenKind::InlineMath("0"));
        assert_eq!(math[4].kind, InlineTokenKind::InlineMath("1"));
        let price = InlineLexer::new("价格 $5 和 $10 美元").tokenize();
        assert_eq!(price.len(), 1);
        assert_eq!(price[0].kind, InlineTokenKind::Text("价格 $5 和 $10 美元"));
    }
    #[test]
    fn test_breaks_and_escapes() {
        let tokens = InlineLexer::new("第一行  \n第二行\\\n\\*转义\\a").tokenize();
        assert_eq!(tokens[0].kind, InlineTokenKind::Text("第一行"));
        assert_eq!(tokens[1].kind, InlineTokenKind::HardBreak);
        assert_eq!(tokens[2].kind, InlineTokenKind::Text("第二行"));
        assert_eq!(tokens[3].kind, InlineTokenKind::HardBreak);
        assert_eq!(tokens[4].kind, InlineTokenKind::Escape('*'));
        assert_eq!(tokens[5].kind, InlineTokenKind::Text("转义\\a"));
    }
}