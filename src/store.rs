use flate2::read::GzDecoder;
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

pub type BoxResult<T> = Result<T, Box<dyn Error>>;

const ARCHIVE_URL: &str = "https://codeload.github.com/github/gitignore/tar.gz/refs/heads/main";

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn at_default_location() -> BoxResult<Self> {
        let cache = dirs::cache_dir().ok_or("cannot determine the cache directory")?;
        Ok(Self::at(cache.join("gig-cli").join("templates")))
    }

    pub fn at(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn is_empty(&self) -> bool {
        !self.dir.is_dir()
    }

    pub fn update(&self) -> BoxResult<usize> {
        let response = ureq::get(ARCHIVE_URL).call()?;
        self.unpack(response.into_body().into_reader())
    }

    /// Replaces the cache with the `.gitignore` files of a gzipped tarball, all or nothing.
    pub fn unpack(&self, archive: impl Read) -> BoxResult<usize> {
        let staging = self.dir.with_extension("tmp");
        let _ = fs::remove_dir_all(&staging);

        let mut count = 0;
        let mut aliases = Vec::new();
        for entry in tar::Archive::new(GzDecoder::new(archive)).entries()? {
            let mut entry = entry?;
            let kind = entry.header().entry_type();
            if kind.is_symlink() {
                if let (Some(alias), Some(link)) =
                    (template_path(&entry.path()?), entry.link_name()?)
                {
                    aliases.push((alias, link.into_owned()));
                }
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            let Some(relative) = template_path(&entry.path()?) else {
                continue;
            };
            let target = staging.join(relative);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            io::copy(&mut entry, &mut File::create(target)?)?;
            count += 1;
        }

        for (alias, link) in aliases {
            if !link.components().all(|c| matches!(c, Component::Normal(_))) {
                continue;
            }
            let folder = alias.parent().unwrap_or(Path::new(""));
            if fs::copy(staging.join(folder).join(link), staging.join(alias)).is_ok() {
                count += 1;
            }
        }

        if count == 0 {
            let _ = fs::remove_dir_all(&staging);
            return Err("the archive contains no .gitignore templates".into());
        }
        let _ = fs::remove_dir_all(&self.dir);
        fs::rename(&staging, &self.dir)?;
        Ok(count)
    }

    /// Template names such as `Rust`, `Global/Linux` or `community/AWS/CDK`, sorted.
    pub fn names(&self) -> BoxResult<Vec<String>> {
        let mut names = Vec::new();
        collect_names(&self.dir, &self.dir, &mut names)?;
        names.sort();
        Ok(names)
    }

    pub fn read(&self, name: &str) -> BoxResult<String> {
        Ok(fs::read_to_string(
            self.dir.join(format!("{name}.gitignore")),
        )?)
    }
}

fn template_path(archive_path: &Path) -> Option<PathBuf> {
    if archive_path.extension()? != "gitignore" {
        return None;
    }
    let relative: PathBuf = archive_path.components().skip(1).collect();
    let safe = relative.components().next().is_some()
        && relative
            .components()
            .all(|c| matches!(c, Component::Normal(_)));
    safe.then_some(relative)
}

fn collect_names(root: &Path, dir: &Path, names: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_names(root, &path, names)?;
        } else if path.extension().is_some_and(|e| e == "gitignore") {
            let relative = path.strip_prefix(root).unwrap_or(&path).with_extension("");
            names.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

/// Finds a template by full path or bare name, ignoring case. A bare name that exists in
/// several places resolves to the root template first, then `Global/`, then `community/`.
/// On failure returns names that contain the query.
pub fn resolve<'a>(names: &'a [String], query: &str) -> Result<&'a str, Vec<&'a str>> {
    let query = query.to_lowercase();
    if let Some(name) = names.iter().find(|n| n.to_lowercase() == query) {
        return Ok(name);
    }
    let rank = |name: &str| match name {
        n if !n.contains('/') => 0,
        n if n.starts_with("Global/") => 1,
        _ => 2,
    };
    let stem = |name: &str| name.rsplit('/').next().unwrap_or(name).to_lowercase();
    if let Some(name) = names
        .iter()
        .filter(|n| stem(n) == query)
        .min_by_key(|n| (rank(n), n.as_str()))
    {
        return Ok(name);
    }
    Err(names
        .iter()
        .filter(|n| n.to_lowercase().contains(&query))
        .take(5)
        .map(String::as_str)
        .collect())
}

#[cfg(test)]
pub(crate) fn test_archive(files: &[(&str, &str)]) -> Vec<u8> {
    use flate2::{write::GzEncoder, Compression};
    let mut builder = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    for (path, body) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(body.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append_data(&mut header, path, body.as_bytes())
            .unwrap();
    }
    builder.into_inner().unwrap().finish().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store(test: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("gig-cli-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Store::at(dir)
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn unpack_keeps_only_templates_and_strips_the_top_folder() {
        let store = temp_store("unpack");
        let data = test_archive(&[
            ("repo-main/Rust.gitignore", "/target/\n"),
            ("repo-main/Global/Linux.gitignore", "*~\n"),
            ("repo-main/community/AWS/CDK.gitignore", "cdk.out/\n"),
            ("repo-main/README.md", "docs"),
        ]);

        assert_eq!(store.unpack(data.as_slice()).unwrap(), 3);
        assert_eq!(
            store.names().unwrap(),
            ["Global/Linux", "Rust", "community/AWS/CDK"]
        );
        assert_eq!(store.read("Rust").unwrap(), "/target/\n");
        let _ = fs::remove_dir_all(&store.dir);
    }

    #[test]
    fn unpack_replaces_the_previous_cache() {
        let store = temp_store("replace");
        store
            .unpack(test_archive(&[("r/Old.gitignore", "x")]).as_slice())
            .unwrap();
        store
            .unpack(test_archive(&[("r/New.gitignore", "y")]).as_slice())
            .unwrap();

        assert_eq!(store.names().unwrap(), ["New"]);
        let _ = fs::remove_dir_all(&store.dir);
    }

    #[test]
    fn unpack_without_templates_keeps_the_previous_cache() {
        let store = temp_store("empty");
        store
            .unpack(test_archive(&[("r/Keep.gitignore", "x")]).as_slice())
            .unwrap();

        assert!(store
            .unpack(test_archive(&[("r/README.md", "y")]).as_slice())
            .is_err());
        assert_eq!(store.names().unwrap(), ["Keep"]);
        let _ = fs::remove_dir_all(&store.dir);
    }

    #[test]
    fn unpack_copies_symlinked_aliases() {
        let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(
            Vec::new(),
            flate2::Compression::default(),
        ));
        let mut file = tar::Header::new_gnu();
        file.set_size(4);
        file.set_cksum();
        builder
            .append_data(&mut file, "r/Global/MATLAB.gitignore", "*.m~".as_bytes())
            .unwrap();
        let mut link = tar::Header::new_gnu();
        link.set_entry_type(tar::EntryType::Symlink);
        link.set_size(0);
        builder
            .append_link(&mut link, "r/Global/Octave.gitignore", "MATLAB.gitignore")
            .unwrap();
        let data = builder.into_inner().unwrap().finish().unwrap();

        let store = temp_store("alias");
        assert_eq!(store.unpack(data.as_slice()).unwrap(), 2);
        assert_eq!(store.read("Global/Octave").unwrap(), "*.m~");
        let _ = fs::remove_dir_all(&store.dir);
    }

    #[test]
    fn resolve_ignores_case_and_accepts_full_paths() {
        let all = names(&["Global/Linux", "Node", "community/AWS/CDK"]);
        assert_eq!(resolve(&all, "node"), Ok("Node"));
        assert_eq!(resolve(&all, "LINUX"), Ok("Global/Linux"));
        assert_eq!(resolve(&all, "community/aws/cdk"), Ok("community/AWS/CDK"));
        assert_eq!(resolve(&all, "cdk"), Ok("community/AWS/CDK"));
    }

    #[test]
    fn resolve_prefers_root_then_global_then_community() {
        let all = names(&["community/Racket", "Global/Racket", "Racket"]);
        assert_eq!(resolve(&all, "racket"), Ok("Racket"));
        assert_eq!(resolve(&all[..2], "racket"), Ok("Global/Racket"));
    }

    #[test]
    fn resolve_suggests_names_containing_the_query() {
        let all = names(&["Node", "Nodejs", "Rust"]);
        assert_eq!(resolve(&all, "nod"), Err(vec!["Node", "Nodejs"]));
        assert_eq!(resolve(&all, "zzz"), Err(vec![]));
    }
}
