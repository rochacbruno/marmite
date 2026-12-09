---
date: 2026-09-29
title: Marmite 0.4.3 Release Notes
slug: marmite-0-4-3-release-notes
pinned: true
tags: [release-notes, marmite]
---

## Bug Fixes

### Development server binding

`--serve` now defaults to `127.0.0.1:8000`. If the requested port is unavailable,
the fallback uses an OS-assigned port while preserving the requested interface,
instead of binding to all interfaces. Use `--bind 0.0.0.0:8000` explicitly for
access from other machines on your network.

The CLI help and server startup message now explicitly identify the built-in
server as development-only, not for production deployments.

### Drafts excluded from the sitemap

Draft posts and draft stream URLs could appear in `sitemap.xml`. The sitemap
now excludes draft posts, draft stream pages (including pagination), and draft
feed URLs.

### Drafts excluded from series pages and navigation

Draft posts could appear on series pages and in the previous/next navigation
of published posts in the same series. Series listings and series navigation
now exclude posts with `stream: draft`.

### HTML entities decoded only once

Escaped HTML entities could be decoded twice when processing Mermaid source
and wikilink titles. Marmite now decodes `&amp;` last, so `&amp;lt;` correctly
becomes `&lt;` instead of `<`, preserving the intended literal text.

## Changes

### Markdown engine upgraded to comrak 1.0

Marmite now uses comrak 1.0 for Markdown parsing. Rendered output is unchanged
for all existing content (the full test suite and example site build identically).
The `parser_options.extension.tagfilter` option is now deprecated and has no
effect: the tagfilter extension was removed upstream in comrak 1.0. Setting it
to `true` logs a warning; remove it from your `marmite.yaml`.

### Safer install instructions in the agent skill

The embedded agent skill no longer suggests piping a remote install script to a
shell (`curl ... | sh` / `iwr ... | iex`). Package managers (pip, cargo,
Homebrew, Docker) are now the first installation method, the manual download
documents verification against the published `SHA256SUMS`, and the script
installer is documented as a download-then-verify flow (fetch the script, diff
it against the repository copy, review, then run).

### Dependency and build maintenance

Updated dependencies, including Tera 2.4 and Arborium 2.18.2, and bumped the
development Rust toolchain to 1.100.0. Removed the unused `lazy_static`
dependency and addressed Clippy pedantic warnings.

Theme archive extraction now uses `enclosed_name` from the upgraded `zip` 9.9
crate, so downloaded theme zips are also safer: any entry whose path would
escape the destination directory (`../` traversal, absolute paths, Windows
drive prefixes) is skipped with a warning instead of being extracted.

GitHub Pages deployment now runs in a separate CI job after the site artifact
is uploaded, fixing deployment failures caused by the artifact not yet being
available. GitHub Actions dependencies were also updated.
