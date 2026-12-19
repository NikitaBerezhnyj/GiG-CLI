# GiG-CLI

GiG-CLI is a command-line tool that creates and edits `.gitignore` files from the official [github/gitignore](https://github.com/github/gitignore) templates. It has no rules of its own: `gig-cli update` downloads the current templates, so you always get the same rules GitHub offers for new repositories.

## Install

Download a binary for Linux, Windows or macOS from the [latest release](https://github.com/NikitaBerezhnyj/GiG-CLI/releases/latest) and put it on your `PATH`.

To build from source instead:

```bash
cargo install --git https://github.com/NikitaBerezhnyj/GiG-CLI
```

## Usage

```bash
gig-cli                       # pick templates from a searchable list
gig-cli generate rust node    # new .gitignore (overwrites the existing one)
gig-cli add python            # add templates to the existing .gitignore
gig-cli remove node           # remove templates added earlier
gig-cli list                  # show every available template
gig-cli update                # download the latest templates
```

`generate`, `add` and `remove` also take `-i` / `--interactive` to choose from the list instead of typing names.

Template names are the file names from github/gitignore, case-insensitive: `rust`, `Node`, `global/linux`. Editor and OS templates live under `Global/`, and community ones under `community/`. A bare name such as `linux` resolves to the root template first, then `Global/`, then `community/`; use the full path to be explicit. An unknown name gets suggestions.

The first run downloads the templates on its own. After that everything works offline until you run `gig-cli update`. Templates are cached in your user cache directory (`~/.cache/gig-cli` on Linux, `%LOCALAPPDATA%\gig-cli` on Windows, `~/Library/Caches/gig-cli` on macOS) and only the `.gitignore` files are kept, under 1 MB in total.

## How it edits your file

Each template gets its own section, and your own lines go in a `Custom` section at the end:

```gitignore
# === Rust ===
/target/

# === Node ===
node_modules/

# === Custom ===
secrets.txt
```

The headings are the only record of what was added. `add` and `remove` rebuild the template sections from the current templates, so a rule shared by several templates is written once and comes back if the template that held it first is removed.

- Lines you wrote yourself are never touched. Put them under `# === Custom ===`; lines in a file that had no headings yet are moved there on the first `add`.
- Edits made inside a template section are overwritten by the next `add` or `remove`. gig-cli lists the edited sections and asks first; without a terminal it stops unless you pass `--force`. `generate` asks the same way before replacing an existing `.gitignore`.

## Development

```bash
cargo test
cargo clippy -- -D warnings
```

The project has three parts: `src/main.rs` (CLI), `src/store.rs` (download, cache and name lookup) and `src/gitignore.rs` (editing blocks, no I/O). A release is built by GitHub Actions when the version in `Cargo.toml` changes on `main`.

## License

[MIT](LICENSE). The templates come from github/gitignore and are released under CC0. See also the [Code of Conduct](CODE_OF_CONDUCT.md), [Contributing Guide](CONTRIBUTING.md) and [Security Policy](SECURITY.md).
