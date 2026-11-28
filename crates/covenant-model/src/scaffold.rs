//! The text `covenant new` writes: every block present, with TODO placeholders.

use crate::model::Target;

/// A new obligation file for `id` and `target`. The result parses without errors.
pub fn scaffold(id: &str, target: &Target) -> String {
    let name = target
        .attribute
        .rsplit('.')
        .next()
        .unwrap_or(&target.attribute);
    format!(
        r#"+++
covenant = 1
id = "{id}"
target = "{target}"
# witness = "{lang}:<module>:<attribute>"   # TODO: a reference implementation
tier = "T0"
+++

# {name}

TODO: say what `{name}` does, in prose. Prose is not part of the contract.

~~~signature
{name}(x: TODO) -> TODO
~~~

~~~requires
TODO
~~~

~~~ensures todo
TODO
~~~

~~~raises TODO todo_raises
TODO
~~~

~~~modifies
nothing
~~~

~~~generate x
TODO
~~~

~~~helpers
# TODO: imports and helper functions available to every block
~~~
"#,
        lang = target.language,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;

    #[test]
    fn scaffold_has_no_errors() {
        let target: Target = "python:pkg.mod:Thing.method".parse().unwrap();
        let parsed = parse("x.md", &scaffold("pkg.thing_method", &target));
        assert!(!parsed.has_errors(), "{:?}", parsed.diagnostics);
        let codes: Vec<&str> = parsed.diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert_eq!(codes, vec!["no-witness"]);
        assert_eq!(parsed.obligation.unwrap().signature.name, "method");
    }
}
