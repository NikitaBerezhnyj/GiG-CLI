use std::collections::HashSet;

const CUSTOM: &str = "Custom";

/// A .gitignore split into the templates gig-cli manages and the lines the user owns.
#[derive(Default)]
pub struct Document {
    pub templates: Vec<String>,
    custom: Vec<String>,
}

fn heading(name: &str) -> String {
    format!("# === {name} ===")
}

fn heading_name(line: &str) -> Option<&str> {
    line.strip_prefix("# === ")?.strip_suffix(" ===")
}

/// Reads the headings written by `render`. Lines under a template heading are dropped because
/// `render` rebuilds them. Everything else, including lines before the first heading, is kept
/// as custom.
pub fn parse(content: &str, is_template: impl Fn(&str) -> bool) -> Document {
    let mut document = Document::default();
    let mut in_template = false;
    for line in content.lines() {
        match heading_name(line) {
            Some(CUSTOM) => in_template = false,
            Some(name) if is_template(name) => {
                in_template = true;
                if !document.templates.iter().any(|t| t == name) {
                    document.templates.push(name.to_string());
                }
            }
            _ if in_template => {}
            _ => document.custom.push(line.to_string()),
        }
    }
    document
}

fn is_rule(line: &str) -> bool {
    !line.trim().is_empty() && !line.starts_with('#')
}

fn push_line(out: &mut Vec<String>, line: &str) {
    let blank = line.trim().is_empty();
    if blank && out.last().is_none_or(|l| l.is_empty()) {
        return;
    }
    out.push(if blank {
        String::new()
    } else {
        line.to_string()
    });
}

/// Builds the file: one section per template with repeated rules written only once, then the
/// custom lines under their own heading.
pub fn render<E>(
    document: &Document,
    mut body: impl FnMut(&str) -> Result<String, E>,
) -> Result<String, E> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for name in &document.templates {
        push_line(&mut out, "");
        push_line(&mut out, &heading(name));
        for line in body(name)?.lines() {
            if !is_rule(line) || seen.insert(line.trim().to_string()) {
                push_line(&mut out, line);
            }
        }
    }
    push_line(&mut out, "");
    push_line(&mut out, &heading(CUSTOM));
    for line in &document.custom {
        push_line(&mut out, line);
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    Ok(out.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;

    const NAMES: [&str; 3] = ["Rust", "Node", "Laravel"];

    fn body(name: &str) -> Result<String, Infallible> {
        Ok(match name {
            "Rust" => "# Cargo\n/target/\n",
            "Node" => "node_modules/\nbuild/\n",
            "Laravel" => "# PHP\nnode_modules/\n.env\n",
            _ => "",
        }
        .to_string())
    }

    fn open(content: &str) -> Document {
        parse(content, |n| NAMES.contains(&n))
    }

    fn doc(templates: &[&str]) -> Document {
        Document {
            templates: templates.iter().map(|s| s.to_string()).collect(),
            custom: Vec::new(),
        }
    }

    #[test]
    fn renders_sections_and_an_empty_custom_heading() {
        assert_eq!(
            render(&doc(&["Rust"]), body).unwrap(),
            "# === Rust ===\n# Cargo\n/target/\n\n# === Custom ===\n"
        );
    }

    #[test]
    fn a_shared_rule_is_written_once() {
        let text = render(&doc(&["Node", "Laravel"]), body).unwrap();
        assert_eq!(text.matches("node_modules/").count(), 1);
        assert!(text.contains(".env"));
    }

    #[test]
    fn removing_a_template_restores_a_rule_it_shared() {
        let both = render(&doc(&["Node", "Laravel"]), body).unwrap();
        let mut parsed = open(&both);
        parsed.templates.retain(|t| t != "Node");
        let text = render(&parsed, body).unwrap();

        assert!(text.contains("node_modules/"));
        assert!(!text.contains("build/"));
        assert!(text.contains("# === Laravel ==="));
    }

    #[test]
    fn existing_lines_and_the_custom_section_survive() {
        let parsed = open("secrets.txt\n\n# === Rust ===\n/old/\n\n# === Custom ===\n*.log\n");
        assert_eq!(parsed.templates, ["Rust"]);
        assert_eq!(
            render(&parsed, body).unwrap(),
            "# === Rust ===\n# Cargo\n/target/\n\n# === Custom ===\nsecrets.txt\n\n*.log\n"
        );
    }

    #[test]
    fn a_line_appended_after_the_custom_heading_is_kept() {
        let text = render(&doc(&["Rust"]), body).unwrap() + "extra\n";
        assert!(render(&open(&text), body)
            .unwrap()
            .ends_with("# === Custom ===\nextra\n"));
    }

    #[test]
    fn unknown_headings_are_ordinary_lines() {
        let parsed = open("# === Mine ===\nfoo\n");
        assert!(parsed.templates.is_empty());
        assert!(render(&parsed, body)
            .unwrap()
            .contains("# === Mine ===\nfoo"));
    }

    #[test]
    fn rendering_twice_gives_the_same_file() {
        let once = render(&doc(&["Rust", "Node", "Laravel"]), body).unwrap();
        assert_eq!(render(&open(&once), body).unwrap(), once);
    }
}
