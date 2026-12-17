use serde::Deserialize;
use std::collections::BTreeMap;

fn render(markdown: &str) -> String {
    markdown2html::compile_fragment(markdown)
}

#[derive(Debug, Deserialize)]
struct SpecCase {
    markdown: String,
    html: String,
    example: usize,
    section: String,
}

fn normalize_html(html: &str) -> String {
    html.trim()
        .replace("<br />", "<br>")
        .replace("<hr />", "<hr>")
}

#[test]
fn test_commonmark_supported_subset() {
    let raw_json = include_str!("commonmark/spec.json");
    let all_cases: Vec<SpecCase> = serde_json::from_str(raw_json)
        .expect("Failed to parse spec.json");
    let mut stats: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut failures = Vec::new();
    for case in &all_cases {
        let entry = stats.entry(case.section.as_str()).or_insert((0, 0));
        entry.1 += 1;
        let actual = normalize_html(&render(&case.markdown));
        let expected = normalize_html(&case.html);
        if actual == expected {
            entry.0 += 1;
        } else {
            failures.push((case, actual, expected));
        }
    }
    println!("\n| CommonMark Chapter | Passes | Total | Rate |");
    println!("| :--- | :---: | :---: | :---: |");
    let (mut total_pass, mut total_run) = (0, 0);
    for (section, (pass, total)) in &stats {
        total_pass += pass;
        total_run += total;
        let rate = (*pass as f64 / *total as f64) * 100.0;
        println!("| {} | {} | {} | {:.1}% |", section, pass, total, rate);
    }
    println!(
        "| **Total** | **{}** | **{}** | **{:.1}%** |\n",
        total_pass,
        total_run,
        (total_pass as f64 / total_run as f64) * 100.0
    );
    if !failures.is_empty() {
        for (case, actual, expected) in failures.iter().take(15) {
            eprintln!(
                "--- FAIL: Example #{} [{}] ---\nInput:    {:?}\nExpected: {:?}\nActual:   {:?}\n",
                case.example, case.section, case.markdown, expected, actual
            );
        }
        panic!(
            "CommonMark subset regression failed: {} / {} cases failed.",
            failures.len(),
            total_run
        );
    }
}