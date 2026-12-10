use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

fn run_marmite(input: &str, args: &[&str]) -> std::process::Output {
    let mut all_args = vec!["run", "--quiet", "--", input];
    all_args.extend_from_slice(args);
    Command::new("cargo")
        .args(&all_args)
        .output()
        .expect("Failed to execute marmite")
}

/// Creates an input folder with a marmite.yaml on the root and two
/// markdown files inside a `content` subfolder, one linking to the other.
fn create_site(dir: &Path) {
    fs::create_dir_all(dir.join("content")).unwrap();
    fs::write(
        dir.join("marmite.yaml"),
        "name: Selective Test Site\ntagline: Testing selective rendering\nlanguage: pt\n",
    )
    .unwrap();
    fs::write(
        dir.join("content").join("first.md"),
        "# First Page\n\nSee the [second page](second.md) for more.\n\n```rust\nfn main() {}\n```\n",
    )
    .unwrap();
    fs::write(
        dir.join("content").join("second.md"),
        "---\ntitle: Second Page\nslug: custom-slug\ntags: testing\n---\n\nSecond page content.",
    )
    .unwrap();
}

/// A standalone page must be openable on its own: inline CSS only,
/// no stylesheets, scripts or static assets, no site header/menu/footer.
fn assert_standalone(html: &str) {
    assert!(html.contains("<style>"), "missing inline <style>");
    assert!(
        !html.contains("rel=\"stylesheet\""),
        "must not link stylesheets"
    );
    assert!(!html.contains("<script"), "must not include scripts");
    assert!(
        !html.contains("static/"),
        "must not reference static assets"
    );
    assert!(!html.contains("<nav"), "must not render a menu");
    assert!(!html.contains("<header"), "must not render a header");
    assert!(!html.contains("<footer"), "must not render a footer");
}

/// Only HTML files may be written: no static/, media/, favicon, robots...
fn assert_only_html(dir: &Path, expected: &[&str]) {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    let mut expected: Vec<String> = expected.iter().map(ToString::to_string).collect();
    expected.sort();
    assert_eq!(names, expected);
}

#[test]
fn test_selective_single_file_to_folder() {
    let temp_dir = TempDir::new().unwrap();
    create_site(temp_dir.path());
    let input_file = temp_dir.path().join("content").join("first.md");
    let output_dir = temp_dir.path().join("out");

    let output = run_marmite(
        input_file.to_str().unwrap(),
        &[output_dir.to_str().unwrap()],
    );
    assert!(output.status.success());

    // Exactly one self-contained HTML file, named by the standard slug rules
    assert_only_html(&output_dir, &["first.html"]);
    let page = fs::read_to_string(output_dir.join("first.html")).unwrap();
    assert!(page.contains("First Page"));
    assert_standalone(&page);

    // Syntax highlighting CSS is inlined
    assert!(page.contains("pre.marmite-code"));

    // Internal links are disabled: .md references stay intact
    assert!(page.contains("href=\"second.md\""));
}

#[test]
fn test_selective_single_file_to_explicit_html_file() {
    let temp_dir = TempDir::new().unwrap();
    create_site(temp_dir.path());
    let input_file = temp_dir.path().join("content").join("first.md");
    let output_dir = temp_dir.path().join("rendered");
    let output_file = output_dir.join("custom-name.html");

    let output = run_marmite(
        input_file.to_str().unwrap(),
        &[output_file.to_str().unwrap()],
    );
    assert!(output.status.success());

    // The page is written to the exact requested path, nothing else
    assert_only_html(&output_dir, &["custom-name.html"]);
    let page = fs::read_to_string(&output_file).unwrap();
    assert!(page.contains("First Page"));
    assert_standalone(&page);
}

#[test]
fn test_selective_single_file_default_output_next_to_source() {
    let temp_dir = TempDir::new().unwrap();
    create_site(temp_dir.path());
    let input_file = temp_dir.path().join("content").join("first.md");

    let output = run_marmite(input_file.to_str().unwrap(), &[]);
    assert!(output.status.success());

    // Only first.html is added next to the sources
    assert_only_html(
        &temp_dir.path().join("content"),
        &["first.html", "first.md", "second.md"],
    );
}

#[test]
fn test_selective_multiple_files_with_index_listing() {
    let temp_dir = TempDir::new().unwrap();
    create_site(temp_dir.path());
    let first = temp_dir.path().join("content").join("first.md");
    let second = temp_dir.path().join("content").join("second.md");
    let output_dir = temp_dir.path().join("out");

    let output = run_marmite(
        first.to_str().unwrap(),
        &[second.to_str().unwrap(), output_dir.to_str().unwrap()],
    );
    assert!(output.status.success());

    // One page per file (frontmatter slug respected) and a single index,
    // no pagination pages and no assets
    assert_only_html(
        &output_dir,
        &["custom-slug.html", "first.html", "index.html"],
    );

    // The index is a standalone listing linking to the rendered pages
    let index = fs::read_to_string(output_dir.join("index.html")).unwrap();
    assert_standalone(&index);
    assert!(index.contains("Selective Test Site"));
    assert!(index.contains("href=\"first.html\""));
    assert!(index.contains("href=\"custom-slug.html\""));

    // Links between the selected files are resolved to the generated slugs
    let page = fs::read_to_string(output_dir.join("first.html")).unwrap();
    assert_standalone(&page);
    assert!(page.contains("href=\"custom-slug.html\""));
}

#[test]
fn test_selective_missing_file_fails() {
    let temp_dir = TempDir::new().unwrap();
    let missing = temp_dir.path().join("missing.md");

    let output = run_marmite(missing.to_str().unwrap(), &[]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Input file does not exist"));
}

#[test]
fn test_selective_config_discovered_from_ancestor_folder() {
    let temp_dir = TempDir::new().unwrap();
    create_site(temp_dir.path());
    // The file lives in content/, the marmite.yaml in the root folder:
    // marmite must walk up to find the config (language: pt)
    let input_file = temp_dir.path().join("content").join("first.md");
    let output_dir = temp_dir.path().join("out");

    let output = run_marmite(
        input_file.to_str().unwrap(),
        &[output_dir.to_str().unwrap()],
    );
    assert!(output.status.success());

    let page = fs::read_to_string(output_dir.join("first.html")).unwrap();
    assert!(page.contains("<html lang=\"pt\">"));
}

#[test]
fn test_selective_user_can_override_standalone_template() {
    let temp_dir = TempDir::new().unwrap();
    create_site(temp_dir.path());
    fs::create_dir_all(temp_dir.path().join("templates")).unwrap();
    fs::write(
        temp_dir.path().join("templates").join("standalone.html"),
        "<html><body>CUSTOM {{ content.title }}</body></html>",
    )
    .unwrap();
    let input_file = temp_dir.path().join("content").join("first.md");
    let output_dir = temp_dir.path().join("out");

    let output = run_marmite(
        input_file.to_str().unwrap(),
        &[output_dir.to_str().unwrap()],
    );
    assert!(output.status.success());

    let page = fs::read_to_string(output_dir.join("first.html")).unwrap();
    assert!(page.contains("CUSTOM First Page"));
}

#[test]
fn test_selective_rejects_serve() {
    let temp_dir = TempDir::new().unwrap();
    create_site(temp_dir.path());
    let input_file = temp_dir.path().join("content").join("first.md");

    let output = run_marmite(input_file.to_str().unwrap(), &["--serve"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--watch and --serve are not supported"));
}
