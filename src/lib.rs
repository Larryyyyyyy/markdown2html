pub mod grammar;
pub mod lexer;
pub mod parser;
pub mod transform;
pub mod render;

use render::{render_full_page, render_html_with_options, RenderOptions};
use transform::Pipeline;

pub fn compile_fragment(markdown: &str) -> String {
    let mut doc = parser::parse(markdown);
    Pipeline::default_blog().run(&mut doc);
    render_html_with_options(&doc, &RenderOptions::default())
}

pub fn compile_page(markdown: &str, title: &str) -> String {
    let mut doc = parser::parse(markdown);
    Pipeline::default_blog().run(&mut doc);
    render_full_page(&doc, title, &RenderOptions::default())
}