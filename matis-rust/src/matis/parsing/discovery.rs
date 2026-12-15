//! Source discovery with nested Git and Matis ignore rules, without Git.
pub use super::catalog::LANGUAGES as SUPPORTED_LANGUAGES;
use super::ignore_spec::IgnoreSpec;
use crate::domain::models::SourceFile;
use anyhow::{Context, Result, anyhow, bail};
#[path = "discovery_open.rs"]
mod discovery_open;
use discovery_open::SourceRoot;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::OnceLock,
};

pub const IGNORED_DIRECTORIES: &[&str] = &[
    ".git",
    ".idea",
    ".next",
    ".output",
    ".venv",
    "build",
    "coverage",
    "deps",
    "dist",
    "node_modules",
    "target",
    "vendor",
];

/// Return the Rust importer's language IDs, initializing the shared catalog on first use.
pub fn supported_languages() -> &'static HashSet<String> {
    static CATALOG: OnceLock<HashSet<String>> = OnceLock::new();
    CATALOG.get_or_init(|| SUPPORTED_LANGUAGES.iter().map(|s| s.to_string()).collect())
}

/// Test whether the exact language ID is in the Rust importer's catalog.
pub fn is_supported_language(language: &str) -> bool {
    supported_languages().contains(language)
}

/// Accept a language ID supported by the Rust importer.
///
/// # Errors
/// Returns an error if `language` is not in the importer catalog.
pub fn require_supported_language(language: &str) -> Result<()> {
    if !is_supported_language(language) {
        bail!("Unsupported Rust importer language: {language}");
    }
    Ok(())
}

/// Resolve a relative or absolute repository directory; Git metadata is not required.
/// Return its absolute path with symlinks and parent segments resolved.
///
/// # Errors
/// Returns an error for a non-directory, failed filesystem inspection, or excessive symlink depth.
pub fn validate_repository(root: &Path) -> Result<PathBuf> {
    let resolved = resolve_path(root, 0)?;
    if !metadata(&resolved)?.is_some_and(|info| info.is_dir()) {
        bail!("Repository does not exist: {}", resolved.display());
    }
    Ok(resolved)
}

fn resolve_path(path: &Path, depth: usize) -> Result<PathBuf> {
    if depth > 64 {
        bail!("Symlink loop while resolving {}", path.display());
    }
    let absolute = std::path::absolute(path)?;
    let mut resolved = PathBuf::new();
    for component in absolute.components() {
        resolve_component(&mut resolved, component, depth)?;
    }
    Ok(resolved)
}

fn resolve_component(resolved: &mut PathBuf, component: std::path::Component<'_>, depth: usize) -> Result<()> {
    use std::path::Component;
    match component {
        Component::ParentDir => {
            resolved.pop();
        }
        Component::CurDir => {}
        component => resolved.push(component.as_os_str()),
    }
    resolve_symlink(resolved, depth)
}

fn resolve_symlink(resolved: &mut PathBuf, depth: usize) -> Result<()> {
    let info = match fs::symlink_metadata(&*resolved) {
        Ok(info) => Some(info),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error).with_context(|| format!("Cannot inspect path {}", resolved.display())),
    };
    if info.is_some_and(|info| info.is_symlink()) {
        let target = fs::read_link(&*resolved)?;
        let target =
            if target.is_absolute() { target } else { resolved.parent().unwrap_or(Path::new("/")).join(target) };
        *resolved = resolve_path(&target, depth + 1)?;
    }
    Ok(())
}

/// Detect a supported language ID from the basename without reading the file.
/// Return `None` for missing or non-UTF-8 basenames, unknown names, or unsupported languages.
pub fn detect_language(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let language = tree_sitter_language_pack::detect_language_from_path(name)?;
    is_supported_language(language).then(|| language.to_owned())
}

struct Rules {
    base: PathBuf,
    spec: IgnoreSpec,
}

fn metadata(path: &Path) -> Result<Option<fs::Metadata>> {
    match fs::metadata(path) {
        Ok(info) => Ok(Some(info)),
        // Broken and self-looping symlinks are intentionally absent from discovery.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound || error.raw_os_error() == Some(libc::ELOOP) => {
            Ok(None)
        }
        Err(error) => Err(error).with_context(|| format!("Cannot inspect path {}", path.display())),
    }
}

fn directory_rules(base: &Path, rules: &mut Vec<Rc<Rules>>, filename: &str) -> Result<()> {
    let path = base.join(filename);
    if metadata(&path)?.is_some_and(|info| info.is_file()) {
        let content = fs::read_to_string(&path)?;
        rules.push(Rc::new(Rules { base: base.to_owned(), spec: IgnoreSpec::new(&content)? }));
    }
    Ok(())
}

fn is_ignored(path: &Path, rules: &[Rc<Rules>], is_dir: bool) -> bool {
    let mut ignored = false;
    for rule in rules {
        let relative = path.strip_prefix(&rule.base).unwrap_or(path).to_string_lossy();
        let relative = format!("{relative}{}", if is_dir { "/" } else { "" });
        if let Some(include) = rule.spec.check_file(&relative) {
            ignored = include;
        }
    }
    ignored
}

#[derive(Clone)]
struct DirectoryContext {
    base: PathBuf,
    git: Vec<Rc<Rules>>,
    matis: Vec<Rc<Rules>>,
    use_gitignore: bool,
}

impl DirectoryContext {
    fn include_directory(&self, path: &Path) -> bool {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if name == ".git" || is_ignored(path, &self.matis, true) {
            return false;
        }
        if self.use_gitignore {
            return !is_ignored(path, &self.git, true);
        }
        !IGNORED_DIRECTORIES.contains(&name.as_ref()) && !name.contains("generated")
    }
    fn include_file(&self, path: &Path) -> bool {
        path.file_name().is_some_and(|name| name != ".git")
            && !is_ignored(path, &self.git, false)
            && !is_ignored(path, &self.matis, false)
    }
    fn load_rules(&mut self) -> Result<()> {
        if self.use_gitignore {
            directory_rules(&self.base, &mut self.git, ".gitignore")?;
        }
        directory_rules(&self.base, &mut self.matis, ".matisignore")?;
        Ok(())
    }
}

fn walk_directory(mut context: DirectoryContext, paths: &mut Vec<PathBuf>) -> Result<()> {
    context.load_rules()?;
    let entries =
        fs::read_dir(&context.base).with_context(|| format!("Cannot scan directory {}", context.base.display()))?;
    for entry in entries {
        visit_entry(entry?.path(), &context, paths)?;
    }
    Ok(())
}

fn visit_entry(path: PathBuf, context: &DirectoryContext, paths: &mut Vec<PathBuf>) -> Result<()> {
    let Some(info) = metadata(&path)? else { return Ok(()) };
    if !info.is_dir() {
        if context.include_file(&path) {
            paths.push(path);
        }
        return Ok(());
    }
    if context.include_directory(&path) && !fs::symlink_metadata(&path)?.is_symlink() {
        let child = DirectoryContext { base: path, ..context.clone() };
        walk_directory(child, paths)?;
    }
    Ok(())
}

/// Collect unsorted absolute file paths under `root` using discovery ignore rules.
/// A root `.gitignore` enables nested Git rules; otherwise built-in directory exclusions apply.
/// Always apply `.matisignore`; skip Git metadata, directory symlinks, and external targets.
///
/// # Errors
/// Returns an error if path resolution, traversal, ignore-file decoding or compilation,
/// or filesystem inspection fails.
pub fn repository_paths(root: &Path) -> Result<Vec<PathBuf>> {
    let root = resolve_path(root, 0)?;
    let mut paths = vec![];
    let context = DirectoryContext {
        base: root.clone(),
        git: vec![],
        matis: vec![],
        use_gitignore: metadata(&root.join(".gitignore"))?.is_some_and(|info| info.is_file()),
    };
    walk_directory(context, &mut paths)?;
    let mut contained = vec![];
    for path in paths {
        if metadata(&path)?.is_some_and(|info| info.is_file()) && fs::canonicalize(&path)?.starts_with(&root) {
            contained.push(path);
        }
    }
    Ok(contained)
}

/// Read supported sources in sorted path order, applying repository discovery rules.
/// Return raw bytes, absolute paths, and root-relative paths with `/` separators.
/// Files whose resolved targets leave the root are skipped; no Git command runs.
///
/// # Errors
/// Returns an error if path resolution, discovery, secure source reads, ignore-file
/// decoding or compilation, or root-relative path conversion fails.
pub fn discover_files(root: &Path) -> Result<Vec<SourceFile>> {
    let root = resolve_path(root, 0)?;
    let source_root = SourceRoot::new(&root)?;
    let mut paths = repository_paths(&root)?;
    paths.sort();
    let mut files = Vec::new();
    for path in paths {
        let Some(language) = detect_language(&path) else { continue };
        let Some(source) = source_root.read(&path)? else { continue };
        files.push(SourceFile {
            path: path
                .strip_prefix(&root)
                .map_err(|e| anyhow!(e))?
                .to_string_lossy()
                .replace(std::path::MAIN_SEPARATOR, "/"),
            source,
            absolute_path: path,
            language,
        });
    }
    Ok(files)
}

#[cfg(test)]
#[path = "../../../tests/unit/parsing/discovery_tests.rs"]
mod policy_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use cucumber::{gherkin::Step, given, then, when};

    use tempfile::TempDir;
    #[given("an empty source discovery root")]
    fn empty(world: &mut crate::World) -> Result<()> {
        world.put(tempfile::tempdir()?);
        Ok(())
    }

    #[given(regex = r"^source discovery has files (.+)$")]
    fn files(world: &mut crate::World, names: String) -> Result<()> {
        let root = world.get::<TempDir>().path();
        for name in names.split_whitespace() {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, "run()")?;
        }
        Ok(())
    }

    #[given(regex = r"^source discovery rules in (\S+) are (.+)$")]
    fn set_rules(world: &mut crate::World, path: String, rules: String) -> Result<()> {
        fs::write(world.get::<TempDir>().path().join(path), rules.replace(' ', "\n") + "\n")?;
        Ok(())
    }

    #[given("source discovery has internal, escaping, cyclic and dangling aliases")]
    fn aliases(world: &mut crate::World) -> Result<()> {
        use std::os::unix::fs::symlink;
        let root = world.get::<TempDir>().path();
        let outside = tempfile::tempdir()?;
        fs::write(outside.path().join("outside.py"), "hidden()")?;
        symlink(root.join("main.py"), root.join("alias.py"))?;
        symlink(outside.path().join("outside.py"), root.join("outside.py"))?;
        symlink(root, root.join("cycle"))?;
        symlink("loop.py", root.join("loop.py"))?;
        symlink("missing.py", root.join("dangling.py"))?;
        world.put(Box::new(outside));
        Ok(())
    }

    #[when("source discovery scans the root")]
    fn scan(world: &mut crate::World) -> Result<()> {
        world.put(discover_files(world.get::<TempDir>().path())?);
        Ok(())
    }

    #[then(regex = r"^source discovery finds Python paths (.+)$")]
    fn paths(world: &mut crate::World, expected: String) {
        let files = world.get::<Vec<SourceFile>>();
        assert!(files.iter().all(|f| f.language == "python"));
        assert_eq!(
            files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(),
            expected.split_whitespace().filter(|s| *s != "none").collect::<Vec<_>>()
        );
    }

    #[then("source discovery recognizes only these dedicated grammars")]
    fn catalog(world: &mut crate::World, step: &Step) {
        let rows = &step.table.as_ref().unwrap().rows[1..];
        assert_eq!(supported_languages().len(), rows.len());
        assert!(is_supported_language("jsx"));
        let files = world.get::<Vec<SourceFile>>();
        assert_eq!(files.len(), rows.len());
        for row in rows {
            assert!(is_supported_language(&row[1]));
            assert_eq!(detect_language(Path::new(&row[0])).as_ref(), Some(&row[1]));
            assert!(files.iter().any(|f| f.path == row[0] && f.language == row[1]));
        }
    }

    #[then(regex = r"^source discovery cannot classify (.+)$")]
    fn unknown(_world: &mut crate::World, names: String) {
        for name in names.split_whitespace() {
            assert_eq!(detect_language(Path::new(name)), None);
        }
    }

    #[then(regex = r"^source discovery rejects grammars (.+)$")]
    fn unsupported(_world: &mut crate::World, names: String) {
        for name in names.split_whitespace() {
            assert!(require_supported_language(name).is_err());
        }
    }

    #[when(regex = r"^source discovery validates (.+)$")]
    fn validate(world: &mut crate::World, path: String) {
        world.put(validate_repository(&world.get::<TempDir>().path().join(path)));
    }

    #[then("source discovery resolves the original root")]
    fn resolved(world: &mut crate::World) {
        assert_eq!(world.get::<Result<PathBuf>>().as_ref().unwrap(), world.get::<TempDir>().path());
    }

    #[then("source discovery rejects the missing root")]
    fn missing(world: &mut crate::World) {
        assert!(world.get::<Result<PathBuf>>().is_err());
    }
}
