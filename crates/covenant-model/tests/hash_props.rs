//! Property tests for the contract hash and for signature parsing.

use proptest::prelude::*;
use proptest::sample::Index;

use covenant_model::signature::parse_signature;
use covenant_model::{Param, Signature, contract_hash, parse};

/// A generated obligation, rendered to text by [`render`]. Always lints without errors.
#[derive(Debug, Clone)]
struct Spec {
    id: String,
    module: String,
    attr: String,
    witness: Option<String>,
    /// (type) per parameter; parameter `i` is named `p{i}`.
    types: Vec<String>,
    returns: String,
    requires: Vec<String>,
    ensures: Vec<(String, String)>,
    raises: Vec<(String, String, String)>,
    modifies: Vec<usize>,
    strategies: Vec<String>,
    helpers: Vec<String>,
}

fn segment() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_]{0,6}"
}

fn expr() -> impl Strategy<Value = String> {
    "[a-z]([a-z0-9 +*<=().]{0,14}[a-z0-9)])?"
}

fn ty() -> impl Strategy<Value = String> {
    let leaf = prop_oneof![
        Just("int".to_string()),
        Just("str".to_string()),
        Just("None".to_string()),
        "[A-Z][a-z]{0,5}",
    ];
    leaf.prop_recursive(3, 16, 3, |inner| {
        prop_oneof![
            inner.clone().prop_map(|t| format!("list[{t}]")),
            (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("dict[{a}, {b}]")),
            (prop::collection::vec(inner.clone(), 0..3), inner.clone())
                .prop_map(|(args, r)| format!("Callable[[{}], {r}]", args.join(", "))),
            (inner.clone(), inner).prop_map(|(a, b)| format!("{a} | {b}")),
        ]
    })
}

fn helper() -> impl Strategy<Value = String> {
    prop::collection::vec(
        (
            prop_oneof![Just(""), Just("    ")],
            "[a-z]([a-z0-9 =()]{0,12}[a-z0-9)])?",
        ),
        1..4,
    )
    .prop_map(|lines| {
        lines
            .into_iter()
            .map(|(indent, line)| format!("{indent}{line}"))
            .collect::<Vec<_>>()
            .join("\n")
    })
}

fn spec() -> impl Strategy<Value = Spec> {
    let names = (
        prop::collection::vec(segment(), 1..4).prop_map(|s| s.join(".")),
        prop::collection::vec(segment(), 1..3).prop_map(|s| s.join(".")),
        segment(),
        prop::option::of(segment()),
    );
    let sig = prop::collection::vec((ty(), expr()), 0..4).prop_flat_map(|params| {
        let n = params.len();
        (
            Just(params),
            ty(),
            prop::collection::vec(0..n.max(1), 0..=n),
        )
    });
    let clauses = (
        prop::collection::vec(expr(), 0..3),
        prop::collection::vec(("[a-z]{0,4}", expr()), 1..4),
        prop::collection::vec(("[A-Z][A-Za-z]{0,8}", "[a-z]{0,4}", expr()), 0..3),
        prop::collection::vec(helper(), 0..3),
    );
    (names, sig, clauses).prop_map(
        |((id, module, attr, witness), (params, returns, modifies), (req, ens, rai, helpers))| {
            let n = params.len();
            let mut modifies: Vec<usize> = modifies.into_iter().filter(|&i| i < n).collect();
            modifies.sort_unstable();
            modifies.dedup();
            Spec {
                id,
                witness: witness.map(|w| format!("python:{module}:{w}")),
                module,
                attr,
                types: params.iter().map(|(t, _)| t.clone()).collect(),
                strategies: params.into_iter().map(|(_, s)| s).collect(),
                returns,
                requires: req,
                ensures: ens
                    .into_iter()
                    .enumerate()
                    .map(|(i, (suffix, e))| (format!("e{i}_{suffix}"), e))
                    .collect(),
                raises: rai
                    .into_iter()
                    .enumerate()
                    .map(|(i, (exc, suffix, e))| (exc, format!("r{i}_{suffix}"), e))
                    .collect(),
                modifies,
                helpers,
            }
        },
    )
}

/// Prose segments placed between blocks, sometimes with an illustration code block.
fn prose() -> impl Strategy<Value = Vec<String>> {
    let line = "[A-Za-z][A-Za-z ,.]{0,30}";
    let segment =
        (prop::collection::vec(line, 1..3), prop::option::of(expr())).prop_map(|(lines, code)| {
            let mut s = lines.join("\n");
            if let Some(code) = code {
                s.push_str(&format!("\n\n```python\n{code}\n```"));
            }
            s
        });
    prop::collection::vec(segment, 0..4)
}

fn render(s: &Spec, prose: &[String], pad: bool) -> String {
    let mut out = format!(
        "+++\ncovenant = 1\nid = \"{}\"\ntarget = \"python:{}:{}\"\n",
        s.id, s.module, s.attr
    );
    if let Some(w) = &s.witness {
        out.push_str(&format!("witness = \"{w}\"\n"));
    }
    out.push_str("tier = \"T1\"\n+++\n");

    let pad = if pad { "\n\n" } else { "" };
    let mut k = 0;
    let mut block = |out: &mut String, info: String, content: &str| {
        if !prose.is_empty() {
            out.push('\n');
            out.push_str(&prose[k % prose.len()]);
            out.push('\n');
        }
        let fence = if k % 2 == 0 { "~~~" } else { "```" };
        k += 1;
        out.push_str(&format!("\n{fence}{info}\n{pad}{content}\n{pad}{fence}\n"));
    };

    let params: Vec<String> = s
        .types
        .iter()
        .enumerate()
        .map(|(i, t)| format!("p{i}: {t}"))
        .collect();
    let sig = format!("{}({}) -> {}", s.attr, params.join(", "), s.returns);
    block(&mut out, "signature".into(), &sig);
    for r in &s.requires {
        block(&mut out, "requires".into(), r);
    }
    for (name, e) in &s.ensures {
        block(&mut out, format!("ensures {name}"), e);
    }
    for (exc, name, e) in &s.raises {
        block(&mut out, format!("raises {exc} {name}"), e);
    }
    let modifies = if s.modifies.is_empty() {
        "nothing".to_string()
    } else {
        s.modifies
            .iter()
            .map(|i| format!("p{i}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    block(&mut out, "modifies".into(), &modifies);
    for (i, strategy) in s.strategies.iter().enumerate() {
        block(&mut out, format!("generate p{i}"), strategy);
    }
    for h in &s.helpers {
        block(&mut out, "helpers".into(), h);
    }
    out
}

fn hash_of(text: &str) -> String {
    let parsed = parse("gen.md", text);
    let o = parsed.obligation.unwrap_or_else(|| {
        panic!(
            "generated text has errors: {:#?}\n{text}",
            parsed.diagnostics
        )
    });
    contract_hash(&o)
}

/// Replace the character at `idx` with a different, non-whitespace one.
fn change_char(s: &str, idx: &Index) -> String {
    let mut chars: Vec<char> = s.chars().collect();
    let i = idx.index(chars.len());
    chars[i] = if chars[i] == 'z' { 'y' } else { 'z' };
    chars.into_iter().collect()
}

/// Every one-character (or one-name, for `modifies`) change to a semantic part.
fn mutations(s: &Spec, idx: &Index) -> Vec<(&'static str, Spec)> {
    let mut out = Vec::new();
    let mut push = |label: &'static str, f: &dyn Fn(&mut Spec)| {
        let mut m = s.clone();
        f(&mut m);
        out.push((label, m));
    };
    push("id", &|m| m.id.push('z'));
    push("target module", &|m| m.module.push('z'));
    push("target attribute", &|m| m.attr.push('z'));
    if s.witness.is_some() {
        push("witness", &|m| m.witness.as_mut().unwrap().push('z'));
    }
    push("signature return", &|m| m.returns.push('z'));
    if !s.types.is_empty() {
        push("signature param type", &|m| {
            let i = idx.index(m.types.len());
            m.types[i].push('z');
        });
        push("generator", &|m| {
            let i = idx.index(m.strategies.len());
            m.strategies[i] = change_char(&m.strategies[i], idx);
        });
        push("modifies", &|m| {
            if m.modifies.contains(&0) {
                m.modifies.retain(|&i| i != 0);
            } else {
                m.modifies.insert(0, 0);
            }
        });
    }
    if !s.requires.is_empty() {
        push("requires", &|m| {
            let i = idx.index(m.requires.len());
            m.requires[i] = change_char(&m.requires[i], idx);
        });
    }
    push("ensures expr", &|m| {
        let i = idx.index(m.ensures.len());
        m.ensures[i].1 = change_char(&m.ensures[i].1, idx);
    });
    push("ensures name", &|m| {
        let i = idx.index(m.ensures.len());
        m.ensures[i].0.push('z');
    });
    if !s.raises.is_empty() {
        push("raises expr", &|m| {
            let i = idx.index(m.raises.len());
            m.raises[i].2 = change_char(&m.raises[i].2, idx);
        });
        push("raises name", &|m| {
            let i = idx.index(m.raises.len());
            m.raises[i].1.push('z');
        });
        push("raises exception", &|m| {
            let i = idx.index(m.raises.len());
            m.raises[i].0.push('z');
        });
    }
    if !s.helpers.is_empty() {
        push("helpers", &|m| {
            let i = idx.index(m.helpers.len());
            m.helpers[i] = change_char(&m.helpers[i], idx);
        });
    }
    out
}

proptest! {
    #[test]
    fn hash_ignores_prose(s in spec(), a in prose(), b in prose()) {
        prop_assert_eq!(hash_of(&render(&s, &a, false)), hash_of(&render(&s, &b, false)));
    }

    #[test]
    fn hash_ignores_line_endings(s in spec(), p in prose()) {
        let lf = render(&s, &p, false);
        prop_assert_eq!(hash_of(&lf), hash_of(&lf.replace('\n', "\r\n")));
    }

    #[test]
    fn hash_ignores_trailing_whitespace(
        s in spec(),
        p in prose(),
        tails in prop::collection::vec(prop_oneof![Just(""), Just(" "), Just("\t"), Just("  \t ")], 1..8),
    ) {
        let lf = render(&s, &p, false);
        let padded: String = lf
            .split('\n')
            .enumerate()
            .map(|(i, line)| format!("{line}{}", tails[i % tails.len()]))
            .collect::<Vec<_>>()
            .join("\n");
        prop_assert_eq!(hash_of(&lf), hash_of(&padded));
    }

    #[test]
    fn hash_ignores_blank_lines_around_block_content(s in spec(), p in prose()) {
        prop_assert_eq!(hash_of(&render(&s, &p, false)), hash_of(&render(&s, &p, true)));
    }

    #[test]
    fn hash_changes_on_any_semantic_edit(s in spec(), p in prose(), idx in any::<Index>()) {
        let original = hash_of(&render(&s, &p, false));
        for (label, m) in mutations(&s, &idx) {
            let changed = hash_of(&render(&m, &p, false));
            prop_assert_ne!(&original, &changed, "editing the {} did not change the hash", label);
        }
    }

    #[test]
    fn signature_round_trips(
        name in "[a-z_][a-z0-9_]{0,8}",
        params in prop::collection::vec(ty(), 0..5),
        returns in ty(),
    ) {
        let sig = Signature {
            name,
            params: params
                .into_iter()
                .enumerate()
                .map(|(i, ty)| Param { name: format!("arg{i}"), ty })
                .collect(),
            returns,
        };
        let text = sig.to_string();
        prop_assert_eq!(parse_signature(&text).unwrap(), sig);
    }
}
