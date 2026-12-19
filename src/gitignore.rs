fn markers(name: &str) -> (String, String) {
    (
        format!("# >>> gig-cli: {name}"),
        format!("# <<< gig-cli: {name}"),
    )
}

fn find_block(lines: &[String], name: &str) -> Option<(usize, usize)> {
    let (start, end) = markers(name);
    let first = lines.iter().position(|l| *l == start)?;
    let last = first + lines[first..].iter().position(|l| *l == end)?;
    Some((first, last))
}

fn split(content: &str) -> Vec<String> {
    content.lines().map(str::to_string).collect()
}

fn join(lines: &[String]) -> String {
    if lines.is_empty() {
        String::new()
    } else {
        lines.join("\n") + "\n"
    }
}

fn block(name: &str, body: &str) -> Vec<String> {
    let (start, end) = markers(name);
    let mut lines = vec![start];
    lines.extend(body.trim_end().lines().map(str::to_string));
    lines.push(end);
    lines
}

/// Appends the technology's block, or refreshes it in place if it is already there.
pub fn add(content: &str, name: &str, body: &str) -> String {
    let mut lines = split(content);
    let block = block(name, body);
    match find_block(&lines, name) {
        Some((first, last)) => {
            lines.splice(first..=last, block);
        }
        None => {
            if lines.last().is_some_and(|l| !l.is_empty()) {
                lines.push(String::new());
            }
            lines.extend(block);
        }
    }
    join(&lines)
}

/// Removes the technology's block and leaves every other line untouched.
pub fn remove(content: &str, name: &str) -> String {
    let mut lines = split(content);
    if let Some((mut first, mut last)) = find_block(&lines, name) {
        if lines.get(last + 1).is_some_and(|l| l.is_empty()) {
            last += 1;
        } else if last + 1 == lines.len() && first > 0 && lines[first - 1].is_empty() {
            first -= 1;
        }
        lines.drain(first..=last);
    }
    join(&lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_to_empty_content() {
        assert_eq!(
            add("", "Rust", "/target/\n"),
            "# >>> gig-cli: Rust\n/target/\n# <<< gig-cli: Rust\n"
        );
    }

    #[test]
    fn add_keeps_existing_lines_and_separates_blocks() {
        let content = add("secrets.txt\n", "Rust", "/target/");
        let content = add(&content, "Node", "node_modules/");
        assert_eq!(
            content,
            "secrets.txt\n\n# >>> gig-cli: Rust\n/target/\n# <<< gig-cli: Rust\n\n# >>> gig-cli: Node\nnode_modules/\n# <<< gig-cli: Node\n"
        );
    }

    #[test]
    fn add_twice_refreshes_the_block() {
        let once = add("", "Rust", "/target/");
        assert_eq!(add(&once, "Rust", "/target/"), once);
        assert_eq!(
            add(&once, "Rust", "/target/\n*.pdb"),
            "# >>> gig-cli: Rust\n/target/\n*.pdb\n# <<< gig-cli: Rust\n"
        );
    }

    #[test]
    fn remove_deletes_only_its_block() {
        let content = add("secrets.txt\n", "Rust", "build/\n.env");
        let content = add(&content, "Node", "build/\nnode_modules/");
        assert_eq!(
            remove(&content, "Rust"),
            "secrets.txt\n\n# >>> gig-cli: Node\nbuild/\nnode_modules/\n# <<< gig-cli: Node\n"
        );
    }

    #[test]
    fn remove_last_block_leaves_user_lines() {
        let content = add("secrets.txt\n", "Rust", "/target/");
        assert_eq!(remove(&content, "Rust"), "secrets.txt\n");
    }

    #[test]
    fn remove_missing_block_changes_nothing() {
        assert_eq!(remove("a\nb\n", "Rust"), "a\nb\n");
    }

    #[test]
    fn unterminated_block_is_not_touched() {
        let content = "# >>> gig-cli: Rust\n/target/\n";
        assert_eq!(remove(content, "Rust"), content);
    }
}
