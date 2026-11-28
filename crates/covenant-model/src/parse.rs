//! Obligation file text to [`Obligation`], with structural lint diagnostics.
//!
//! The behaviour here is specified in `docs/OBLIGATION_FORMAT.md`.

use std::collections::{BTreeMap, HashMap};

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use serde::Deserialize;
use toml::Spanned;

use crate::FORMAT_VERSION;
use crate::diagnostic::Diagnostic;
use crate::model::{
    Clause, CodeBlock, Frame, Generator, Generators, NamedClause, Obligation, RaisesClause,
    Signature, Target, Tier,
};
use crate::normalize::{normalize_block, unify_line_endings};
use crate::signature::parse_signature;
use crate::syntax::{is_dotted_ident, is_ident, is_obligation_id};

/// The reserved clause name for unexpected exceptions.
pub const RESERVED_NAME: &str = "call";

/// The obligation id as written, with its position, available even when the file has errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdRef {
    pub value: String,
    pub line: usize,
    pub column: usize,
}

/// The result of parsing one file. `obligation` is `Some` only when there are no errors.
#[derive(Debug, Clone)]
pub struct Parsed {
    pub file: String,
    pub id: Option<IdRef>,
    pub obligation: Option<Obligation>,
    pub diagnostics: Vec<Diagnostic>,
}

impl Parsed {
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_error)
    }

    /// Add a diagnostic after parsing (for project-level checks). An error drops the model.
    pub fn push(&mut self, diagnostic: Diagnostic) {
        if diagnostic.is_error() {
            self.obligation = None;
        }
        self.diagnostics.push(diagnostic);
        sort(&mut self.diagnostics);
    }
}

fn sort(diagnostics: &mut [Diagnostic]) {
    diagnostics.sort_by_key(|d| (d.line, d.column));
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrontMatter {
    covenant: Option<Spanned<i64>>,
    id: Option<Spanned<String>>,
    target: Option<Spanned<String>>,
    witness: Option<Spanned<String>>,
    tier: Option<Spanned<String>>,
}

/// Byte offsets of each line: (start, end of content, start of next line).
/// LF, CRLF and CR all end a line.
fn line_spans(text: &str) -> Vec<(usize, usize, usize)> {
    let bytes = text.as_bytes();
    let mut spans = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\n' => {
                spans.push((start, i, i + 1));
                i += 1;
                start = i;
            }
            b'\r' => {
                let next = if bytes.get(i + 1) == Some(&b'\n') {
                    i + 2
                } else {
                    i + 1
                };
                spans.push((start, i, next));
                i = next;
                start = i;
            }
            _ => i += 1,
        }
    }
    if start < bytes.len() || bytes.is_empty() {
        spans.push((start, bytes.len(), bytes.len()));
    }
    spans
}

/// Byte offset to 1-based (line, column), counting columns in characters.
struct LineIndex<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> LineIndex<'a> {
    fn new(text: &'a str) -> Self {
        let starts = line_spans(text).into_iter().map(|(s, _, _)| s).collect();
        Self { text, starts }
    }

    fn locate(&self, offset: usize) -> (usize, usize) {
        let line = self.starts.partition_point(|&s| s <= offset).max(1);
        let start = self.starts[line - 1];
        let column = self.text[start..offset.min(self.text.len())]
            .chars()
            .count()
            + 1;
        (line, column)
    }
}

/// LF line endings and no trailing spaces or tabs on any line. Line numbers, and the
/// columns of everything that is left, are unchanged.
///
/// This runs before anything else: TOML and pulldown-cmark both mishandle some line
/// endings (a lone CR) and some trailing whitespace (a tab after a closing fence).
fn clean_lines(text: &str) -> String {
    unify_line_endings(text)
        .split('\n')
        .map(|line| line.trim_end_matches([' ', '\t']))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Where the front matter sits: (TOML start, TOML end, body start).
enum Split {
    Ok(usize, usize, usize),
    NoOpening,
    Unclosed,
}

fn split_front_matter(text: &str) -> Split {
    let spans = line_spans(text);
    let is_delim = |&(s, e, _): &(usize, usize, usize)| text[s..e].trim_end() == "+++";
    match spans.first() {
        Some(first) if is_delim(first) => {}
        _ => return Split::NoOpening,
    }
    let toml_start = spans[0].2;
    match spans.iter().skip(1).find(|span| is_delim(span)) {
        Some(&(close_start, _, body_start)) => Split::Ok(toml_start, close_start, body_start),
        None => Split::Unclosed,
    }
}

struct RawBlock {
    keyword: String,
    args: Vec<String>,
    content: String,
    offset: usize,
}

const KEYWORDS: [&str; 7] = [
    "signature",
    "requires",
    "ensures",
    "raises",
    "modifies",
    "generate",
    "helpers",
];

/// Fenced blocks whose first info-string word is a Covenant keyword.
fn contract_blocks(body: &str, body_offset: usize) -> Vec<RawBlock> {
    let mut blocks = Vec::new();
    let mut current: Option<RawBlock> = None;
    for (event, range) in Parser::new_ext(body, Options::empty()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                let mut words = info.split_whitespace();
                current = match words.next() {
                    Some(keyword) if KEYWORDS.contains(&keyword) => Some(RawBlock {
                        keyword: keyword.to_string(),
                        args: words.map(str::to_string).collect(),
                        content: String::new(),
                        offset: body_offset + range.start,
                    }),
                    _ => None,
                };
            }
            Event::Text(text) => {
                if let Some(block) = current.as_mut() {
                    block.content.push_str(&text);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(block) = current.take() {
                    blocks.push(block);
                }
            }
            _ => {}
        }
    }
    blocks
}

struct Ctx<'a> {
    file: &'a str,
    diagnostics: Vec<Diagnostic>,
}

impl Ctx<'_> {
    fn error(&mut self, code: &str, at: (usize, usize), message: String) {
        self.diagnostics
            .push(Diagnostic::error(self.file, code, at, message));
    }

    fn warning(&mut self, code: &str, at: (usize, usize), message: String) {
        self.diagnostics
            .push(Diagnostic::warning(self.file, code, at, message));
    }

    fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_error)
    }
}

const FILE_START: (usize, usize) = (1, 1);

/// Parse one obligation file. `file` is the path used in diagnostics and in the model.
pub fn parse(file: &str, text: &str) -> Parsed {
    let cleaned = clean_lines(text.strip_prefix('\u{feff}').unwrap_or(text));
    let text = cleaned.as_str();
    let index = LineIndex::new(text);
    let mut ctx = Ctx {
        file,
        diagnostics: Vec::new(),
    };
    let finish = |ctx: Ctx, id: Option<IdRef>, obligation: Option<Obligation>| {
        let mut diagnostics = ctx.diagnostics;
        sort(&mut diagnostics);
        Parsed {
            file: file.to_string(),
            id,
            obligation,
            diagnostics,
        }
    };

    // Front matter.
    let (toml_start, toml_end, body_start) = match split_front_matter(text) {
        Split::Ok(a, b, c) => (a, b, c),
        Split::NoOpening => {
            ctx.error(
                "front-matter",
                FILE_START,
                "the file must start with a `+++` line that opens the TOML front matter"
                    .to_string(),
            );
            return finish(ctx, None, None);
        }
        Split::Unclosed => {
            ctx.error(
                "front-matter",
                FILE_START,
                "the front matter is not closed by a `+++` line".to_string(),
            );
            return finish(ctx, None, None);
        }
    };
    let at = |span: std::ops::Range<usize>| index.locate(toml_start + span.start);
    let fm: FrontMatter = match toml::from_str(&text[toml_start..toml_end]) {
        Ok(fm) => fm,
        Err(e) => {
            let pos = e.span().map_or(index.locate(toml_start), at);
            ctx.error(
                "front-matter",
                pos,
                format!("invalid front matter: {}", e.message()),
            );
            return finish(ctx, None, None);
        }
    };

    match &fm.covenant {
        None => ctx.error(
            "front-matter",
            FILE_START,
            "missing required field `covenant`".to_string(),
        ),
        Some(v) if *v.get_ref() != FORMAT_VERSION => {
            ctx.error(
                "format-version",
                at(v.span()),
                format!(
                    "`covenant = {}` is not supported; this build reads format version {FORMAT_VERSION}",
                    v.get_ref()
                ),
            );
            return finish(ctx, None, None);
        }
        Some(_) => {}
    }

    let id = fm.id.as_ref().map(|v| {
        let (line, column) = at(v.span());
        IdRef {
            value: v.get_ref().clone(),
            line,
            column,
        }
    });
    match &id {
        None => ctx.error(
            "front-matter",
            FILE_START,
            "missing required field `id`".to_string(),
        ),
        Some(r) if !is_obligation_id(&r.value) => ctx.error(
            "front-matter",
            (r.line, r.column),
            format!(
                "id `{}` must be dotted lowercase, like `sorted.insert_sorted`",
                r.value
            ),
        ),
        Some(_) => {}
    }

    let tier = match &fm.tier {
        None => Tier::default(),
        Some(v) => v.get_ref().parse().unwrap_or_else(|message| {
            ctx.error("front-matter", at(v.span()), message);
            Tier::default()
        }),
    };

    if fm.target.is_none() {
        ctx.error(
            "front-matter",
            FILE_START,
            "missing required field `target`".to_string(),
        );
    }
    if ctx.has_errors() {
        return finish(ctx, id, None);
    }

    let mut parse_target = |field: &str, v: &Spanned<String>| match v.get_ref().parse::<Target>() {
        Ok(t) => Some(t),
        Err(e) => {
            ctx.error("target", at(v.span()), format!("`{field}`: {e}"));
            None
        }
    };
    let target = fm.target.as_ref().and_then(|v| parse_target("target", v));
    let witness = fm.witness.as_ref().and_then(|v| parse_target("witness", v));
    if fm.witness.is_none() {
        ctx.warning(
            "no-witness",
            FILE_START,
            "no `witness`; output-mutation probes will be unavailable".to_string(),
        );
    }

    // Body.
    let blocks = contract_blocks(&text[body_start..], body_start);
    let mut signature: Option<Signature> = None;
    let mut signature_at: Option<(usize, usize)> = None;
    let mut requires = Vec::new();
    let mut ensures = Vec::new();
    let mut raises = Vec::new();
    let mut modifies: Option<(Vec<String>, (usize, usize))> = None;
    let mut generators: BTreeMap<String, Generator> = BTreeMap::new();
    let mut generator_at: HashMap<String, (usize, usize)> = HashMap::new();
    let mut helpers = Vec::new();
    let mut names: HashMap<String, usize> = HashMap::new();
    let mut ensures_seen = 0;
    let mut raises_seen = 0;

    for block in blocks {
        let pos = index.locate(block.offset);
        let line = pos.0;
        let kw = block.keyword.as_str();
        let args: Vec<&str> = block.args.iter().map(String::as_str).collect();
        match kw {
            "ensures" => ensures_seen += 1,
            "raises" => raises_seen += 1,
            _ => {}
        }

        if let Some(message) = header_problem(kw, &args) {
            ctx.error("block-header", pos, message);
            continue;
        }
        let normalized = normalize_block(&block.content);
        if normalized.text.is_empty() {
            ctx.error("empty-block", pos, format!("the `{kw}` block is empty"));
            continue;
        }
        let content = normalized.text;

        let mut claim_name = |ctx: &mut Ctx, name: &str, explicit: bool| {
            if explicit && name == RESERVED_NAME {
                ctx.error(
                    "reserved-name",
                    pos,
                    format!(
                        "the clause name `{RESERVED_NAME}` is reserved for unexpected exceptions"
                    ),
                );
            }
            if let Some(first) = names.get(name) {
                ctx.error(
                    "duplicate-name",
                    pos,
                    format!("clause name `{name}` is already used on line {first}"),
                );
            } else {
                names.insert(name.to_string(), line);
            }
        };

        match kw {
            "signature" => {
                if let Some(first) = signature_at {
                    ctx.error(
                        "duplicate-block",
                        pos,
                        format!(
                            "a second `signature` block; the first is on line {}",
                            first.0
                        ),
                    );
                    continue;
                }
                signature_at = Some(pos);
                match parse_signature(&content) {
                    Ok(s) => signature = Some(s),
                    Err(e) => {
                        let inner = LineIndex::new(&content).locate(e.offset);
                        let file_pos = (line + 1 + normalized.leading_lines + inner.0 - 1, inner.1);
                        ctx.error("signature", file_pos, e.message);
                    }
                }
            }
            "requires" => requires.push(Clause {
                expr: content,
                line,
            }),
            "ensures" => {
                let name = match args.first() {
                    Some(name) => {
                        claim_name(&mut ctx, name, true);
                        name.to_string()
                    }
                    None => {
                        let name = format!("ensures_{ensures_seen}");
                        ctx.warning(
                            "unnamed-ensures",
                            pos,
                            format!("this `ensures` block has no name; it is called `{name}`"),
                        );
                        claim_name(&mut ctx, &name, false);
                        name
                    }
                };
                ensures.push(NamedClause {
                    name,
                    expr: content,
                    line,
                });
            }
            "raises" => {
                let name = match args.get(1) {
                    Some(name) => {
                        claim_name(&mut ctx, name, true);
                        name.to_string()
                    }
                    None => {
                        let name = format!("raises_{raises_seen}");
                        ctx.warning(
                            "unnamed-raises",
                            pos,
                            format!("this `raises` block has no name; it is called `{name}`"),
                        );
                        claim_name(&mut ctx, &name, false);
                        name
                    }
                };
                raises.push(RaisesClause {
                    exception: args[0].to_string(),
                    name,
                    expr: content,
                    line,
                });
            }
            "modifies" => {
                if let Some((_, first)) = &modifies {
                    ctx.error(
                        "duplicate-block",
                        pos,
                        format!(
                            "a second `modifies` block; the first is on line {}",
                            first.0
                        ),
                    );
                    continue;
                }
                let names = if content.trim() == "nothing" {
                    Vec::new()
                } else {
                    let mut out: Vec<String> = Vec::new();
                    for name in content.split(',').map(str::trim) {
                        if !out.iter().any(|n| n == name) {
                            out.push(name.to_string());
                        }
                    }
                    out
                };
                modifies = Some((names, pos));
            }
            "generate" => {
                let param = args[0];
                if let Some(first) = generator_at.get(param) {
                    ctx.error(
                        "duplicate-block",
                        pos,
                        format!(
                            "a second `generate {param}` block; the first is on line {}",
                            first.0
                        ),
                    );
                    continue;
                }
                generator_at.insert(param.to_string(), pos);
                generators.insert(
                    param.to_string(),
                    Generator {
                        strategy: content,
                        line,
                    },
                );
            }
            "helpers" => helpers.push(CodeBlock {
                code: content,
                line,
            }),
            _ => unreachable!("keyword list and match arms agree"),
        }
    }

    if signature_at.is_none() {
        ctx.error(
            "missing-signature",
            FILE_START,
            "no `signature` block".to_string(),
        );
    }
    if ensures_seen == 0 {
        ctx.error("no-ensures", FILE_START, "no `ensures` block".to_string());
    }
    if modifies.is_none() {
        ctx.warning(
            "no-modifies",
            FILE_START,
            "no `modifies` block; treated as `modifies nothing`".to_string(),
        );
    }

    if let (Some(sig), Some(sig_pos)) = (&signature, signature_at) {
        let is_param = |name: &str| sig.params.iter().any(|p| p.name == name);
        for p in &sig.params {
            if !generators.contains_key(&p.name) {
                ctx.error(
                    "missing-generator",
                    sig_pos,
                    format!("parameter `{}` has no `generate` block", p.name),
                );
            }
        }
        let mut unknown: Vec<(&String, &(usize, usize))> = generator_at
            .iter()
            .filter(|(param, _)| !is_param(param))
            .collect();
        unknown.sort_by_key(|(_, pos)| **pos);
        for (param, pos) in unknown {
            ctx.error(
                "unknown-generator",
                *pos,
                format!("`generate {param}` names a parameter that is not in the signature"),
            );
        }
        if let Some((names, pos)) = &modifies {
            for name in names {
                if !is_param(name) {
                    let message = if name == "nothing" {
                        "`nothing` cannot be combined with parameter names".to_string()
                    } else {
                        format!("`modifies` names `{name}`, which is not a parameter")
                    };
                    ctx.error("modifies-unknown", *pos, message);
                }
            }
        }
    }

    if ctx.has_errors() {
        return finish(ctx, id, None);
    }
    let (Some(id_ref), Some(target), Some(signature)) = (&id, target, signature) else {
        unreachable!("no errors implies id, target and signature are present");
    };
    let obligation = Obligation {
        covenant: FORMAT_VERSION,
        id: id_ref.value.clone(),
        file: file.to_string(),
        target,
        witness,
        tier,
        signature,
        requires,
        ensures,
        raises,
        modifies: Frame {
            params: modifies.map(|(names, _)| names).unwrap_or_default(),
        },
        generators: Generators(generators),
        helpers,
    };
    finish(ctx, id, Some(obligation))
}

/// Check a block's arguments against its keyword. `None` means the header is fine.
fn header_problem(keyword: &str, args: &[&str]) -> Option<String> {
    match (keyword, args) {
        ("signature" | "requires" | "modifies" | "helpers", []) => None,
        ("signature" | "requires" | "modifies" | "helpers", _) => {
            Some(format!("`{keyword}` takes no arguments"))
        }
        ("ensures", []) => None,
        ("ensures", [name]) if is_ident(name) => None,
        ("ensures", [name]) => Some(format!("clause name `{name}` is not an identifier")),
        ("ensures", _) => Some("`ensures` takes at most one argument: a name".to_string()),
        ("raises", [exception] | [exception, _]) if !is_dotted_ident(exception) => Some(format!(
            "exception `{exception}` must be identifiers joined by `.`"
        )),
        ("raises", [_]) => None,
        ("raises", [_, name]) if is_ident(name) => None,
        ("raises", [_, name]) => Some(format!("clause name `{name}` is not an identifier")),
        ("raises", _) => Some("`raises` takes an exception and an optional name".to_string()),
        ("generate", [param]) if is_ident(param) => None,
        ("generate", [param]) => Some(format!("parameter `{param}` is not an identifier")),
        ("generate", _) => {
            Some("`generate` takes exactly one argument: a parameter name".to_string())
        }
        _ => Some(format!("unknown block keyword `{keyword}`")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_index_handles_all_line_endings() {
        let text = "a\r\nbb\rc\nd";
        let index = LineIndex::new(text);
        assert_eq!(index.locate(0), (1, 1));
        assert_eq!(index.locate(3), (2, 1));
        assert_eq!(index.locate(4), (2, 2));
        assert_eq!(index.locate(6), (3, 1));
        assert_eq!(index.locate(8), (4, 1));
    }

    #[test]
    fn headers() {
        assert!(header_problem("ensures", &["ok"]).is_none());
        assert!(header_problem("ensures", &["a", "b"]).is_some());
        assert!(header_problem("raises", &[]).is_some());
        assert!(header_problem("raises", &["json.JSONDecodeError", "bad_json"]).is_none());
        assert!(header_problem("generate", &[]).is_some());
        assert!(header_problem("helpers", &["x"]).is_some());
    }
}
