//! Engine service layer. Every CLI command calls exactly one function here and renders the
//! typed, versioned result it returns.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use covenant_model::config::DEFAULT_CONFIG;
use covenant_model::scaffold::scaffold;
use covenant_model::syntax::is_obligation_id;
use covenant_model::{
    CONFIG_FILE, Diagnostic, Obligation, Parsed, ProjectConfig, Target, contract_hash, parse,
};
use serde::Serialize;

pub const SCHEMA_INIT: &str = "covenant.init/1";
pub const SCHEMA_NEW: &str = "covenant.new/1";
pub const SCHEMA_LINT: &str = "covenant.lint/1";
pub const SCHEMA_OBLIGATION: &str = "covenant.obligation/1";
pub const SCHEMA_ERROR: &str = "covenant.error/1";

pub const POLICY_FILE: &str = "policy.toml";
pub const EVIDENCE_DIR: &str = ".covenant/evidence";
const POLICY_PLACEHOLDER: &str =
    "# Covenant policy. The gate schema is not defined yet; this file is intentionally empty.\n";

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    /// Bad arguments: an invalid id or target, an unknown id, a file that already exists.
    #[error("{0}")]
    Usage(String),
    /// A missing or invalid `covenant.toml`, or a missing obligations directory.
    #[error("{0}")]
    Config(String),
    /// The requested obligation has lint errors.
    #[error("lint found {} error(s)", .0.errors)]
    Findings(Box<LintReport>),
    #[error("{path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
}

impl EngineError {
    /// Process exit code, as listed in docs/ARCHITECTURE.md.
    pub fn exit_code(&self) -> u8 {
        match self {
            EngineError::Findings(_) => 1,
            EngineError::Usage(_) | EngineError::Config(_) => 2,
            EngineError::Io { .. } => 4,
        }
    }

    pub fn report(&self) -> ErrorReport {
        let kind = match self {
            EngineError::Usage(_) => "usage",
            EngineError::Config(_) => "config",
            EngineError::Findings(_) => "findings",
            EngineError::Io { .. } => "io",
        };
        ErrorReport {
            schema: SCHEMA_ERROR,
            kind,
            message: self.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ErrorReport {
    pub schema: &'static str,
    pub kind: &'static str,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InitReport {
    pub schema: &'static str,
    pub created: Vec<String>,
    pub existing: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NewReport {
    pub schema: &'static str,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LintReport {
    pub schema: &'static str,
    pub files: usize,
    pub errors: usize,
    pub warnings: usize,
    pub diagnostics: Vec<Diagnostic>,
}

impl LintReport {
    pub fn has_errors(&self) -> bool {
        self.errors > 0
    }

    fn from_parsed<'a>(parsed: impl IntoIterator<Item = &'a Parsed>) -> Self {
        let mut files = 0;
        let mut diagnostics = Vec::new();
        for p in parsed {
            files += 1;
            diagnostics.extend(p.diagnostics.iter().cloned());
        }
        let errors = diagnostics.iter().filter(|d| d.is_error()).count();
        LintReport {
            schema: SCHEMA_LINT,
            files,
            errors,
            warnings: diagnostics.len() - errors,
            diagnostics,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ShowReport {
    pub schema: &'static str,
    pub contract_hash: String,
    pub obligation: Obligation,
}

fn io_err(path: &Path) -> impl FnOnce(std::io::Error) -> EngineError + '_ {
    move |source| EngineError::Io {
        path: path.display().to_string(),
        source,
    }
}

/// `path` relative to `root`, with `/` separators.
fn relative(root: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(root).unwrap_or(path);
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn load_config(root: &Path) -> Result<ProjectConfig, EngineError> {
    let path = root.join(CONFIG_FILE);
    if !path.is_file() {
        return Err(EngineError::Config(format!(
            "no {CONFIG_FILE} in {}; run `covenant init`",
            root.display()
        )));
    }
    let text = fs::read_to_string(&path).map_err(io_err(&path))?;
    ProjectConfig::from_toml(&text).map_err(|e| EngineError::Config(e.to_string()))
}

fn collect_md(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), EngineError> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir).map_err(io_err(dir))? {
        entries.push(entry.map_err(io_err(dir))?.path());
    }
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_md(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
    Ok(())
}

/// Parse every obligation file in the project and add project-level diagnostics.
fn parse_project(root: &Path, config: &ProjectConfig) -> Result<Vec<Parsed>, EngineError> {
    let mut paths = Vec::new();
    for dir in &config.project.obligations {
        let path = root.join(dir);
        if !path.is_dir() {
            return Err(EngineError::Config(format!(
                "obligations directory `{dir}` does not exist"
            )));
        }
        collect_md(&path, &mut paths)?;
    }
    let mut files: Vec<(String, PathBuf)> =
        paths.into_iter().map(|p| (relative(root, &p), p)).collect();
    files.sort();
    files.dedup_by(|a, b| a.0 == b.0);

    let mut parsed = Vec::new();
    for (rel, path) in files {
        let text = fs::read_to_string(&path).map_err(io_err(&path))?;
        parsed.push(parse(&rel, &text));
    }
    add_duplicate_ids(&mut parsed);
    Ok(parsed)
}

fn add_duplicate_ids(parsed: &mut [Parsed]) {
    let mut by_id: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, p) in parsed.iter().enumerate() {
        if let Some(id) = &p.id {
            by_id.entry(id.value.clone()).or_default().push(i);
        }
    }
    for (id, members) in by_id.into_iter().filter(|(_, m)| m.len() > 1) {
        for &i in &members {
            let others: Vec<&str> = members
                .iter()
                .filter(|&&j| j != i)
                .map(|&j| parsed[j].file.as_str())
                .collect();
            let at = parsed[i].id.as_ref().map_or((1, 1), |r| (r.line, r.column));
            let message = format!("id `{id}` is also declared in {}", others.join(", "));
            let file = parsed[i].file.clone();
            parsed[i].push(Diagnostic::error(&file, "duplicate-id", at, message));
        }
    }
}

fn select<'a>(parsed: &'a [Parsed], id: &str) -> Result<Vec<&'a Parsed>, EngineError> {
    let found: Vec<&Parsed> = parsed
        .iter()
        .filter(|p| p.id.as_ref().is_some_and(|r| r.value == id))
        .collect();
    if found.is_empty() {
        return Err(EngineError::Usage(format!("no obligation with id `{id}`")));
    }
    Ok(found)
}

/// `covenant init`: create whatever of the project skeleton is missing. Never overwrites.
pub fn init(root: &Path) -> Result<InitReport, EngineError> {
    let mut created = Vec::new();
    let mut existing = Vec::new();

    let config_path = root.join(CONFIG_FILE);
    if config_path.exists() {
        existing.push(CONFIG_FILE.to_string());
    } else {
        fs::write(&config_path, DEFAULT_CONFIG).map_err(io_err(&config_path))?;
        created.push(CONFIG_FILE.to_string());
    }
    let config = load_config(root)?;

    let mut dirs: Vec<&str> = config
        .project
        .obligations
        .iter()
        .map(String::as_str)
        .collect();
    dirs.push(EVIDENCE_DIR);
    for dir in dirs {
        let path = root.join(dir);
        let rel = relative(root, &path);
        if path.is_dir() {
            existing.push(rel);
        } else {
            fs::create_dir_all(&path).map_err(io_err(&path))?;
            created.push(rel);
        }
    }

    let policy = root.join(POLICY_FILE);
    if policy.exists() {
        existing.push(POLICY_FILE.to_string());
    } else {
        fs::write(&policy, POLICY_PLACEHOLDER).map_err(io_err(&policy))?;
        created.push(POLICY_FILE.to_string());
    }

    Ok(InitReport {
        schema: SCHEMA_INIT,
        created,
        existing,
    })
}

/// `covenant new <id> --target <target>`: scaffold an obligation file.
pub fn new_obligation(root: &Path, id: &str, target: &str) -> Result<NewReport, EngineError> {
    if !is_obligation_id(id) {
        return Err(EngineError::Usage(format!(
            "`{id}` is not a valid obligation id; use dotted lowercase, like `sorted.insert_sorted`"
        )));
    }
    let target: Target = target
        .parse()
        .map_err(|e| EngineError::Usage(format!("--target: {e}")))?;
    let config = load_config(root)?;
    let parsed = parse_project(root, &config)?;
    if let Some(p) = parsed
        .iter()
        .find(|p| p.id.as_ref().is_some_and(|r| r.value == id))
    {
        return Err(EngineError::Usage(format!(
            "id `{id}` is already declared in {}",
            p.file
        )));
    }

    let dir = config.project.obligations[0].trim_end_matches('/');
    let rel = format!("{dir}/{}.md", id.split('.').collect::<Vec<_>>().join("/"));
    let path = root.join(&rel);
    if path.exists() {
        return Err(EngineError::Usage(format!("{rel} already exists")));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io_err(parent))?;
    }
    fs::write(&path, scaffold(id, &target)).map_err(io_err(&path))?;
    Ok(NewReport {
        schema: SCHEMA_NEW,
        path: relative(root, &path),
    })
}

/// `covenant lint [<id>]`: structural lint of every obligation file, or of one obligation.
pub fn lint(root: &Path, id: Option<&str>) -> Result<LintReport, EngineError> {
    let config = load_config(root)?;
    let parsed = parse_project(root, &config)?;
    Ok(match id {
        None => LintReport::from_parsed(&parsed),
        Some(id) => LintReport::from_parsed(select(&parsed, id)?),
    })
}

/// `covenant show <id>`: the parsed model plus its contract hash.
pub fn show(root: &Path, id: &str) -> Result<ShowReport, EngineError> {
    let config = load_config(root)?;
    let parsed = parse_project(root, &config)?;
    let found = select(&parsed, id)?;
    match found.as_slice() {
        [
            Parsed {
                obligation: Some(o),
                ..
            },
        ] => Ok(ShowReport {
            schema: SCHEMA_OBLIGATION,
            contract_hash: contract_hash(o),
            obligation: o.clone(),
        }),
        _ => Err(EngineError::Findings(Box::new(LintReport::from_parsed(
            found,
        )))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_is_idempotent_and_new_scaffolds_clean_file() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        let first = init(root).unwrap();
        assert_eq!(
            first.created,
            vec![
                "covenant.toml",
                "obligations",
                ".covenant/evidence",
                "policy.toml"
            ]
        );
        assert!(first.existing.is_empty());
        let second = init(root).unwrap();
        assert!(second.created.is_empty());
        assert_eq!(second.existing.len(), 4);

        let made = new_obligation(root, "demo.foo", "python:demo:foo").unwrap();
        assert_eq!(made.path, "obligations/demo/foo.md");
        let report = lint(root, None).unwrap();
        assert_eq!((report.files, report.errors), (1, 0));

        let again = new_obligation(root, "demo.foo", "python:demo:foo").unwrap_err();
        assert_eq!(again.exit_code(), 2);
        assert_eq!(
            new_obligation(root, "Demo", "python:demo:foo")
                .unwrap_err()
                .exit_code(),
            2
        );
        assert_eq!(
            new_obligation(root, "demo.bar", "python:demo")
                .unwrap_err()
                .exit_code(),
            2
        );

        let shown = show(root, "demo.foo").unwrap();
        assert_eq!(shown.contract_hash.len(), 64);
        assert_eq!(show(root, "nope").unwrap_err().exit_code(), 2);
    }

    #[test]
    fn missing_config_is_a_config_error() {
        let dir = tempfile::tempdir().unwrap();
        let e = lint(dir.path(), None).unwrap_err();
        assert!(matches!(e, EngineError::Config(_)));
        assert_eq!(e.exit_code(), 2);
    }
}
