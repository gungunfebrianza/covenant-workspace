//! Snapshots of `covenant lint`, `show`, `init` and `new` output, text and `--json`.

use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;

const FIXTURES: [&str; 19] = [
    "valid.md",
    "front_matter.md",
    "format_version.md",
    "target.md",
    "missing_signature.md",
    "signature.md",
    "no_ensures.md",
    "missing_generator.md",
    "unknown_generator.md",
    "duplicate_name.md",
    "reserved_name.md",
    "modifies_unknown.md",
    "block_header.md",
    "empty_block.md",
    "duplicate_block.md",
    "unnamed_ensures.md",
    "unnamed_raises.md",
    "no_modifies.md",
    "no_witness.md",
];

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../covenant-model/tests/fixtures")
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A temp project whose obligations directory holds copies of `files`.
fn project(files: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("covenant.toml"),
        "[project]\nobligations = [\"obligations\"]\n",
    )
    .unwrap();
    for name in files {
        let dest = dir.path().join("obligations").join(name);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(fixtures().join(name), dest).unwrap();
    }
    dir
}

/// `$ covenant <args>`, the exit code, stdout and (if any) stderr.
fn run(root: &Path, args: &[&str]) -> String {
    let out = Command::cargo_bin("covenant")
        .unwrap()
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    let mut s = format!(
        "$ covenant {}\nexit {}\n{}",
        args.join(" "),
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    if !stderr.is_empty() {
        s.push_str(&format!("[stderr]\n{stderr}"));
    }
    s.replace(&root.display().to_string(), "<root>")
        .replace("\r\n", "\n")
}

fn lint_transcript(root: &Path) -> String {
    format!(
        "{}\n{}",
        run(root, &["lint"]),
        run(root, &["lint", "--json"])
    )
}

#[test]
fn lint_each_fixture() {
    for name in FIXTURES {
        let dir = project(&[name]);
        let snapshot = format!("lint__{}", name.trim_end_matches(".md"));
        insta::assert_snapshot!(snapshot, lint_transcript(dir.path()));
    }
}

#[test]
fn lint_duplicate_ids() {
    let dir = project(&["dup_id/a.md", "dup_id/b.md"]);
    insta::assert_snapshot!("lint__duplicate_id", lint_transcript(dir.path()));
}

#[test]
fn lint_one_id_filters_and_unknown_id_is_usage_error() {
    let dir = project(&["valid.md", "no_ensures.md"]);
    let root = dir.path();
    let out = format!(
        "{}\n{}\n{}",
        run(root, &["lint", "fixture.clamp"]),
        run(root, &["lint", "fixture.absolute"]),
        run(root, &["lint", "no.such.id", "--json"]),
    );
    insta::assert_snapshot!("lint__by_id", out);
}

#[test]
fn show_seed_example() {
    let root = repo_root();
    let out = format!(
        "{}\n{}",
        run(&root, &["show", "sorted.insert_sorted"]),
        run(&root, &["show", "sorted.insert_sorted", "--json"]),
    );
    insta::assert_snapshot!("show__insert_sorted", out);
}

#[test]
fn show_refuses_an_obligation_with_errors() {
    let dir = project(&["no_ensures.md"]);
    insta::assert_snapshot!(
        "show__with_errors",
        run(dir.path(), &["show", "fixture.absolute"])
    );
}

#[test]
fn init_then_new_then_lint() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let out = [
        run(root, &["lint"]),
        run(root, &["init", "--json"]),
        run(root, &["init"]),
        run(root, &["new", "demo.foo", "--target", "python:demo:foo"]),
        run(root, &["lint"]),
        run(
            root,
            &["new", "demo.foo", "--target", "python:demo:foo", "--json"],
        ),
        run(root, &["new", "Demo", "--target", "python:demo:foo"]),
        run(root, &["new", "demo.bar", "--target", "python:demo"]),
    ]
    .join("\n");
    insta::assert_snapshot!("init_new_lint", out);
    let scaffold = fs::read_to_string(root.join("obligations/demo/foo.md")).unwrap();
    insta::assert_snapshot!("new__scaffold", scaffold.replace("\r\n", "\n"));
    for file in ["covenant.toml", "policy.toml"] {
        assert!(root.join(file).is_file(), "{file}");
    }
    assert!(root.join(".covenant/evidence").is_dir());
}
