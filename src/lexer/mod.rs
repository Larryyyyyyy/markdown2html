pub mod block;
pub mod inline;

pub fn normalize(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push('\n');
            }
            '\0' => out.push('\u{FFFD}'),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_normalize_crlf_and_nul() {
        assert_eq!(normalize("# Title\r\n\r\nA\0B\r"), "# Title\n\nA\u{FFFD}B\n");
    }
}