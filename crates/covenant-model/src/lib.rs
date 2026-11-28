//! The obligation model: types, the Markdown parser, the contract hash and structural lint.
//!
//! The format is specified in `docs/OBLIGATION_FORMAT.md`.

pub mod config;
pub mod diagnostic;
pub mod hash;
pub mod model;
pub mod normalize;
pub mod parse;
pub mod scaffold;
pub mod signature;
pub mod syntax;

pub use config::{AdapterConfig, CONFIG_FILE, ConfigError, ProjectConfig, ProjectSection};
pub use diagnostic::{Diagnostic, Severity};
pub use hash::{contract_hash, contract_projection};
pub use model::{
    Clause, CodeBlock, Frame, Generator, Generators, NamedClause, Obligation, Param, RaisesClause,
    Signature, Target, TargetError, Tier,
};
pub use parse::{IdRef, Parsed, parse};

/// Product name, shown in `--version` and help output.
pub const PRODUCT_NAME: &str = "Covenant";

/// The only obligation format version this build understands.
pub const FORMAT_VERSION: i64 = 1;
