//! Parser and lint tests over the fixtures in `tests/fixtures/`.

use std::fs;
use std::path::Path;

use covenant_model::{Diagnostic, Parsed, Severity, Tier, contract_hash, parse};

fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn parse_fixture(name: &str) -> Parsed {
    parse(name, &fixture(name))
}

fn codes(p: &Parsed) -> Vec<&str> {
    p.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

/// Each lint fixture produces exactly one diagnostic, of the expected code and position.
/// `column: None` means the column comes from the TOML parser and is not pinned here.
#[test]
fn each_fixture_yields_exactly_its_code() {
    let cases: [(&str, &str, Severity, usize, Option<usize>); 17] = [
        ("front_matter.md", "front-matter", Severity::Error, 3, None),
        (
            "format_version.md",
            "format-version",
            Severity::Error,
            2,
            Some(12),
        ),
        ("target.md", "target", Severity::Error, 4, Some(10)),
        (
            "missing_signature.md",
            "missing-signature",
            Severity::Error,
            1,
            Some(1),
        ),
        ("signature.md", "signature", Severity::Error, 9, Some(10)),
        ("no_ensures.md", "no-ensures", Severity::Error, 1, Some(1)),
        (
            "missing_generator.md",
            "missing-generator",
            Severity::Error,
            8,
            Some(1),
        ),
        (
            "unknown_generator.md",
            "unknown-generator",
            Severity::Error,
            24,
            Some(1),
        ),
        (
            "duplicate_name.md",
            "duplicate-name",
            Severity::Error,
            16,
            Some(1),
        ),
        (
            "reserved_name.md",
            "reserved-name",
            Severity::Error,
            16,
            Some(1),
        ),
        (
            "modifies_unknown.md",
            "modifies-unknown",
            Severity::Error,
            16,
            Some(1),
        ),
        (
            "block_header.md",
            "block-header",
            Severity::Error,
            12,
            Some(1),
        ),
        (
            "empty_block.md",
            "empty-block",
            Severity::Error,
            12,
            Some(1),
        ),
        (
            "duplicate_block.md",
            "duplicate-block",
            Severity::Error,
            24,
            Some(1),
        ),
        (
            "unnamed_ensures.md",
            "unnamed-ensures",
            Severity::Warning,
            12,
            Some(1),
        ),
        (
            "unnamed_raises.md",
            "unnamed-raises",
            Severity::Warning,
            24,
            Some(1),
        ),
        (
            "no_modifies.md",
            "no-modifies",
            Severity::Warning,
            1,
            Some(1),
        ),
    ];
    for (name, code, severity, line, column) in cases {
        let p = parse_fixture(name);
        let [d]: [Diagnostic; 1] = p
            .diagnostics
            .clone()
            .try_into()
            .unwrap_or_else(|v| panic!("{name}: expected one diagnostic, got {v:#?}"));
        assert_eq!(d.code, code, "{name}");
        assert_eq!(d.severity, severity, "{name}");
        assert_eq!(d.line, line, "{name}: {d}");
        if let Some(column) = column {
            assert_eq!(d.column, column, "{name}: {d}");
        }
        assert_eq!(d.file, name);
        assert_eq!(
            p.obligation.is_some(),
            severity == Severity::Warning,
            "{name}"
        );
    }
}

#[test]
fn no_witness_warning() {
    let p = parse_fixture("no_witness.md");
    assert_eq!(codes(&p), vec!["no-witness"]);
    assert_eq!((p.diagnostics[0].line, p.diagnostics[0].column), (1, 1));
    assert!(p.obligation.unwrap().witness.is_none());
}

#[test]
fn valid_fixture_model() {
    let p = parse_fixture("valid.md");
    assert!(p.diagnostics.is_empty(), "{:#?}", p.diagnostics);
    let o = p.obligation.unwrap();
    assert_eq!(o.id, "fixture.clamp");
    assert_eq!(o.tier, Tier::T2);
    assert_eq!(o.target.to_string(), "python:fixtures.math:clamp");
    assert_eq!(
        o.signature.to_string(),
        "clamp(v: int, lo: int, hi: int) -> int"
    );
    assert_eq!(o.requires.len(), 1);
    assert_eq!(o.requires[0].expr, "lo <= hi");
    let ensures: Vec<&str> = o.ensures.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(ensures, vec!["in_range", "identity_inside"]);
    assert_eq!(o.raises.len(), 1);
    assert_eq!(o.raises[0].exception, "TypeError");
    assert_eq!(o.raises[0].name, "wrong_type");
    assert!(o.modifies.is_nothing());
    let gens: Vec<&str> = o.generators.0.keys().map(String::as_str).collect();
    assert_eq!(gens, vec!["hi", "lo", "v"]);
    assert_eq!(
        o.helpers[0].code,
        "import math\n\ndef between(a, b, c):\n    return a <= b <= c"
    );
    // The illustration block, the indented block and the prose are not in the model.
    let json = serde_json::to_string(&o).unwrap();
    assert!(!json.contains("illustration"));
    assert!(!json.contains("indented code"));
}

#[test]
fn line_numbers_point_at_fences() {
    let o = parse_fixture("valid.md").obligation.unwrap();
    assert_eq!(o.requires[0].line, 24);
    assert_eq!(o.ensures[0].line, 28);
    assert_eq!(o.generators.0["v"].line, 44);
}

#[test]
fn crlf_and_cr_parse_to_the_same_model() {
    let lf = fixture("valid.md").replace("\r\n", "\n");
    let a = parse("x.md", &lf).obligation.unwrap();
    let b = parse("x.md", &lf.replace('\n', "\r\n")).obligation.unwrap();
    let c = parse("x.md", &lf.replace('\n', "\r")).obligation.unwrap();
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert_eq!(contract_hash(&a), contract_hash(&b));
}

#[test]
fn bom_is_ignored() {
    let text = format!("\u{feff}{}", fixture("valid.md"));
    assert!(parse("x.md", &text).obligation.is_some());
}

fn base() -> String {
    fixture("valid.md").replace("\r\n", "\n")
}

fn only(text: &str) -> (String, usize, usize) {
    let p = parse("x.md", text);
    let [d]: [Diagnostic; 1] = p
        .diagnostics
        .try_into()
        .unwrap_or_else(|v| panic!("expected one diagnostic, got {v:#?}"));
    (d.code, d.line, d.column)
}

#[test]
fn front_matter_problems() {
    let b = base();
    assert_eq!(only("# no front matter\n").0, "front-matter");
    assert_eq!(only("+++\ncovenant = 1\n").0, "front-matter");
    assert_eq!(
        only(&b.replace("tier = \"T2\"", "tier = \"T9\"")),
        ("front-matter".into(), 6, 8)
    );
    assert_eq!(
        only(&b.replace("tier = \"T2\"", "colour = \"red\"")).0,
        "front-matter"
    );
    assert_eq!(
        only(&b.replace("id = \"fixture.clamp\"", "id = \"Fixture.Clamp\"")),
        ("front-matter".into(), 3, 6)
    );
    assert_eq!(
        only(&b.replace("id = \"fixture.clamp\"\n", "")).0,
        "front-matter"
    );
    assert_eq!(only(&b.replace("covenant = 1\n", "")).0, "front-matter");
    assert_eq!(
        only(&b.replace(
            "witness = \"python:fixtures.reference:clamp\"",
            "witness = \"python::clamp\""
        )),
        ("target".into(), 5, 11)
    );
}

#[test]
fn delimiters_tolerate_trailing_whitespace() {
    let b = base().replacen("+++\n", "+++  \n", 2);
    assert!(parse("x.md", &b).obligation.is_some());
}

#[test]
fn unnamed_blocks_are_numbered_among_all_blocks_of_their_kind() {
    let b = base().replace("```ensures in_range", "```ensures");
    let p = parse("x.md", &b);
    assert_eq!(codes(&p), vec!["unnamed-ensures"]);
    let o = p.obligation.unwrap();
    assert_eq!(o.ensures[0].name, "ensures_1");

    let b = base().replace("~~~ensures identity_inside", "~~~ensures");
    let o = parse("x.md", &b).obligation.unwrap();
    assert_eq!(o.ensures[1].name, "ensures_2");

    let b = base().replace("~~~raises TypeError wrong_type", "~~~raises TypeError");
    let o = parse("x.md", &b).obligation.unwrap();
    assert_eq!(o.raises[0].name, "raises_1");
}

#[test]
fn generated_name_can_collide_with_explicit_name() {
    let b = base()
        .replace("```ensures in_range", "```ensures ensures_2")
        .replace("~~~ensures identity_inside", "~~~ensures");
    let p = parse("x.md", &b);
    assert_eq!(codes(&p), vec!["unnamed-ensures", "duplicate-name"]);
}

#[test]
fn ensures_and_raises_share_one_namespace() {
    let b = base().replace("wrong_type", "in_range");
    assert_eq!(only(&b).0, "duplicate-name");
}

#[test]
fn raises_named_call_is_reserved() {
    let b = base().replace("wrong_type", "call");
    assert_eq!(only(&b).0, "reserved-name");
}

#[test]
fn keyword_must_be_the_first_word() {
    let b = base().replace("```python", "```python ensures");
    assert!(parse("x.md", &b).diagnostics.is_empty());
}

#[test]
fn modifies_variants() {
    let b = base();
    // Names may span lines; duplicates are dropped, first occurrence kept.
    let o = parse(
        "x.md",
        &b.replace("~~~modifies\nnothing", "~~~modifies\nv, lo,\n  v"),
    )
    .obligation
    .unwrap();
    assert_eq!(o.modifies.params, vec!["v", "lo"]);
    // An empty name between commas is not a parameter.
    assert_eq!(
        only(&b.replace("~~~modifies\nnothing", "~~~modifies\nv,,lo")).0,
        "modifies-unknown"
    );
    assert_eq!(
        only(&b.replace("~~~modifies\nnothing", "~~~modifies\nnothing, v")).0,
        "modifies-unknown"
    );
}

#[test]
fn signature_error_position_skips_leading_blank_lines() {
    let b = base().replace(
        "```signature\nclamp(v: int, lo: int, hi: int) -> int",
        "```signature\n\n\nclamp(v: int, lo, hi: int) -> int",
    );
    // Fence on line 20, two blank lines, the signature on line 23; ` lo` starts at column 15.
    assert_eq!(only(&b), ("signature".into(), 23, 15));
}

#[test]
fn unclosed_fence_runs_to_end_of_file() {
    let b = format!("{}\n~~~requires\nv > 0\n", base());
    // The unclosed block is still a contract block; it adds a second requires.
    let o = parse("x.md", &b).obligation.unwrap();
    assert_eq!(o.requires.len(), 2);
    assert_eq!(o.requires[1].expr, "v > 0");
}
