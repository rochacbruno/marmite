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
        "name: Selective Test Site\ntagline: Testing selective rendering",
    )
    .unwrap();
    fs::write(
        dir.join("content").join("first.md"),
        "# First Page\n\nSee the [second page](second.md) for more.",
    )
    .unwrap();
    fs::write(
        dir.join("content").join("second.md"),
        "---\ntitle: Second Page\nslug: custom-slug\ntags: testing\n---\n\nSecond page content.",
    )
    .unwrap();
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

    // The page is rendered with the standard slug rules
    let page = fs::read_to_string(output_dir.join("first.html")).unwrap();
    assert!(page.contains("First Page"));
    assert!(page.contains("Selective Test Site"));

    // Theme/static assets are copied so the page is styled
    assert!(output_dir.join("static").join("marmite.css").exists());

    // Single file mode: no index.html, feeds or taxonomy pages
    assert!(!output_dir.join("index.html").exists());
    assert!(!output_dir.join("index.rss").exists());
    assert!(!output_dir.join("tags.html").exists());

    // Internal links are disabled: .md references stay intact
    assert!(page.contains("href=\"second.md\""));
}

#[test]
fn test_selective_single_file_to_explicit_html_file() {
    let temp_dir = TempDir::new().unwrap();
    create_site(temp_dir.path());
    let input_file = temp_dir.path().join("content").join("first.md");
    let output_file = temp_dir.path().join("rendered").join("custom-name.html");

    let output = run_marmite(
        input_file.to_str().unwrap(),
        &[output_file.to_str().unwrap()],
    );
    assert!(output.status.success());

    // The page is written to the exact requested path
    assert!(output_file.exists());
    let page = fs::read_to_string(&output_file).unwrap();
    assert!(page.contains("First Page"));
    // Assets are placed next to the file
    assert!(output_file
        .parent()
        .unwrap()
        .join("static")
        .join("marmite.css")
        .exists());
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

    // Both pages are rendered; frontmatter slug is respected
    assert!(output_dir.join("first.html").exists());
    assert!(output_dir.join("custom-slug.html").exists());

    // An index.html listing is generated from list.html
    let index = fs::read_to_string(output_dir.join("index.html")).unwrap();
    assert!(index.contains("First Page"));
    assert!(index.contains("Second Page"));

    // Links between the selected files are resolved to the generated slugs
    let page = fs::read_to_string(output_dir.join("first.html")).unwrap();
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
    // marmite must walk up to find the config and use its name/tagline
    let input_file = temp_dir.path().join("content").join("first.md");
    let output_dir = temp_dir.path().join("out");

    let output = run_marmite(
        input_file.to_str().unwrap(),
        &[output_dir.to_str().unwrap()],
    );
    assert!(output.status.success());

    let page = fs::read_to_string(output_dir.join("first.html")).unwrap();
    assert!(page.contains("Selective Test Site"));
    assert!(page.contains("Testing selective rendering"));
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
