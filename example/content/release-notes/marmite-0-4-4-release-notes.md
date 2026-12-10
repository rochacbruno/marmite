---
date: 2026-12-02
title: Marmite 0.4.4 Release Notes
slug: marmite-0-4-4-release-notes
stream: draft
tags: [release-notes, marmite]
---

## Features

### Selective rendering

Marmite can now render only the markdown files passed on the command line
instead of a whole content folder, producing **standalone HTML files**: each
page is a single self-contained file with inline CSS (including syntax
highlighting), no header, menu or footer, and no static assets to copy. It
uses the new embedded `standalone.html` template, which can be overridden in
`templates/`. A single file renders only that page; internal links to other
files keep their `.md` extension and related content is skipped. Passing
multiple files (e.g. a shell glob) renders one page per file plus a standalone
`index.html` listing, and resolves links between the selected files. The
`marmite.yaml` configuration is discovered by walking up the folder chain from
the first file.

```console
$ marmite content.md /path/to/content.html   # specific output file
$ marmite content.md /path/to/               # output folder
$ marmite notes/*_daily.md /path/to/output   # multiple files + index listing
```

Requested in [#597](https://github.com/rochacbruno/marmite/issues/597).

## Bug Fixes

### Relative Markdown links

Links to Markdown content files could point to the wrong slug or retain their
`.md` extension when prefixed with `./` or `../`. Marmite now resolves these links
relative to the source file and uses the target's actual generated HTML filename,
including custom slugs, streams, and files in subfolders. Query strings, anchors,
and link labels are preserved, and the resolved destinations are used for
backlinks and internal link validation.

Fixes the behavior reported in [discussion #586](https://github.com/rochacbruno/marmite/discussions/586).
