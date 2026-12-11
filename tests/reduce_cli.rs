// =============================================================================
// EH3D-VALIDATION-LAB - tests/reduce_cli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The anonymisation of a case through the command line, and the settings of the reduction.

use eh3d_validation_lab::cli::run;
use eh3d_validation_lab::config::Config;
use std::fs;
use std::path::Path;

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

fn put(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_string()
}

const CASE: &str = "(board ACME_Phone (layer TOP) (net CLOCK_9 (pin U1 3)))\n";

#[test]
fn the_case_is_printed_with_its_words_and_numbers_replaced_and_its_keywords_kept() {
    let work = tempfile::tempdir().unwrap();
    let case = put(work.path(), "case.txt", CASE);
    let keep = put(
        work.path(),
        "keep.txt",
        "# the words of the format\nboard\nlayer\nnet\npin\n",
    );
    let (code, text, _) = call(&["anonymise", &case, &keep]);
    assert_eq!(code, 0, "{text}");
    assert_eq!(
        text,
        "(board w0001 (layer w0002) (net w0003 (pin w0004 1000)))\n"
    );
    for secret in ["ACME", "Phone", "TOP", "CLOCK", "U1"] {
        assert!(!text.contains(secret), "{secret}");
    }
}

#[test]
fn without_a_keep_list_everything_is_replaced() {
    let work = tempfile::tempdir().unwrap();
    let case = put(work.path(), "case.txt", "alpha 1 beta 2\n");
    let (code, text, _) = call(&["anonymise", &case]);
    assert_eq!(code, 0);
    assert_eq!(text, "w0001 1000 w0002 1001\n");
}

#[test]
fn a_name_that_must_not_leave_and_is_kept_by_mistake_stops_the_output() {
    let work = tempfile::tempdir().unwrap();
    let case = put(work.path(), "case.txt", CASE);
    // ACME_Phone is kept by mistake, so it would leave
    let keep = put(work.path(), "keep.txt", "board\nACME_Phone\n");
    let names = put(work.path(), "names.txt", "acme\n");
    let (code, text, _) = call(&["anonymise", &case, &keep, &names]);
    assert_eq!(code, 1);
    assert!(text.starts_with("# refused"), "{text}");
    assert!(!text.contains("ACME") && !text.contains("board"), "{text}");
    // without the slip the same names pass
    let keep = put(work.path(), "keep2.txt", "board\n");
    let (code, text, _) = call(&["anonymise", &case, &keep, &names]);
    assert_eq!(code, 0, "{text}");
}

#[test]
fn numbers_stay_when_the_settings_say_so() {
    let work = tempfile::tempdir().unwrap();
    let case = put(work.path(), "case.txt", "x 12 y\n");
    let cfg = put(work.path(), "lab.cfg", "anonymise_numbers = false\n");
    let (code, text, _) = call(&["--config", &cfg, "anonymise", &case]);
    assert_eq!(code, 0);
    assert_eq!(text, "w0001 12 w0002\n");
}

#[test]
fn bad_arguments_and_bad_files_exit_2() {
    let work = tempfile::tempdir().unwrap();
    let case = put(work.path(), "case.txt", CASE);
    assert_eq!(call(&["anonymise"]).0, 2);
    assert_eq!(call(&["anonymise", "no-such-file"]).0, 2);
    assert_eq!(call(&["anonymise", &case, "no-such-keep"]).0, 2);
    assert_eq!(call(&["anonymise", &case, &case, &case, &case]).0, 2);
    let not_text = work.path().join("n.bin");
    fs::write(&not_text, [0xff, 0xfe, 0xfd]).unwrap();
    assert_eq!(call(&["anonymise", not_text.to_str().unwrap()]).0, 2);
    let small = put(work.path(), "small.cfg", "max_results_bytes = 5\n");
    assert_eq!(call(&["--config", &small, "anonymise", &case]).0, 2);
}

#[test]
fn the_settings_of_the_reduction_are_read_and_bounded() {
    let defaults = Config::default();
    assert_eq!(defaults.reduce_max_tests, 10_000);
    assert!(defaults.anonymise_numbers);
    let c = Config::parse("reduce_max_tests = 7\nanonymise_numbers = false\n").unwrap();
    assert_eq!(c.reduce_max_tests, 7);
    assert!(!c.anonymise_numbers);
    for bad in [
        "reduce_max_tests = 0\n",
        "reduce_max_tests = -1\n",
        "reduce_max_tests = many\n",
        "anonymise_numbers = yes\n",
        "anonymise_numbers = 1\n",
    ] {
        assert!(Config::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_example_settings_file_holds_the_defaults_of_the_reduction() {
    let text = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/config/lab.cfg"));
    let c = Config::parse(text).unwrap();
    assert_eq!(c, Config::default());
}
