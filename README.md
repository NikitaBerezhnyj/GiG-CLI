# GiG-CLI

A command-line tool that creates and edits `.gitignore` files from the official [github/gitignore](https://github.com/github/gitignore) templates.

## Overview

GiG-CLI has no rules of its own. `gig-cli update` downloads the current templates, so you get the same rules GitHub offers for new repositories. After the first download everything works offline from a local cache.

Each template is written as its own section, so you can add or remove one later without touching the others or your own lines.

## Features

- Pick templates from a searchable list or name them on the command line, case-insensitively (`rust`, `Node`, `global/linux`).
- `generate`, `add` and `remove` work on one `.gitignore` section per template; a rule shared by several templates is written once.
- Your own lines live in a `Custom` section and are never touched.
- Asks before replacing an existing `.gitignore` or overwriting a section you edited by hand.
- Suggests close names for a mistyped template.
- Offline after the first run; `update` refreshes the cache atomically.

## Technologies Used

- Rust (2021 edition)
- [clap](https://crates.io/crates/clap) for the command line, [inquire](https://crates.io/crates/inquire) for prompts
- [ureq](https://crates.io/crates/ureq), [flate2](https://crates.io/crates/flate2) and [tar](https://crates.io/crates/tar) to download and unpack the templates
- [dirs](https://crates.io/crates/dirs) to find the cache directory
- GitHub Actions for cross-platform releases

## Getting Started

1. Download a binary for Linux or Windows from the [latest release](https://github.com/NikitaBerezhnyj/GiG-CLI/releases/latest) and put it on your `PATH`. On macOS, or to build from source instead, run `cargo install --git https://github.com/NikitaBerezhnyj/GiG-CLI`.
2. Go to your project and run `gig-cli`. The first run downloads the templates on its own.
3. Choose your templates. The `.gitignore` is written in the current folder.

Templates are cached in your user cache directory (`~/.cache/gig-cli` on Linux, `%LOCALAPPDATA%\gig-cli` on Windows, `~/Library/Caches/gig-cli` on macOS). Only the `.gitignore` files are kept, under 1 MB in total.

## Usage

```bash
gig-cli                       # pick templates from a searchable list
gig-cli generate rust node    # new .gitignore
gig-cli add python            # add templates to the existing .gitignore
gig-cli remove node           # remove templates added earlier
gig-cli list                  # show every available template
gig-cli update                # download the latest templates
```

`generate`, `add` and `remove` also take `-i` / `--interactive` to choose from the list, and `-f` / `--force` to skip confirmation questions.

Template names are the file names from github/gitignore. Editor and OS templates live under `Global/`, community ones under `community/`. A bare name such as `linux` resolves to the root template first, then `Global/`, then `community/`; use the full path to be explicit.

The file looks like this:

```gitignore
# === Rust ===
/target/

# === Node ===
node_modules/

# === Custom ===
secrets.txt
```

- The headings are the only record of what was added. Put your own rules under `# === Custom ===`; lines in a file that had no headings yet are moved there on the first `add`.
- `add` and `remove` rebuild the template sections from the current templates. If you edited a section by hand, gig-cli lists it and asks first. Without a terminal it stops unless you pass `--force`.
- `generate` asks before replacing an existing `.gitignore`, including your own lines.
- `remove` does nothing for a template that is not in the file, and never creates a file.

## License & Community Guidelines

- [License](LICENSE) — MIT. The templates come from github/gitignore and are released under CC0.
- [Code of Conduct](CODE_OF_CONDUCT.md) — expected behavior for contributors.
- [Contributing Guide](CONTRIBUTING.md) — how to help the project. Run `cargo test` and `cargo clippy -- -D warnings` before a pull request.
- [Security Policy](SECURITY.md) — reporting security issues.
