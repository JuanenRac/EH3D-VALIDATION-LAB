// =============================================================================
// EH3D-VALIDATION-LAB - tests/flow.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The fourth step of the example of `docs/SUITE_FLOW.md`: the study of EH3D-DESIGN-EXPLORER is what the tool says, the golden file is what the reference
//! says, and the result of the gate is what the passport records.

use eh3d_validation_lab::cli::run;
use std::path::PathBuf;

fn data(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join("flow")
        .join(name)
        .to_str()
        .unwrap()
        .to_string()
}

fn call(list: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

fn expected(name: &str) -> String {
    std::fs::read_to_string(data(name)).unwrap()
}

#[test]
fn the_study_of_the_explorer_passes_the_oracle_and_the_gate() {
    let work = tempfile::tempdir().unwrap();
    let step = |args: &[&str], name: &str| -> String {
        let (code, out, err) = call(args);
        assert_eq!(code, 0, "{err}");
        assert_eq!(out, expected(name), "{name}");
        let file = work.path().join(name);
        std::fs::write(&file, out).unwrap();
        file.to_str().unwrap().to_string()
    };
    let observed = step(
        &["observed", "L3", &data("study-collected.json")],
        "observed.tsv",
    );
    let results = step(&["oracle", &data("golden.tsv"), &observed], "results.tsv");
    let baseline = step(&["baseline", &results], "baseline.json");
    step(&["gate", &baseline, &results], "gate.json");
}

#[test]
fn a_study_that_cannot_be_compared_is_refused() {
    assert_eq!(
        call(&["observed", "L9", &data("study-collected.json")]).0,
        2
    );
    let work = tempfile::tempdir().unwrap();
    let file = work.path().join("study.json");
    let path = file.to_str().unwrap().to_string();
    for bad in [
        "[]",
        "{\"candidates\": []}",
        "{\"candidates\": [{\"name\": \"a\\tb\", \"metrics\": {\"x\": {\"value\": 1}}}]}",
        "{\"candidates\": [{\"name\": \"a\"}, {\"name\": \"a\"}]}",
    ] {
        std::fs::write(&file, bad).unwrap();
        let (code, out, _) = call(&["observed", "L3", &path]);
        assert_eq!((code, out.as_str()), (2, ""), "{bad}");
    }
}
