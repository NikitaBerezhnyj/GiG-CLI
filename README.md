# GiG-CLI

**GiG-CLI** (.gitignore Generator) is a command-line tool for quickly creating and managing `.gitignore` files in your projects.

## Overview

GiG-CLI automates the creation of `.gitignore` files with predefined rules for various technologies. Instead of manually searching and copying rules for each programming language, framework, or tool, GiG-CLI generates them instantly with the ability to select through an interactive interface or command-line arguments.

The tool supports over 60 technologies organized into convenient categories and allows adding or removing rules from existing `.gitignore` files without overwriting the entire content.

## Features

- **Interactive Mode** — Select technologies through a convenient multiselect interface with categorization
- **Quick Generation** — Create `.gitignore` files with a single command via CLI arguments
- **Flexible Management** — Add and remove rules from existing files
- **Automatic Optimization** — Remove duplicates for file cleanliness
- **Wide Support** — Over 60 technologies across 8 categories
- **Categorization** — Separate multiselect for languages, frameworks, IDEs, OS, etc.
- **Validation** — Check entered technologies with informative error messages

## Technologies Used

- **Rust** — Fast, reliable, and memory-safe systems programming language
- **Clap** — Command-line argument parser with derive macros
- **Inquire** — Interactive CLI prompts with multiselect support

## Getting Started

To get started with GiG-CLI, follow these steps:

1. **Clone the repository:**

   ```bash
   git clone https://github.com/NikitaBerezhnyj/GiG-CLI.git
   cd GiG-CLI
   ```

2. **Build the project:**

   ```bash
   cargo build --release
   ```

3. **Install the binary:**
   ```bash
   cargo install --path .
   ```

## Usage

After installing the project, you can perform the following actions:

1. **Interactive generation** of `.gitignore` (recommended method):

   ```bash
   gig-cli
   ```

   You will be prompted to select technologies from each category through a multiselect interface.

2. **Quick generation** via command-line arguments:

   ```bash
   gig-cli generate rust node vscode
   ```

   Creates a new `.gitignore` file with rules for Rust, Node.js, and VS Code.

3. **Add rules** to an existing `.gitignore`:
   - Via arguments:
     ```bash
     gig-cli add python django
     ```
   - In interactive mode:
     ```bash
     gig-cli add --interactive
     ```

4. **Remove rules** from an existing `.gitignore`:
   - Via arguments:
     ```bash
     gig-cli remove react node
     ```
   - In interactive mode:
     ```bash
     gig-cli remove --interactive
     ```

## Supported Technologies

GiG-CLI supports a wide range of technologies organized into categories:

- **Programming Languages** — C, C++, C#, Java, Kotlin, Swift, Rust, Python, Go, Ruby, PHP
- **Frameworks** — React, Angular, Vue, Svelte, Node, Next.js, Nuxt.js, Express, Django, Tauri, Electron, Spring, Ruby on Rails, Laravel, Flutter, Flask, ASP.NET
- **Game Engines** — Unity, Unreal Engine, Godot, Ren'Py
- **Developer Tools** — Docker, npm, pnpm, Yarn, Gradle, Maven, Webpack, Composer, pip
- **Databases** — MySQL, MongoDB, SQLite, Firebase
- **IDEs & Editors** — VS Code, IntelliJ IDEA, Visual Studio, Eclipse, Android Studio, Xcode, Sublime Text, Atom, Vim
- **Operating Systems** — Windows, Linux, macOS
- **Other** — SCSS, Sass, Less, Jupyter, Terraform

## Usage Examples

```bash
# Create .gitignore for a React project
gig-cli generate react node npm vscode

# Add Python rules to existing file
gig-cli add python pip

# Remove outdated rules
gig-cli remove atom sublimetext

# Interactive mode to select from all available technologies
gig-cli
```

## License & Community Guidelines

- [License](LICENSE) — project license
- [Code of Conduct](CODE_OF_CONDUCT.md) — expected behavior for contributors
- [Contributing Guide](CONTRIBUTING.md) — how to help the project
- [Security Policy](SECURITY.md) — reporting security issues
