//! The parsed obligation. Adapters receive exactly this, serialized as JSON.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use crate::syntax::{is_dotted_ident, is_language};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Obligation {
    /// Format version; always 1.
    pub covenant: i64,
    pub id: String,
    /// Project-relative path with `/` separators.
    pub file: String,
    pub target: Target,
    pub witness: Option<Target>,
    pub tier: Tier,
    pub signature: Signature,
    pub requires: Vec<Clause>,
    pub ensures: Vec<NamedClause>,
    pub raises: Vec<RaisesClause>,
    pub modifies: Frame,
    pub generators: Generators,
    pub helpers: Vec<CodeBlock>,
}

/// `<language>:<module path>:<attribute>`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    pub language: String,
    pub module: String,
    pub attribute: String,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct TargetError(pub String);

impl FromStr for Target {
    type Err = TargetError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split(':').collect();
        let [language, module, attribute] = parts.as_slice() else {
            return Err(TargetError(format!(
                "`{s}` must have the shape `<language>:<module path>:<attribute>`"
            )));
        };
        if !is_language(language) {
            return Err(TargetError(format!(
                "language `{language}` in `{s}` must match [a-z][a-z0-9_]*"
            )));
        }
        if !is_dotted_ident(module) {
            return Err(TargetError(format!(
                "module path `{module}` in `{s}` must be identifiers joined by `.`"
            )));
        }
        if !is_dotted_ident(attribute) {
            return Err(TargetError(format!(
                "attribute `{attribute}` in `{s}` must be identifiers joined by `.`"
            )));
        }
        Ok(Target {
            language: language.to_string(),
            module: module.to_string(),
            attribute: attribute.to_string(),
        })
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}", self.language, self.module, self.attribute)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    #[default]
    T0,
    T1,
    T2,
    T3,
}

impl FromStr for Tier {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "T0" => Ok(Tier::T0),
            "T1" => Ok(Tier::T1),
            "T2" => Ok(Tier::T2),
            "T3" => Ok(Tier::T3),
            other => Err(format!("tier `{other}` must be one of T0, T1, T2, T3")),
        }
    }
}

impl fmt::Display for Tier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Tier::T0 => "T0",
            Tier::T1 => "T1",
            Tier::T2 => "T2",
            Tier::T3 => "T3",
        };
        f.write_str(s)
    }
}

/// `name(p: T, ...) -> R`. Type strings are opaque to the core.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signature {
    pub name: String,
    pub params: Vec<Param>,
    pub returns: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Param {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: String,
}

impl fmt::Display for Signature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}(", self.name)?;
        for (i, p) in self.params.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{}: {}", p.name, p.ty)?;
        }
        write!(f, ") -> {}", self.returns)
    }
}

/// An unnamed expression (a `requires` block).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clause {
    pub expr: String,
    pub line: usize,
}

/// A named expression (an `ensures` block).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedClause {
    pub name: String,
    pub expr: String,
    pub line: usize,
}

/// A `raises <Exception> [name]` block; `expr` is the condition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RaisesClause {
    pub exception: String,
    pub name: String,
    pub expr: String,
    pub line: usize,
}

/// Parameters the call may modify. Empty means `nothing`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Frame {
    pub params: Vec<String>,
}

impl Frame {
    pub fn is_nothing(&self) -> bool {
        self.params.is_empty()
    }
}

/// One strategy expression per parameter.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Generators(pub BTreeMap<String, Generator>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Generator {
    pub strategy: String,
    pub line: usize,
}

/// Host-language code from a `helpers` block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeBlock {
    pub code: String,
    pub line: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_round_trips() {
        let t: Target = "python:examples.seed.sorted_list:Sorted.insert"
            .parse()
            .unwrap();
        assert_eq!(t.module, "examples.seed.sorted_list");
        assert_eq!(t.attribute, "Sorted.insert");
        assert_eq!(
            t.to_string(),
            "python:examples.seed.sorted_list:Sorted.insert"
        );
    }

    #[test]
    fn malformed_targets() {
        for bad in [
            "python:mod",
            "python:mod:attr:extra",
            "Python:mod:attr",
            "python::attr",
            "python:mod:",
            "python:mod-x:attr",
        ] {
            assert!(bad.parse::<Target>().is_err(), "{bad}");
        }
    }
}
