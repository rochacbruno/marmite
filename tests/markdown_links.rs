use std::fs;
use std::process::Command;
use tempfile::TempDir;

#[test]
fn relative_markdown_links_resolve_to_generated_pages() {
    let temp = TempDir::new().unwrap();
    let input = temp.path().join("input");
    let content = input.join("content");
    let output = temp.path().join("output");
    fs::create_dir_all(content.join("guides")).unwrap();
    fs::create_dir_all(input.join("templates")).unwrap();
    fs::write(
        input.join("marmite.yaml"),
        "name: Links\ntoc: true\ncheck_internal_links: true\nstrict_internal_links: true\n",
    )
    .unwrap();
    fs::write(
        input.join("templates/content.html"),
        "{{ content.html | safe }}\nTOC={{ content.toc | safe }}\n{% for link in content.back_links %}BACKLINK={{ link.slug }}{% endfor %}",
    )
    .unwrap();
    fs::write(
        input.join("templates/list.html"),
        "{% for content in content_list %}{{ content.html | safe }}{% endfor %}",
    )
    .unwrap();
    for (path, markdown) in [
        ("another_file.md", "# Target\n\n## Details\n"),
        ("raw space.md", "# Space\n"),
        ("rock&roll.md", "# Ampersand\n"),
        ("guides/another_file.md", "---\nslug: custom-target\n---\n# Nested\n"),
        ("guides/2026-01-01-dated.md", "# Dated\n"),
        ("guides/with space.md", "---\ntitle: Named Target\n---\nBody\n"),
        ("guides/frontmatter.yaml", "stream: tutorial\n"),
        (
            "source.md",
            r#"---
date: 2026-01-01
tags: [links]
---
# Source

## [Target heading](another_file.md)

[bare](another_file.md)
[dot](./another_file.md)
[nested](guides/another_file.md)
[dated](guides/2026-01-01-dated.md)
[encoded](guides/with%20space.md)
[space](raw%20space.md)
[ampersand](rock&roll.md)
[query](another_file.md?view=full&lang=en#details)
[another_file.md](another_file.md)
[**formatted**
label](another_file.md)

[external](https://example.com/another_file.md)
[protocol-relative](//example.com/another_file.md)
[absolute](/downloads/another_file.md)
[download](./downloads/source.md)
![image](another_file.md)

`[literal](another_file.md)`

```text
[literal](./another_file.md)
```
"#,
        ),
        (
            "guides/source.md",
            "---\nslug: nested-source\n---\n# Source\n\n[parent](../another_file.md)\n\n[sibling](another_file.md)\n",
        ),
    ] {
        fs::write(content.join(path), markdown).unwrap();
    }

    let result = Command::new(env!("CARGO_BIN_EXE_marmite"))
        .arg(&input)
        .arg(&output)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let html = fs::read_to_string(output.join("source.html")).unwrap();
    for target in [
        "another_file",
        "tutorial-custom-target",
        "tutorial-dated",
        "tutorial-named-target",
    ] {
        assert!(output.join(format!("{target}.html")).exists(), "{target}");
        assert!(html.contains(&format!("href=\"{target}.html\"")), "{html}");
    }
    assert!(html.contains("href=\"another_file.html?view=full&amp;lang=en#details\""));
    assert!(html.contains("href=\"raw%20space.html\""));
    assert!(html.contains("href=\"rock%26roll.html\""));
    assert!(output.join("raw space.html").exists());
    let toc = html.split("TOC=").nth(1).unwrap();
    assert!(toc.contains("href=\"another_file.html\""));
    assert!(!toc.contains("href=\"another_file.md\""));
    assert!(html.contains(">another_file.md</a>"));
    assert!(html.contains("<strong>formatted</strong>\nlabel</a>"));
    for unchanged in [
        "https://example.com/another_file.md",
        "//example.com/another_file.md",
        "/downloads/another_file.md",
        "./downloads/source.md",
    ] {
        assert!(html.contains(&format!("href=\"{unchanged}\"")), "{html}");
    }
    assert!(html.contains("src=\"another_file.md\""));
    assert!(html.contains("[literal](another_file.md)"));
    assert!(html.contains("[literal](./another_file.md)"));
    let nested = fs::read_to_string(output.join("tutorial-nested-source.html")).unwrap();
    assert!(nested.contains("href=\"another_file.html\""));
    assert!(nested.contains("href=\"tutorial-custom-target.html\""));
    let target = fs::read_to_string(output.join("another_file.html")).unwrap();
    assert!(target.contains("BACKLINK=source"));
    assert!(target.contains("BACKLINK=tutorial-nested-source"));
    let listing = fs::read_to_string(output.join("tag-links.html")).unwrap();
    assert!(listing.contains("href=\"another_file.html\""));
    assert!(!listing.contains("href=\"another_file.md\""));
}
