mod gitignore;
mod store;

use clap::{Args, Parser, Subcommand};
use inquire::{Confirm, InquireError, MultiSelect};
use std::{
    fs,
    io::{self, IsTerminal},
    path::Path,
    process,
};
use store::{resolve, BoxResult, Store};

const TARGET: &str = ".gitignore";

#[derive(Parser)]
#[command(
    name = "gig-cli",
    version,
    about = ".gitignore generator backed by github/gitignore",
    after_help = "Examples:\n  gig-cli                      # Interactive mode\n  gig-cli generate rust node   # New .gitignore\n  gig-cli add python           # Add rules\n  gig-cli remove node          # Remove rules\n  gig-cli update               # Refresh templates from github/gitignore"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Args)]
struct Selection {
    /// Template names, case-insensitive (see `gig-cli list`)
    templates: Vec<String>,
    /// Pick templates from a searchable list
    #[arg(short, long)]
    interactive: bool,
    /// Overwrite existing or hand-edited content without asking
    #[arg(short, long)]
    force: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new .gitignore (overwrites the existing one)
    Generate(Selection),
    /// Add rules to the existing .gitignore
    Add(Selection),
    /// Remove rules added by gig-cli from the .gitignore
    Remove(Selection),
    /// Download the latest templates from github/gitignore
    Update,
    /// List available templates
    List,
}

#[derive(Clone, Copy)]
enum Mode {
    Generate,
    Add,
    Remove,
}

fn main() {
    if let Err(error) = run(Cli::parse()) {
        eprintln!("error: {error}");
        process::exit(1);
    }
}

fn run(cli: Cli) -> BoxResult<()> {
    let store = Store::at_default_location()?;
    let target = Path::new(TARGET);
    match cli.command {
        None => apply(
            &store,
            Mode::Generate,
            Selection::interactive_only(),
            target,
        ),
        Some(Command::Generate(selection)) => apply(&store, Mode::Generate, selection, target),
        Some(Command::Add(selection)) => apply(&store, Mode::Add, selection, target),
        Some(Command::Remove(selection)) => apply(&store, Mode::Remove, selection, target),
        Some(Command::Update) => {
            let count = store.update()?;
            println!("✓ Updated {count} templates");
            Ok(())
        }
        Some(Command::List) => {
            for name in available(&store)? {
                println!("{name}");
            }
            Ok(())
        }
    }
}

impl Selection {
    fn interactive_only() -> Self {
        Self {
            templates: Vec::new(),
            interactive: true,
            force: false,
        }
    }
}

fn apply(store: &Store, mode: Mode, selection: Selection, target: &Path) -> BoxResult<()> {
    let names = available(store)?;
    let existing = match mode {
        Mode::Generate => String::new(),
        Mode::Add | Mode::Remove => read_target(target)?,
    };
    let mut document = gitignore::parse(&existing, |name| names.iter().any(|n| n == name));

    let chosen = if matches!(mode, Mode::Remove) && document.templates.is_empty() {
        println!("No templates in {TARGET}");
        return Ok(());
    } else if selection.interactive || selection.templates.is_empty() {
        let options = match mode {
            Mode::Remove => &document.templates,
            Mode::Generate | Mode::Add => &names,
        };
        pick(options)?
    } else {
        resolve_all(&names, &selection.templates)?
    };
    if chosen.is_empty() {
        println!("No templates selected");
        return Ok(());
    }

    let mut changed = Vec::new();
    for name in chosen {
        let present = document.templates.contains(&name);
        match mode {
            Mode::Remove if present => document.templates.retain(|t| *t != name),
            Mode::Generate | Mode::Add if !present => document.templates.push(name.clone()),
            Mode::Remove => println!("{name} is not in {TARGET}"),
            Mode::Generate | Mode::Add => println!("{name} is already in {TARGET}"),
        }
        if present == matches!(mode, Mode::Remove) {
            changed.push(name);
        }
    }
    if changed.is_empty() {
        return Ok(());
    }

    let overwrite = match mode {
        Mode::Generate if fs::metadata(target).is_ok_and(|m| m.len() > 0) => Some(format!(
            "{TARGET} exists and will be replaced, including your own lines"
        )),
        Mode::Generate => None,
        Mode::Add | Mode::Remove => {
            let before = gitignore::parse(&existing, |name| names.iter().any(|n| n == name));
            let edited = gitignore::edited(&before, |name| store.read(name))?;
            (!edited.is_empty()).then(|| {
                format!(
                    "sections edited by hand will be rewritten: {}",
                    edited.join(", ")
                )
            })
        }
    };
    if let Some(question) = overwrite {
        if !confirm(&question, selection.force)? {
            println!("Cancelled");
            return Ok(());
        }
    }

    fs::write(
        target,
        gitignore::render(&document, |name| store.read(name))?,
    )?;

    let count = plural(changed.len());
    match mode {
        Mode::Generate => println!("✓ Generated {TARGET} with {count}"),
        Mode::Add => println!("✓ Added {count} to {TARGET}"),
        Mode::Remove => println!("✓ Removed {count} from {TARGET}"),
    }
    Ok(())
}

fn plural(n: usize) -> String {
    if n == 1 {
        "1 template".to_string()
    } else {
        format!("{n} templates")
    }
}

fn confirm(question: &str, force: bool) -> BoxResult<bool> {
    if force {
        return Ok(true);
    }
    if !io::stdin().is_terminal() {
        return Err(format!("{question}; rerun with --force to proceed").into());
    }
    match Confirm::new(&format!("{question}. Continue?"))
        .with_default(false)
        .prompt()
    {
        Ok(answer) => Ok(answer),
        Err(InquireError::OperationCanceled | InquireError::OperationInterrupted) => Ok(false),
        Err(e) => Err(e.into()),
    }
}

fn available(store: &Store) -> BoxResult<Vec<String>> {
    if store.is_empty() {
        println!("No local templates yet, downloading from github/gitignore...");
        store.update().map_err(|e| {
            format!("could not download templates ({e}); check your connection and run `gig-cli update`")
        })?;
    }
    store.names()
}

fn pick(names: &[String]) -> BoxResult<Vec<String>> {
    match MultiSelect::new("Select templates (type to search):", names.to_vec()).prompt() {
        Ok(chosen) => Ok(chosen),
        Err(InquireError::OperationCanceled | InquireError::OperationInterrupted) => Ok(Vec::new()),
        Err(e) => Err(e.into()),
    }
}

fn resolve_all(names: &[String], requested: &[String]) -> BoxResult<Vec<String>> {
    let mut chosen = Vec::new();
    let mut problems = Vec::new();
    for query in requested {
        match resolve(names, query) {
            Ok(name) => chosen.push(name.to_string()),
            Err(similar) if similar.is_empty() => {
                problems.push(format!("unknown template '{query}'"))
            }
            Err(similar) => problems.push(format!(
                "unknown template '{query}', did you mean: {}?",
                similar.join(", ")
            )),
        }
    }
    if problems.is_empty() {
        Ok(chosen)
    } else {
        Err(format!(
            "{}\nRun `gig-cli list` to see all templates",
            problems.join("\n")
        )
        .into())
    }
}

fn read_target(target: &Path) -> io::Result<String> {
    match fs::read_to_string(target) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn selection(names: &[&str]) -> Selection {
        Selection {
            templates: names.iter().map(|s| s.to_string()).collect(),
            interactive: false,
            force: false,
        }
    }

    #[test]
    fn generate_add_and_remove_keep_other_blocks_intact() {
        let dir = std::env::temp_dir().join(format!("gig-cli-flow-{}", process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let store = Store::at(dir.join("templates"));
        let archive = store::test_archive(&[
            ("r/Rust.gitignore", "/target/\n"),
            ("r/Node.gitignore", "node_modules/\n"),
            ("r/Global/Linux.gitignore", "*~\n"),
        ]);
        store.unpack(archive.as_slice()).unwrap();
        let target = dir.join(".gitignore");

        apply(
            &store,
            Mode::Generate,
            selection(&["rust", "NODE"]),
            &target,
        )
        .unwrap();
        apply(&store, Mode::Add, selection(&["linux"]), &target).unwrap();
        apply(&store, Mode::Remove, selection(&["node"]), &target).unwrap();

        assert_eq!(
            fs::read_to_string(&target).unwrap(),
            "# === Rust ===\n/target/\n\n# === Global/Linux ===\n*~\n\n# === Custom ===\n"
        );
        assert!(apply(&store, Mode::Add, selection(&["nope"]), &target).is_err());

        let before = fs::read_to_string(&target).unwrap();
        apply(&store, Mode::Remove, selection(&["node"]), &target).unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), before);

        let missing = dir.join("missing");
        apply(&store, Mode::Remove, selection(&["rust"]), &missing).unwrap();
        assert!(!missing.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
