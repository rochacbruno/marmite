---
date: 2026-12-02
title: Marmite 0.4.4 Release Notes
slug: marmite-0-4-4-release-notes
stream: draft
tags: [release-notes, marmite]
---

## Bug Fixes

### Relative Markdown links

Links to Markdown content files could point to the wrong slug or retain their
`.md` extension when prefixed with `./` or `../`. Marmite now resolves these links
relative to the source file and uses the target's actual generated HTML filename,
including custom slugs, streams, and files in subfolders. Query strings, anchors,
and link labels are preserved, and the resolved destinations are used for
backlinks and internal link validation.

Fixes the behavior reported in [discussion #586](https://github.com/rochacbruno/marmite/discussions/586).
