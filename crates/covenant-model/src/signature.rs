//! Parser for `name(p: T, ...) -> R`.
//!
//! Separators (`,` and `:`) count only at bracket depth 0. Type strings are trimmed and
//! otherwise kept as written.

use crate::model::{Param, Signature};
use crate::syntax::is_ident;

/// A parse error at a byte offset into the signature text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureError {
    pub offset: usize,
    pub message: String,
}

fn err(offset: usize, message: impl Into<String>) -> SignatureError {
    SignatureError {
        offset,
        message: message.into(),
    }
}

fn leading_ws(s: &str) -> usize {
    s.len() - s.trim_start().len()
}

/// Byte offsets of `sep` at bracket depth 0.
fn top_level_positions(s: &str, sep: char) -> Vec<usize> {
    let mut depth: usize = 0;
    let mut out = Vec::new();
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            c if c == sep && depth == 0 => out.push(i),
            _ => {}
        }
    }
    out
}

pub fn parse_signature(text: &str) -> Result<Signature, SignatureError> {
    let start = leading_ws(text);
    let Some(open) = text.find('(') else {
        return Err(err(start, "expected `name(p: T, ...) -> R`"));
    };
    let name = text[..open].trim();
    if !is_ident(name) {
        return Err(err(start, format!("`{name}` is not a valid function name")));
    }

    let mut depth: usize = 0;
    let mut close = None;
    for (i, c) in text[open..].char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(open + i);
                    break;
                }
            }
            _ => {}
        }
    }
    let Some(close) = close else {
        return Err(err(open, "unclosed `(`"));
    };

    let params = parse_params(text, open + 1, close)?;

    let rest = &text[close + 1..];
    let arrow = close + 1 + leading_ws(rest);
    let Some(after) = text[arrow..].strip_prefix("->") else {
        return Err(err(arrow, "expected `->` followed by a return type"));
    };
    let returns = after.trim();
    if returns.is_empty() {
        return Err(err(arrow + 2, "missing return type after `->`"));
    }

    Ok(Signature {
        name: name.to_string(),
        params,
        returns: returns.to_string(),
    })
}

fn parse_params(text: &str, start: usize, end: usize) -> Result<Vec<Param>, SignatureError> {
    let inner = &text[start..end];
    if inner.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut bounds = vec![0];
    for comma in top_level_positions(inner, ',') {
        bounds.push(comma + 1);
    }
    let mut params: Vec<Param> = Vec::new();
    for (k, &seg_start) in bounds.iter().enumerate() {
        let seg_end = bounds.get(k + 1).map_or(inner.len(), |next| next - 1);
        let seg = &inner[seg_start..seg_end];
        let at = start + seg_start;
        let param = parse_param(seg, at)?;
        if params.iter().any(|p| p.name == param.name) {
            return Err(err(
                at + leading_ws(seg),
                format!("parameter `{}` appears twice", param.name),
            ));
        }
        params.push(param);
    }
    Ok(params)
}

fn parse_param(seg: &str, at: usize) -> Result<Param, SignatureError> {
    let pos = at + leading_ws(seg);
    let trimmed = seg.trim();
    if trimmed.is_empty() {
        return Err(err(pos, "empty parameter"));
    }
    let Some(&colon) = top_level_positions(seg, ':').first() else {
        return Err(err(
            pos,
            format!("parameter `{trimmed}` has no type; write `name: type`"),
        ));
    };
    let name = seg[..colon].trim();
    if !is_ident(name) {
        return Err(err(
            pos,
            format!("`{name}` is not supported; only plain `name: type` parameters are"),
        ));
    }
    let ty_raw = &seg[colon + 1..];
    let ty = ty_raw.trim();
    if ty.is_empty() {
        return Err(err(
            at + colon,
            format!("parameter `{name}` has an empty type"),
        ));
    }
    if let Some(&eq) = top_level_positions(ty_raw, '=').first() {
        return Err(err(
            at + colon + 1 + eq,
            format!("parameter `{name}` has a default value; defaults are not supported"),
        ));
    }
    Ok(Param {
        name: name.to_string(),
        ty: ty.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_types() {
        let s = parse_signature("f(a: dict[str, int], b: Callable[[int], int]) -> tuple[int, str]")
            .unwrap();
        assert_eq!(s.name, "f");
        assert_eq!(s.params.len(), 2);
        assert_eq!(s.params[0].ty, "dict[str, int]");
        assert_eq!(s.params[1].ty, "Callable[[int], int]");
        assert_eq!(s.returns, "tuple[int, str]");
    }

    #[test]
    fn whitespace_and_newlines_between_tokens() {
        let s = parse_signature("f(\n  a:int,\n  b : str\n)\n  -> None").unwrap();
        assert_eq!(s.to_string(), "f(a: int, b: str) -> None");
    }

    #[test]
    fn no_params() {
        assert_eq!(parse_signature("now() -> float").unwrap().params, vec![]);
    }

    #[test]
    fn rejections() {
        // (text, expected byte offset of the error)
        let cases = [
            ("f(x) -> int", 2),
            ("f(x: int = 3) -> int", 9),
            ("f(*args: int) -> int", 2),
            ("f(x: int)", 9),
            ("f(x: int) ->", 12),
            ("f(x: int, x: str) -> int", 10),
            ("f(x: int,) -> int", 9),
            ("1f(x: int) -> int", 0),
            ("f(x: int -> int", 1),
            ("f x -> int", 0),
        ];
        for (text, offset) in cases {
            let e = parse_signature(text).expect_err(text);
            assert_eq!(e.offset, offset, "{text}: {}", e.message);
        }
    }
}
