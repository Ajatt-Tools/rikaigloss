use std::{fs::File, io::Read, path::Path};

use rikaigloss::formats::rikaitan::TagBank;

fn test_model(ipath: &Path) {
    let mut file = File::open(ipath).expect("Failed to open file");
    let mut buf = String::new();
    file.read_to_string(&mut buf).expect("Failed to read file");
    // Read as serde_json::Value to check that the json is not malformed
    let _: serde_json::Value = serde_json::from_str(&buf).expect("Failed to parse JSON");
    // Then serialize
    let _: TagBank = serde_json::from_str(&buf).unwrap();
}

#[test]
fn model_from_rikaitan_repo1() {
    test_model(Path::new(
        "tests/fixtures/models/rikaitan/tag_bank/tag_bank_1.json",
    ));
}

#[test]
fn model_from_rikaitan_repo2() {
    test_model(Path::new(
        "tests/fixtures/models/rikaitan/tag_bank/tag_bank_2.json",
    ));
}

#[test]
fn model_from_rikaitan_repo3() {
    test_model(Path::new(
        "tests/fixtures/models/rikaitan/tag_bank/tag_bank_3.json",
    ));
}
