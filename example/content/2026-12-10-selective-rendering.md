---
date: 2026-12-10
tags: [docs, cli, features]
---

# Selective Rendering

Sometimes you just want a nice looking HTML version of **a single markdown
file** – a README, a meeting note, a changelog – that you can open in a
browser, attach to an email or drop anywhere, without spinning up a whole site
and without carrying a folder of static files around.

Point marmite at markdown *files* instead of a content *folder* and it renders
only those, as **standalone HTML files**.

## Rendering a single page

```console
$ marmite content.md /path/to/content.html   # render to a specific output file
$ marmite content.md /path/to/               # render <slug>.html into a folder
$ marmite content.md                          # render next to the source file
```

The output is **one self-contained HTML file** and nothing else:

```console
$ marmite notes.md /tmp/out/
$ ls /tmp/out/
notes.html
```

- All CSS is inlined in the page, including syntax highlighting.
- No `static/` folder, no favicon, no JavaScript.
- No site header, menu, sidebar or footer: just the content, its title,
  date, authors, tags and table of contents.
- Light and dark mode follow the operating system preference.

> [!NOTE]
> In single page mode, **internal links are disabled**: links to other
> markdown files keep their `.md` extension untouched, since the target pages
> are not part of the output. Related content, backlinks and next/previous
> navigation are also skipped.

## Rendering multiple files

Pass several markdown files (your shell expands the glob) followed by an
output folder:

```console
$ marmite notes/*_daily.md /path/to/output
$ ls /path/to/output/
index.html
daily-standup.html
daily-retro.html
```

Each file becomes a standalone page using the normal slug rules (frontmatter
`slug`, title or filename), plus a standalone `index.html` listing all the
rendered pages. Links between the selected files are resolved to their
generated HTML files, so the pages cross-link correctly.

## Configuration and markdown features

The site configuration is discovered by walking up the folder chain: if you
render `myproject/docs/content.md` and `myproject` contains a `marmite.yaml`,
its settings apply (language, date format, code highlight themes, markdown
parser options, shortcodes...). Content level fragments such as
`_references.md`, `_markdown_header.md` and `_markdown_footer.md` keep working.

All configuration overrides work as usual:

```console
$ marmite content.md out/ --toc true --default-date-format "%Y-%m-%d"
```

Mermaid diagrams are rendered to inline SVG at build time. Pages using math
(`extra.math: true`) load MathJax from a CDN, as it is too large to inline.

> [!TIP]
> Images and other media referenced by the markdown keep their relative
> paths and are not copied. Render next to the source file (no output target)
> to keep them working.

## Customizing the standalone template

Standalone pages use the `standalone.html` template embedded in marmite. To
customize it, create `templates/standalone.html` in your project (the
`--init-templates` command exports the default one). The template receives
`content` (a single page) or `content_list` (the index listing), plus `site`,
`title`, `language` and `standalone_css` (the inline syntax highlight CSS).
