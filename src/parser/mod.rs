use crate::grammar::Document;
use crate::parser::block::parse_blocks_with_inline;
use crate::parser::inline::parse_inlines;

pub fn parse(input: &str) -> Document {
    parse_blocks_with_inline(input, parse_inlines)
}

pub mod block;
pub mod inline;