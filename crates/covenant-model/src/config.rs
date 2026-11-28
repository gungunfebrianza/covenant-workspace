//! `covenant.toml`, the project config at the repo root.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const CONFIG_FILE: &str = "covenant.toml";

/// Written by `covenant init` when no config exists.
pub const DEFAULT_CONFIG: &str = r#"[project]
obligations = ["obligations"]

[adapters.python]
command = ["covenant-py"]   # resolved from the project venv
paths = ["."]               # added to sys.path before importing targets
"#;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectConfig {
    pub project: ProjectSection,
    #[serde(default)]
    pub adapters: BTreeMap<String, AdapterConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectSection {
    /// Directories, relative to the project root, searched recursively for `*.md`.
    pub obligations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdapterConfig {
    pub command: Vec<String>,
    /// Added to the adapter's import path before targets are imported.
    #[serde(default)]
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{CONFIG_FILE}: {0}")]
pub struct ConfigError(pub String);

impl ProjectConfig {
    pub fn from_toml(text: &str) -> Result<Self, ConfigError> {
        let config: ProjectConfig =
            toml::from_str(text).map_err(|e| ConfigError(e.message().to_string()))?;
        if config.project.obligations.is_empty() {
            return Err(ConfigError(
                "`project.obligations` must list at least one directory".to_string(),
            ));
        }
        for (name, adapter) in &config.adapters {
            if adapter.command.is_empty() {
                return Err(ConfigError(format!(
                    "`adapters.{name}.command` must not be empty"
                )));
            }
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_parses() {
        let c = ProjectConfig::from_toml(DEFAULT_CONFIG).unwrap();
        assert_eq!(c.project.obligations, vec!["obligations"]);
        assert_eq!(c.adapters["python"].command, vec!["covenant-py"]);
        assert_eq!(c.adapters["python"].paths, vec!["."]);
    }

    #[test]
    fn rejects_unknown_fields_and_empty_lists() {
        assert!(ProjectConfig::from_toml("[project]\nobligations = [\"o\"]\nextra = 1\n").is_err());
        assert!(ProjectConfig::from_toml("[project]\nobligations = []\n").is_err());
        assert!(ProjectConfig::from_toml("").is_err());
    }
}
