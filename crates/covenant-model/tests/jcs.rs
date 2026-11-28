//! The chosen JCS crate against the examples in RFC 8785.
//!
//! JSON escape sequences are built from `B` (a backslash) so that the test inputs are
//! byte-for-byte the RFC text, with no escape decoded by an editor along the way.

use covenant_model::hash::canonical_contract;
use covenant_model::parse;

const B: char = '\x5c';

/// `\uXXXX` as it appears in JSON source.
fn u(hex: &str) -> String {
    format!("{B}u{hex}")
}

/// RFC 8785 §3.2.4 (sample input and canonical output).
#[test]
fn rfc8785_sample() {
    // "€$\u000F\u000aA'B"\\\\"\/"
    let string_in = format!(
        "{}${}{}A'{}{}{}{B}{B}{B}\"{B}/",
        u("20ac"),
        u("000F"),
        u("000a"),
        u("0042"),
        u("0022"),
        u("005c"),
    );
    let input = format!(
        "{{\n  \"numbers\": [333333333.33333329, 1E30, 4.50, 2e-3, 0.000000000000000000000000001],\n  \
         \"string\": \"{string_in}\",\n  \"literals\": [null, true, false]\n}}"
    );
    // "€$\u000f\nA'B\"\\\\\"/"
    let string_out = format!("\u{20ac}${}{B}nA'B{B}\"{B}{B}{B}{B}{B}\"/", u("000f"));
    let expected = format!(
        "{{\"literals\":[null,true,false],\"numbers\":[333333333.3333333,1e+30,4.5,0.002,1e-27],\
         \"string\":\"{string_out}\"}}"
    );
    assert_eq!(serde_json_canonicalizer::pipe(&input).unwrap(), expected);
}

/// RFC 8785 §3.2.3: keys sort by UTF-16 code units, not by UTF-8 bytes or code points.
#[test]
fn rfc8785_property_sorting() {
    let entries = [
        (u("20ac"), "Euro Sign"),
        (format!("{B}r"), "Carriage Return"),
        (u("fb33"), "Hebrew Letter Dalet With Dagesh"),
        ("1".to_string(), "One"),
        (
            format!("{}{}", u("d83d"), u("de00")),
            "Emoji: Grinning Face",
        ),
        (u("0080"), "Control"),
        (u("00f6"), "Latin Small Letter O With Diaeresis"),
    ];
    let body: Vec<String> = entries
        .iter()
        .map(|(k, v)| format!("\"{k}\": \"{v}\""))
        .collect();
    let input = format!("{{{}}}", body.join(", "));
    let out = serde_json_canonicalizer::pipe(&input).unwrap();
    let order = [
        "Carriage Return",
        "One",
        "Control",
        "Latin Small Letter O With Diaeresis",
        "Euro Sign",
        "Emoji: Grinning Face",
        "Hebrew Letter Dalet With Dagesh",
    ];
    let positions: Vec<usize> = order.iter().map(|v| out.find(v).unwrap()).collect();
    assert!(positions.windows(2).all(|w| w[0] < w[1]), "{out}");
    // The CR key stays escaped; the others are written as literal UTF-8.
    assert!(out.starts_with(&format!("{{\"{B}r\":")), "{out}");
}

/// The contract projection canonicalizes with sorted keys and no whitespace.
#[test]
fn contract_projection_is_canonical() {
    let text = "+++\ncovenant = 1\nid = \"a.b\"\ntarget = \"python:m:f\"\n+++\n\n\
                ~~~signature\nf() -> int\n~~~\n\n~~~ensures one\nresult == 1\n~~~\n";
    let o = parse("x.md", text).obligation.unwrap();
    let canonical = String::from_utf8(canonical_contract(&o)).unwrap();
    assert_eq!(
        canonical,
        "{\"ensures\":[{\"expr\":\"result == 1\",\"name\":\"one\"}],\"generators\":{},\
         \"helpers\":[],\"id\":\"a.b\",\"modifies\":[],\"raises\":[],\"requires\":[],\
         \"signature\":{\"name\":\"f\",\"params\":[],\"returns\":\"int\"},\
         \"target\":\"python:m:f\",\"witness\":null}"
    );
}
