---
date: 2024-11-26
tags: docs
---
# Marmite Command Line Interface

Marmite CLI is designed to be always executed pointing to an `input_folder` where the markdown content is located,
and besides generating the site it comes with other useful features.

The basic usage is very simple:

```console
$ marmite input_folder
Site generated at input_folder/site
```

Or you can specify the output folder:

```console
$ marmite input_folder output_folder
Site generated at output_folder
```

It is also possible to render only selected markdown files instead of a whole
content folder, see [[#Selective Rendering]].

> Check `marmite --help` for a complete list.

Besides this basic usage Marmite comes with other useful arguments.

## Initialize a Project

Marmite can gerate a site from any folder containing markdown files,
however if you need to initialize a project from the scratch, marmite
can generate the recommended structure.


```console
$ marmite --init-site myblog
Config file generated: "myblog/marmite.yaml"
```

The site will be created with the default configuration, it is possible to [[#Override Configuration]] passing 
each parameter e,g: `--name MySite`.

The generated structure looks like:

```console
$ tree myblog
myblog
├── content
│   ├── media/
│   ├── 2024-11-26-welcome.md
│   ├── about.md
│   ├── _404.md
│   ├── _announce.md
│   ├── _comments.md
│   ├── _hero.md
│   ├── _markdown_footer.md
│   ├── _markdown_header.md
│   ├── _references.md
│   └── _sidebar.example.md
├── custom.css
├── custom.js
└── marmite.yaml
```

Read more on [[Using Markdown to Customize Layout]] and [[Customizing Templates]]

## Add new content 

To add new content you just need to create new markdown files on the `content` folder,
you can use your preferred tools and editors for that task.

Marmite provides the utility to automate creating the file via CLI, which is useful
to have the **date** attribute set automatically.

```console
$ marmite myblog --new "My first post" -t "post,content"   
{"file":"myblog/content/2024-11-26-12-34-27-my-first-post.md","title":"My first post","slug":"my-first-post","date":"2024-11-26","tags":"post,content"}
```

The output is JSON, making it easy to pipe and filter with tools like `jq`:

```console
$ marmite myblog --new "My first post" | jq -r .file
myblog/content/2024-11-26-12-34-27-my-first-post.md
```

Pass `-p` to create a page instead of a post.  
Pass `-e` to immediately open the file on the `$EDITOR`.  
Pass `-d` to specify a subfolder within the content directory.

When `posts/` or `pages/` subdirectories exist in the content folder (as created by `--init-site`), `--new` automatically places content in the right directory:

```console
$ marmite myblog --new "My first post"
{"file":"myblog/content/posts/2024-11-26-12-34-27-my-first-post.md","title":"My first post","slug":"my-first-post","date":"2024-11-26"}

$ marmite myblog --new "About" -p
{"file":"myblog/content/pages/about.md","title":"About","slug":"about"}
```

If neither `posts/` nor `pages/` exists, files are created directly in the content folder as before.

Use `-d` to override the auto-detected directory or to place content in a custom subfolder:

```console
$ marmite myblog --new "My first post" -d tutorials
{"file":"myblog/content/tutorials/2024-11-26-12-34-27-my-first-post.md","title":"My first post","slug":"my-first-post","date":"2024-11-26"}
```

The `-d` flag creates the directory if it does not exist, so you can use it to organize content into topic subfolders.

### Creating translations

Pass `--lang` to set a language code, and `--translates` to link the new content as a translation of an existing post:

```console
$ marmite myblog --new "Hello World" -p -d hello-world
{"file":"myblog/content/hello-world/hello-world.md","title":"Hello World","slug":"hello-world"}

$ marmite myblog --new "Ola Mundo" --lang pt --translates hello-world
{"file":"myblog/content/hello-world/pt-ola-mundo.md","title":"Ola Mundo","slug":"ola-mundo","language":"pt","translates":"hello-world"}
```

When the original content is in a subfolder, the translation file is automatically placed in the same folder with a language-code prefix (e.g. `pt-ola-mundo.md`). This follows the subfolder-based translation convention that marmite detects automatically during site generation.

When the original content is at the root of the content directory, the translation is also placed at root level with `language` and `translates` fields in its frontmatter.

`--lang` can also be used without `--translates` to set the `language` frontmatter field on standalone content:

```console
$ marmite myblog --new "Articulo en Espanol" --lang es
{"file":"myblog/content/2024-11-26-12-34-27-articulo-en-espanol.md","title":"Articulo en Espanol","slug":"articulo-en-espanol","date":"2024-11-26","language":"es"}
```

In workspace mode, use `--site` to specify the target site:

```console
$ marmite myworkspace --new "My first post" --site blog
{"file":"myworkspace/blog/content/2024-11-26-12-34-27-my-first-post.md","title":"My first post","slug":"my-first-post","date":"2024-11-26"}
```


## Generate the site

```console
$ /marmite myblog -v
Site generated at: myblog/site/
```

Or specify a custom `output_folder`:
```console
$ /marmite myblog /var/www/myblog -v
Site generated at: /var/www/myblog
```

> It is possible to [[#Override Configuration]] during site generation, for example, passing `--pagination 5` to change how many posts to list per page.


### Selective Rendering

Instead of a whole content folder, marmite can render only the markdown files
given on the command line as **standalone HTML files**: a single
self-contained file per page, with inline CSS (including syntax highlighting),
no header, menu or footer, and no static assets to carry around.

Render a single file (only the `.html` file is written):

```console
$ marmite /path/to/content.md /path/to/content.html   # specific output file
$ marmite /path/to/content.md /path/to/               # output folder
$ marmite /path/to/content.md                          # next to the source file
```

In single page mode internal links are disabled, links to other markdown files
keep their `.md` extension, and related content, backlinks and next/previous
navigation are skipped. The `marmite.yaml` configuration is discovered by
walking up the folder chain, and content fragments (`_references.md`,
`_markdown_header.md`, `_markdown_footer.md`) keep working.

Rendering multiple files (the shell expands the glob) also generates a
standalone `index.html` listing all pages, and links between the selected
files are resolved to their generated HTML files:

```console
$ marmite notes/*_daily.md /path/to/output
```

Read the [[selective-rendering]] guide for the complete details.


### Rebuild when content changes

Marmite can watch for changes on your project and rebuild the site automatically,
it is required to inform the output folder for this functionality.

Use `-w` or `--watch`

```console
$ /marmite myblog /var/www/myblog -w
Site generated at: /var/www/myblog
Watching for changed on: myblog/
```

### Serving the site 

Marmite generates a flat site, which means you can open it directly on your browser (with some limitations) 
or use any web server to serve it.

Marmite comes with a development-only server, not for production deployments.
It binds to `127.0.0.1:8000` by default.

Use `--serve` to start the server.

```console
$ /marmite myblog /var/www/myblog -w --serve
Site generated at: /var/www/myblog
Watching for changed on: myblog/
Starting built-in HTTP server...
Development-only server. Not for production deployments.
Server started at http://127.0.0.1:8000/ - Type ^C to stop.
```

If you want to change the address use `--bind ip:port`. For access from other
machines on your network, use `--bind 0.0.0.0:8000`. If the requested port is
unavailable, the server uses an OS-assigned port on the requested interface.

> [!IMPORTANT]  
> The built-in server is not suitable for production, when deploying use a webserver such as [Nginx] or read the [[hosting]] guide to learn how to deploy to Github pages, Gitlab pages, Codeberg Pages, Netlify and more.

When the server is running, the [[marmite-toolbar]] is automatically injected into every page, providing a visual interface for creating, editing, and managing content. The server also exposes a [[content-management-api]] under `/__marmite__/` for programmatic access.


## Start a new theme

**Marmite** comes with a default theme that is optimized for readabily on blogs,
you can read more on [[Why to use marmite]] article.

The built-n theme comes with various colorschemes and you can set the desired colorscheme
on the `marmite.yaml` file or passing `--colorscheme` on the CLI.

The built-in theme can be customized using the `custom.css` placed on your root folder,
and individual templates can be overriden on a `templates/` folder.

Read more on [[Customizing Templates]]

However, if you want to start a new theme to fully customize you can use the `--start-theme` argument.

```console
$ marmite myblog --start-theme mytheme
Generated myblog/mytheme/templates/*
Generated myblog/mytheme/static/*
Generated myblog/mytheme/theme.json
Generated myblog/mytheme/theme.md
```

This creates a complete theme directory with templates, static assets, and documentation.

### Installing and Using Themes

Once you have created or obtained a theme, you can install and use it in several ways:

#### 1. Download and install a remote theme

Use the `--set-theme` option to download a theme from a remote repository:

```console
# From GitHub
$ marmite myblog --set-theme https://github.com/username/themename

# From GitLab 
$ marmite myblog --set-theme https://gitlab.com/username/themename

# From Codeberg
$ marmite myblog --set-theme https://codeberg.org/username/themename

# From direct zip URL
$ marmite myblog --set-theme https://example.com/themes/mytheme.zip

# Set a local theme
$ marmite myblog --set-theme mytheme
```

This command will download the theme, validate it contains a `theme.json` file, install it to your project, and update your `marmite.yaml` configuration.

#### 2. Configure in marmite.yaml

Add the theme name to your configuration file:

```yaml
theme: mytheme
```

#### 3. Use CLI option (override config)

Use the `--theme` option to specify a theme for a single build, overriding any theme set in the config:

```console
$ marmite myblog output/ --theme mytheme
```

This is useful for testing different themes or building with different themes without modifying your config file.

Now you can freely edit the theme files in the theme directory.

## Generate configuration

### Default

To generate default config file

```console
$ marmite myblog --generate-config
Config file generated: "myblog/marmite.yaml"
```

### Override Configuration

To override specific keys

```console
$ marmite myblog --generate-config \
  --name MySite \
  --tagline "My articles" \
  --pagination 20 \
  --colorscheme gruvbox \
  --url "https://myblog.com" \
  --image-provider picsum

Config file generated: "myblog/marmite.yaml"
```

## Automatic Image Download

Marmite can automatically download banner images for your posts using image providers.
Currently supported provider is `picsum` which generates beautiful placeholder images.

### Enable automatic image download

Use `--image-provider` to enable automatic image downloads:

```console
$ marmite myblog output/ --image-provider picsum
```

This will automatically download banner images for posts (not pages) when:
- No `banner_image` is specified in the post's frontmatter
- The banner image file doesn't already exist

Images are saved as `{slug}.banner.jpg` in the media folder and use the site name,
post slug, and tags to generate deterministic, unique images.

### Configuration file

You can also set this option in your `marmite.yaml`:

```yaml
image_provider: picsum
```

> [!NOTE]
> Images are only downloaded for posts (content with dates), not for static pages.
> If you don't like a generated image, you can delete it and rebuild, change the post's tags,
> or manually specify a `banner_image` in the frontmatter.

Read more in the [[Automatic Image Download]] guide.

## Markdown Source Publishing

Marmite can publish the original markdown source files alongside your HTML content,
allowing readers to access the raw markdown files directly.

### Enable markdown publishing

Use `--publish-md` to copy markdown files to the output directory:

```console
$ marmite myblog output/ --publish-md true
```

This will copy all `.md` files to the output directory and add "📄 View source" links
to each post that point to the local markdown files.

### Link to source repository

Use `--source-repository` to link to an external repository instead of local files:

```console
$ marmite myblog output/ --publish-md true --source-repository "https://github.com/user/repo/tree/main/content"
```

With this configuration, the "📄 View source" links will point to the files in your
repository instead of local copies.

### Configuration file

You can also set these options in your `marmite.yaml`:

```yaml
publish_md: true
source_repository: https://github.com/user/repo/tree/main/content
```

> [!NOTE]
> Source links only appear on posts (content with dates), not on static pages.
> When both options are enabled, repository links take precedence over local files.

## List Available Shortcodes

Use `--shortcodes` to list all available shortcodes in your project:

```console
$ marmite myblog --shortcodes
Shortcodes:
Reusable blocks of content that can be used in your markdown files.
They are defined in the shortcodes/ directory and are rendered using the Tera template engine.
Check the documentation for details on how to use and create shortcodes.
================
Examples:
<!-- .youtube id=dQw4w9WgXcQ -->
<!-- .youtube id=dQw4w9WgXcQ width=800 height=600 -->
<!-- .toc -->
<!-- .authors -->
<!-- .streams ord=desc items=5 -->
--------------------------------
Available shortcodes:
  - youtube: Embed a YouTube video
  - toc: Display table of contents
  - authors: Display list of authors
  ...
```

This command lists both built-in and custom shortcodes available in your project.

## Show Site URLs (Dry Run)

Use `--show-urls` to display all URLs that will be generated without actually building the site. This serves as a dry run to preview your site structure. The output is in JSON format for easy parsing:

```console
$ marmite myblog --show-urls
{
  "posts": [
    "/getting-started.html",
    "/my-first-post.html"
  ],
  "pages": [
    "/about.html",
    "/contact.html"
  ],
  "tags": [
    "/tag-tutorial.html",
    "/tag-marmite.html"
  ],
  "authors": [
    "/author-john.html"
  ],
  "series": [
    "/series-tutorial.html"
  ],
  "streams": [
    "/tutorial.html"
  ],
  "archives": [
    "/archive-2024.html"
  ],
  "feeds": [
    "/index.rss",
    "/index.json",
    "/tag-tutorial.rss"
  ],
  "pagination": [
    "/index-1.html",
    "/tag-tutorial-1.html"
  ],
  "file_mappings": [
    "/favicon.ico"
  ],
  "misc": [
    "/index.html"
  ],
  "summary": {
    "posts": 15,
    "pages": 3,
    "tags": 8,
    "authors": 1,
    "series": 1,
    "streams": 1,
    "archives": 1,
    "feeds": 12,
    "pagination": 8,
    "file_mappings": 1,
    "misc": 1,
    "total": 52,
    "meta": {
      "url": "",
      "absolute_urls": false
    }
  }
}
```

### With base URL configured

When you have a base URL configured or use the `--url` flag, all URLs become absolute:

```console
$ marmite myblog --show-urls --url "https://myblog.com"
{
  "posts": [
    "https://myblog.com/getting-started.html",
    "https://myblog.com/my-first-post.html"
  ],
  "summary": {
    "meta": {
      "url": "https://myblog.com",
      "absolute_urls": true
    }
  }
}
```

### Processing with jq

Since the output is JSON, you can easily process it with tools like `jq`:

```console
# Count total URLs
$ marmite myblog --show-urls | jq '.summary.total'

# List only post URLs
$ marmite myblog --show-urls | jq -r '.posts[]'

# Get feed URLs
$ marmite myblog --show-urls | jq -r '.feeds[]'

# Count posts
$ marmite myblog --show-urls | jq '.summary.posts'
```

This command is useful for:
- Previewing site structure before building
- Verifying URL patterns and slugs
- Planning site organization
- Debugging URL generation issues
- Creating sitemaps or navigation structures
- Automated testing and validation scripts

> [!TIP]
> Use `--show-urls` as a dry run to check how your site will be structured without actually generating any files. The JSON output makes it easy to integrate with scripts and automation tools.

## Workspace - Multi-Site Builds

When pointing marmite at a directory containing a `marmite-workspace.yaml` file, it enters workspace mode and builds all sites defined in the workspace:

```console
$ marmite myworkspace output -v
Workspace mode: 2 site(s) detected
Building site 'blog' -> output
Building site 'photos' -> output/photos
```

The default site renders at the output root. Other sites render to subdirectories. See the [Workspace documentation](workspace-multi-site-support.html) for full details on configuration, cross-site references, and behavior.

Commands that are not supported in workspace mode (theme commands, `--init-site`) will display an error asking you to run them on individual sites.

## Agent Skills

Marmite ships with an embedded [Agent Skill](https://agentskills.io) that lets AI coding agents build, configure, and manage marmite sites with full context.

These commands do not require an input folder argument.

### Print the skill document

```console
$ marmite --skill
```

Outputs the full SKILL.md to stdout, useful for piping or reviewing the embedded documentation.

### Install for standard agents

```console
$ marmite --skill-install
```

Installs the skill to `.agents/skills/marmite/` in the current directory. This is the standard [agent-skills.io](https://agentskills.io) location used by Codex, Gemini CLI, Cursor, and other agents.

### Install for Claude Code

```console
$ marmite --skill-install-claude
```

Installs the skill to `.claude/skills/marmite/` in the current directory, which is the path convention used by Claude Code.

### Install for all agents at once

```console
$ marmite --skill-install --skill-install-claude
```

Both flags can be combined to set up all agents in one command.

> [!TIP]
> An optional input folder can be passed to install the skill to a specific project directory:
> `marmite /path/to/project --skill-install --skill-install-claude`

## CLI Help


```console
$ marmite --help
Marmite is the easiest static site generator.

Usage: marmite [OPTIONS] [INPUT]... [COMMAND]

Commands:
  atproto  Manage atproto / standard.site integration
  help     Print this message or the help of the given subcommand(s)

Arguments:
  [INPUT]...
          Input folder containing markdown files, or one or more markdown files to render selectively, optionally followed by an output path.

          Rendering a site from a folder: marmite <INPUT_FOLDER> [OUTPUT_FOLDER]

          Selective rendering (single file, no site features): marmite <FILE.md> [OUTPUT.<html>|OUTPUT_DIR]

          Selective rendering (multiple files, adds an index.html listing): marmite <FILE1.md> <FILE2.md> ... [OUTPUT_DIR]

Options:
  -v, --verbose...
          Verbosity level (0-4) [default: 0 warn] options: -v: info,-vv: debug,-vvv: trace,-vvvv: trace all
  -w, --watch
          Detect changes and rebuild the site automatically
      --serve
          Serve the site with a development-only HTTP server (not for production)
      --bind <BIND>
          Address to bind the server [default: 127.0.0.1:8000]
  -c, --config <CONFIG>
          Path to custom configuration file [default: marmite.yaml]
      --init-templates
          Initialize templates in the project
      --start-theme <START_THEME>
          Initialize a theme with templates and static assets
      --set-theme <SET_THEME>
          Download and set a theme from a remote URL or local folder
      --generate-config
          Generate the configuration file
      --init-site
          Init a new site with sample content and default configuration this will overwrite existing files
          usually you don't need to run this because Marmite can generate a site from any folder with
          markdown files
      --force
          Force the rebuild of the site even if no changes detected
      --shortcodes
          List all available shortcodes
      --show-urls
          Show all site URLs organized by content type
      --skill
          Print the embedded agent skill document (SKILL.md) to stdout
      --skill-install
          Install the skill into .agents/skills/ in the current directory
      --skill-install-claude
          Also install the skill into .claude/skills/ for Claude Code
      --new <NEW>
          Create a new post with the given title and open in the default editor
  -e
          Edit the file in the default editor
  -p
          Set the new content as a page
  -t <TAGS>
          Set the tags for the new content tags are comma separated
  -d <DIRECTORY>
          Directory within the content folder to create the file
      --lang <LANG>
          Language code (ISO 639-1) for the new content
      --translates <TRANSLATES>
          Slug of the original content this file translates
      --site <SITE>
          Target site within a workspace
      --name <NAME>
          Site name [default: "Home" or value from config file]
      --tagline <TAGLINE>
          Site tagline [default: empty or value from config file]
      --url <URL>
          Site url [default: empty or value from config file]
      --https <HTTPS>
          If protocol is missing in the URL setting, whether to use HTTPS or not [default: false]
          [possible values: true, false]
      --footer <FOOTER>
          Site footer [default: from '_footer.md' or config file]
      --language <LANGUAGE>
          Site main language 2 letter code [default: "en" or value from config file]
      --pagination <PAGINATION>
          Number of posts per page [default: 10 or value from config file]
      --enable-search <ENABLE_SEARCH>
          Enable search [default: false or from config file] [possible values: true, false]
      --search-show-matches <SEARCH_SHOW_MATCHES>
          Show matched text snippets in search results [default: false or from config file]
          [possible values: true, false]
      --search-match-count <SEARCH_MATCH_COUNT>
          Number of match snippets to show per search result [default: 3 or from config file]
      --enable-related-content <ENABLE_RELATED_CONTENT>
          Enable backlinks and related content for posts [default: true or from config file]
          [possible values: true, false]
      --show-next-prev-links <SHOW_NEXT_PREV_LINKS>
          Show next and previous links in posts [default: true or from config file]
          [possible values: true, false]
      --content-path <CONTENT_PATH>
          Path for content subfolder [default: "content" or value from config file] this is the folder
          where markdown files are stored inside `input_folder` no need to change this if your markdown
          files are in `input_folder` directly
      --templates-path <TEMPLATES_PATH>
          Path for templates subfolder [default: "templates" or value from config file]
      --static-path <STATIC_PATH>
          Path for static subfolder [default: "static" or value from config file]
      --media-path <MEDIA_PATH>
          Path for media subfolder [default: "media" or value from config file] this path is relative to
          the folder where your content files are
      --default-date-format <DEFAULT_DATE_FORMAT>
          Default date format [default: "%b %e, %Y" or from config file] see
          <https://docs.rs/chrono/0.4.19/chrono/format/strftime/index.html>
      --colorscheme <COLORSCHEME>
          Name of the colorscheme to use [default: "default" or from config file] see
          <https://marmite.blog/getting-started.html#colorschemes>
      --toc <TOC>
          Show Table of Contents in posts [default: false or from config file] this will generate a
          table of contents for each post [possible values: true, false]
      --json-feed <JSON_FEED>
          Generate JSON Feed [default: false or from config file] [possible values: true, false]
      --publish-md <PUBLISH_MD>
          Publish markdown source files alongside HTML [default: false or from config file]
          [possible values: true, false]
      --source-repository <SOURCE_REPOSITORY>
          Source repository URL to link to markdown files [default: None or from config file]
      --image-provider <IMAGE_PROVIDER>
          Image provider for automatic banner image download [default: None or from config file]
          Available providers: picsum
      --theme <THEME>
          Theme to use for the site [default: from config file or embedded templates]
      --build-sitemap <BUILD_SITEMAP>
          Generate sitemap.xml file [default: true or from config file] [possible values: true, false]
      --publish-urls-json <PUBLISH_URLS_JSON>
          Generate urls.json file [default: true or from config file] [possible values: true, false]
      --enable-shortcodes <ENABLE_SHORTCODES>
          Enable shortcodes processing [default: true or from config file] [possible values: true, false]
      --shortcode-pattern <SHORTCODE_PATTERN>
          Custom shortcode pattern (regex) [default: <!-- \.(\w+)(?:\s+([^-][\s\S]*?))?\s*-->
          or from config file]
      --skip-image-resize <SKIP_IMAGE_RESIZE>
          Skip image resizing during build [default: false or from config file] Use this for faster
          development builds when image optimization is not needed [possible values: true, false]
      --check-internal-links <CHECK_INTERNAL_LINKS>
          Check internal links during build [default: false or from config file] [possible values: true, false]
      --strict-internal-links <STRICT_INTERNAL_LINKS>
          Fail the build on broken internal links [default: false or from config file] [possible values: true, false]
      --native-mermaid-render <NATIVE_MERMAID_RENDER>
          Render mermaid diagrams to SVG at build time [default: true or from config file] [possible values: true, false]
      --enable-toolbar <ENABLE_TOOLBAR>
          Enable the development toolbar when serving [default: true or from config file] [possible values: true, false]
  -h, --help
          Print help
  -V, --version
          Print version
```
