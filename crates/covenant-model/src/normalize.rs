//! Block normalization: LF line endings, no trailing whitespace, no leading or trailing
//! blank lines. Leading indentation is kept.

/// A normalized block, plus how many leading lines were dropped (for error positions).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Normalized {
    pub text: String,
    pub leading_lines: usize,
}

/// Convert CRLF and CR to LF.
pub fn unify_line_endings(raw: &str) -> String {
    raw.replace("\r\n", "\n").replace('\r', "\n")
}

/// Normalize the content of one contract block.
pub fn normalize_block(raw: &str) -> Normalized {
    let unified = unify_line_endings(raw);
    let lines: Vec<&str> = unified
        .split('\n')
        .map(|line| line.trim_end_matches([' ', '\t']))
        .collect();
    let Some(first) = lines.iter().position(|line| !line.is_empty()) else {
        return Normalized {
            text: String::new(),
            leading_lines: 0,
        };
    };
    let last = lines
        .iter()
        .rposition(|line| !line.is_empty())
        .unwrap_or(first);
    Normalized {
        text: lines[first..=last].join("\n"),
        leading_lines: first,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_blank_lines_and_trailing_whitespace() {
        let n = normalize_block("\r\n\n  a = 1  \r\n\tb\t\n\n");
        assert_eq!(n.text, "  a = 1\n\tb");
        assert_eq!(n.leading_lines, 2);
    }

    #[test]
    fn empty_block() {
        assert_eq!(normalize_block(" \n\t\n").text, "");
    }

    #[test]
    fn lone_cr() {
        assert_eq!(normalize_block("a\rb\r").text, "a\nb");
    }
}
