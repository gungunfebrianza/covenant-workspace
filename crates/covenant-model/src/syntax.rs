//! Small lexical predicates shared by the parser, the config and the engine.

/// `^[A-Za-z_][A-Za-z0-9_]*$`
pub fn is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) if first == '_' || first.is_ascii_alphabetic() => {
            chars.all(|c| c == '_' || c.is_ascii_alphanumeric())
        }
        _ => false,
    }
}

/// One or more identifiers joined by `.`.
pub fn is_dotted_ident(s: &str) -> bool {
    s.split('.').all(is_ident)
}

/// `^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$`
pub fn is_obligation_id(s: &str) -> bool {
    s.split('.').all(|segment| {
        let mut chars = segment.chars();
        match chars.next() {
            Some(first) if first.is_ascii_lowercase() => {
                chars.all(|c| c == '_' || c.is_ascii_lowercase() || c.is_ascii_digit())
            }
            _ => false,
        }
    })
}

/// `^[a-z][a-z0-9_]*$`
pub fn is_language(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) if first.is_ascii_lowercase() => {
            chars.all(|c| c == '_' || c.is_ascii_lowercase() || c.is_ascii_digit())
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers() {
        assert!(is_ident("x"));
        assert!(is_ident("_x1"));
        assert!(is_ident("Counter"));
        assert!(!is_ident(""));
        assert!(!is_ident("1x"));
        assert!(!is_ident("a.b"));
        assert!(!is_ident("*args"));
        assert!(is_dotted_ident("json.JSONDecodeError"));
        assert!(!is_dotted_ident("a..b"));
        assert!(!is_dotted_ident(""));
    }

    #[test]
    fn obligation_ids() {
        assert!(is_obligation_id("sorted.insert_sorted"));
        assert!(is_obligation_id("a1"));
        assert!(!is_obligation_id("Sorted.insert"));
        assert!(!is_obligation_id("sorted."));
        assert!(!is_obligation_id("1sorted"));
        assert!(!is_obligation_id(""));
    }
}
