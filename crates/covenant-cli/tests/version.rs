use assert_cmd::Command;
use covenant_model::PRODUCT_NAME;
use predicates::str::contains;

#[test]
fn version_prints_product_name_and_version() {
    let expected = format!("{PRODUCT_NAME} {}", env!("CARGO_PKG_VERSION"));
    Command::cargo_bin("covenant")
        .unwrap()
        .arg("--version")
        .assert()
        .success()
        .stdout(contains(expected));
}
