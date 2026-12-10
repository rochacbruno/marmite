---
date: 2026-12-10
tags: [docs, cli, features]
---

# Selective Rendering

Sometimes you want marmite's beautiful theme, syntax highlighting and asset
pipeline for a **single markdown file** – a README, a meeting note, a changelog
– without spinning up a whole site. Or you want to render a **subset of files**
from a large project, keeping only the pages you pass on the command line.

Marmite now supports selective rendering: point it at markdown *files* instead
of a content *folder* and it renders only those.

## Rendering a single page

```console
$ marmite content.md /path/to/content.html   # render to a specific output file
$ marmite content.md /path/to/               # render <slug>.html into a folder
$ marmite content.md                          # render next to the source file
```

The output is a single, fully styled HTML page using the same `content.html`
template, theme, static assets and syntax highlighting as a regular marmite
site. There is no `index.html`, no feeds, no tags, archive or sitemap.

```console
$ ls /path/to/
content.html
static/
favicon.ico
...
```

The site configuration is discovered by walking up the folder chain: if you
render `myproject/docs/content.md` and `myproject` contains a `marmite.yaml`,
that configuration (name, tagline, colorscheme, custom templates, fragments)
applies to the render. Fragment files (`_hero.md`, `_sidebar.md`,
`_references.md`, ...) from the surrounding content folder keep working.

> [!NOTE]
> In single page mode, **internal links are disabled**: links to other
> markdown files keep their `.md` extension untouched, since the target pages
> are not part of the output. Related content, backlinks and
> next/previous navigation are also skipped.

## Rendering multiple files

Pass several markdown files (your shell expands the glob) followed by an
output folder:

```console
$ marmite notes/*_daily.md /path/to/output
```

Each file is rendered just like a single page, using normal slug rules
(frontmatter `slug`, title or filename). In addition, marmite generates an
`index.html` listing of all the rendered pages using the `list.html` template:

```console
$ ls /path/to/output/
index.html
daily-standup.html
daily-retro.html
...
```

When rendering multiple files, links between the selected files are resolved
to their generated HTML slugs, so the pages cross-link correctly.

## What is included and what is skipped

| Always included | Skipped in selective mode |
| --- | --- |
| Theme, templates and static assets | Index, feeds, sitemap, search |
| Syntax highlighting and shortcodes | Tags, archive, authors, streams pages |
| Fragments (`_hero.md`, `_references.md`, ...) | Related content, backlinks, next/prev |
| Media referenced by the selected files | Translation discovery |

All configuration overrides work as usual, for example:

```console
$ marmite content.md out/ --colorscheme nord --toc true
```

> [!TIP]
> Selective rendering is a great way to preview a document you keep in a
> larger repository: `marmite README.md /tmp/preview` renders it with the
> repository theme (if configured) without ever building the whole site.
