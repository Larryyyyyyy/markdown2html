use std::fs;
use std::path::{Path, PathBuf};

fn render(markdown: &str) -> String {
    markdown2html::compile_page(markdown, "")
}

#[test]
fn generate_simple_mine_html() {
    let simple_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("complex");
    let mut md_files: Vec<PathBuf> = fs::read_dir(&simple_dir)
        .expect("Read tests/complex fails")
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.eq_ignore_ascii_case("md"))
                    .unwrap_or(false)
        })
        .collect();
    md_files.sort();
    for md_path in &md_files {
        let stem = md_path
            .file_stem()
            .expect("Invalid filename")
            .to_string_lossy();
        let out_path = simple_dir.join(format!("{}_mine.html", stem));
        let markdown = fs::read_to_string(md_path)
            .unwrap_or_else(|e| panic!("Read {} Fail: {}", md_path.display(), e));
        let html = render(&markdown);
        fs::write(&out_path, &html)
            .unwrap_or_else(|e| panic!("Read {} Fail: {}", out_path.display(), e));
        println!(
            "[OK] {} -> {}",
            md_path.file_name().unwrap().to_string_lossy(),
            out_path.file_name().unwrap().to_string_lossy()
        );
    }
}