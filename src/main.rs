use std::env;
use std::fs;

const DEFAULT_SAMPLE: &str = r#"
# 5.1 语法制导定义

**语法制导定义（Syntax-Directed Definition，SDD）**是一个概念。

> [!tip]
>
> | 编号 | 产生式 | 语义规则 |
> | ---- | ------ | -------- |
> | 1 | $E\to E+T|T$ | $E.type=T.type\\E.code=T.code$ |
>
> - 列表项中的 `3*5` 与 `$5` 价格测试
>   > 二级引用里的单行块公式：
>   > $$E = mc^2$$
"#;

fn inspect_markdown(raw: &str) {
    let normalized = markdown2html::lexer::normalize(raw);
    println!("{}\n\n", normalized);
    for (idx, line) in normalized.split('\n').enumerate() {
        let line_no = idx + 1;
        let mut cur = markdown2html::lexer::block::LineCursor::new(line);
        let mut prefixes: Vec<markdown2html::lexer::block::BlockPrefix> = Vec::new();
        loop {
            if cur.try_consume_blockquote() {
                prefixes.push(markdown2html::lexer::block::BlockPrefix::BlockQuote);
            } else if let Some(list_item) = cur.try_consume_list_marker() {
                prefixes.push(list_item);
            } else {
                break;
            }
        }
        let leaf = cur.scan_leaf_start();
        println!("L{:03} | raw: {:?}", line_no, line);
        if !prefixes.is_empty() {
            println!("     | prefixes: {:?}", prefixes);
        }
        println!("     | leaf: {:?}", leaf);
        let inline_payload = match &leaf {
            markdown2html::lexer::block::LeafStart::AtxHeading { content, .. } => Some(*content),
            markdown2html::lexer::block::LeafStart::Text(text) => Some(*text),
            _ => None,
        };
        if let Some(payload) = inline_payload {
            if payload.contains('|') {
                println!("     | table_cells: {:?}", markdown2html::lexer::block::split_table_cells(payload));
            }
            let tokens = markdown2html::lexer::inline::InlineLexer::new(payload).tokenize();
            println!("     | inline tokens:");
            for tok in tokens {
                println!(
                    "     |   [{:>2}..{:>2}] {:?}",
                    tok.span.start, tok.span.end, tok.kind
                );
            }
        }
        println!();
    }
}

fn main() {
    
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_lexer() {
        crate::inspect_markdown(crate::DEFAULT_SAMPLE);
    }
    #[test]
    fn test_parser() {
        let _detection = markdown2html::parser::parse(crate::DEFAULT_SAMPLE);
        println!("Ok");
    }
}