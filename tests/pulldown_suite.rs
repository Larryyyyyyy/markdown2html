#[path = "pulldown/blockquotes_tags.rs"]
mod blockquotes_tags;
#[path = "pulldown/case_sensitive_refdef.rs"]
mod case_sensitive_refdef;
#[path = "pulldown/cjk_friendly_emphasis.rs"]
mod cjk_friendly_emphasis;
#[path = "pulldown/container_extensions.rs"]
mod container_extensions;
#[path = "pulldown/definition_lists.rs"]
mod definition_lists;
#[path = "pulldown/footnotes.rs"]
mod footnotes;
#[path = "pulldown/gfm_strikethrough.rs"]
mod gfm_strikethrough;
#[path = "pulldown/gfm_table.rs"]
mod gfm_table;
#[path = "pulldown/gfm_tasklist.rs"]
mod gfm_tasklist;
#[path = "pulldown/heading_attrs.rs"]
mod heading_attrs;
#[path = "pulldown/highlight.rs"]
mod highlight;
#[path = "pulldown/math.rs"]
mod math;
#[path = "pulldown/metadata_blocks.rs"]
mod metadata_blocks;
#[path = "pulldown/old_footnotes.rs"]
mod old_footnotes;
#[path = "pulldown/regression.rs"]
mod regression;
#[path = "pulldown/smart_punct.rs"]
mod smart_punct;
#[path = "pulldown/spec.rs"]
mod spec;
#[path = "pulldown/strikethrough.rs"]
mod strikethrough;
#[path = "pulldown/super_sub.rs"]
mod super_sub;
#[path = "pulldown/table.rs"]
mod table;
#[path = "pulldown/wikilinks.rs"]
mod wikilinks;

pub fn test_markdown_html(original: &str, expected: &str, _: &str) {
    let actual = normalize_html(&markdown2html::compile_fragment(original));
    let expected = normalize_expected_math(&normalize_html(expected));
    assert_eq!(
        actual, expected,
        "\n=== Markdown Input ===\n{:?}\n",
        original
    );
}

fn normalize_html(html: &str) -> String {
    html.trim()
        .replace("<br />", "<br>")
        .replace("<hr />", "<hr>")
}

fn normalize_expected_math(html: &str) -> String {
    html.replace(r#"<span class="math math-inline">"#, "$")
        .replace(r#"<span class="math math-display">"#, "$$")
        .replace("</span>", "$")
}