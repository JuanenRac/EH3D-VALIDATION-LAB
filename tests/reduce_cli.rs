// =============================================================================
// EH3D-VALIDATION-LAB - tests/reduce_cli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The anonymisation and the reduction of a case through the command line, the settings of the reduction, and the new commands on golden sets.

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

/// The program that answers: `anonymise` of this same tool exits 1 when a name that must not leave is still in the file, here because the keep list holds it.
const PROGRAM: &str = env!("CARGO_BIN_EXE_eh3d-validation-lab");

#[test]
fn a_case_is_cut_down_to_the_lines_that_keep_the_failure() {
    let work = tempfile::tempdir().unwrap();
    let case = put(
        work.path(),
        "case.txt",
        "alpha\nbeta\ngamma\nBOOM\ndelta\nepsilon\n",
    );
    let boom = put(work.path(), "boom.txt", "BOOM\n");
    let (code, out, err) = call(&["reduce", &case, PROGRAM, "anonymise", "{}", &boom, &boom]);
    assert_eq!((code, out.as_str()), (0, "BOOM\n"), "{err}");
}

#[test]
fn a_case_that_does_not_fail_or_a_program_that_gives_no_answer_is_an_error() {
    let work = tempfile::tempdir().unwrap();
    let case = put(work.path(), "case.txt", "alpha\nbeta\n");
    let boom = put(work.path(), "boom.txt", "BOOM\n");
    // the program says that nothing fails
    let (code, _, err) = call(&["reduce", &case, PROGRAM, "anonymise", "{}", &boom, &boom]);
    assert_eq!(code, 2);
    assert!(err.contains("does not fail"), "{err}");
    // a wrong use of the program ends with 2, which is neither answer
    let (code, out, err) = call(&["reduce", &case, PROGRAM]);
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(err.contains("code 2"), "{err}");
    let (code, _, err) = call(&["reduce", &case, "no-such-program-here"]);
    assert_eq!(code, 2);
    assert!(err.contains("cannot be run"), "{err}");
    assert_eq!(call(&["reduce", &case]).0, 2);
}

#[test]
fn the_time_limit_of_a_question_is_a_setting_within_bounds() {
    assert_eq!(Config::default().reduce_timeout_seconds, 60);
    let set = Config::parse("reduce_timeout_seconds = 5\n").unwrap();
    assert_eq!(set.reduce_timeout_seconds, 5);
    for bad in ["0", "3601", "x"] {
        assert!(Config::parse(&format!("reduce_timeout_seconds = {bad}\n")).is_err());
    }
}

#[test]
fn gate_report_and_rebuild_work_from_the_command_line() {
    let work = tempfile::tempdir().unwrap();
    let results = put(work.path(), "r.tsv", "case-one\tL1\tpass\n");
    let (code, baseline, _) = call(&["baseline", &results]);
    assert_eq!(code, 0);
    let baseline = put(work.path(), "b.json", &baseline);
    let (code, text, _) = call(&["gate-report", "--lang", "de", &baseline, &results]);
    assert_eq!(code, 0, "{text}");
    assert!(text.starts_with("# Regressionsschranke\n"), "{text}");
    let worse = put(work.path(), "w.tsv", "case-one\tL1\tfail:file-error\n");
    assert_eq!(call(&["gate-report", &baseline, &worse]).0, 1);
    assert_eq!(
        call(&["gate-report", "--lang", "xx", &baseline, &worse]).0,
        2
    );
    assert_eq!(call(&["gate-report", &baseline]).0, 2);

    let copy = work.path().join("copy");
    fs::create_dir_all(&copy).unwrap();
    fs::write(copy.join("a.txt"), b"a").unwrap();
    let (_, sums, _) = call(&["manifest", copy.to_str().unwrap()]);
    let sums = put(work.path(), "SHA256SUMS", &sums);
    let new = work.path().join("new");
    let (code, text, err) = call(&[
        "rebuild",
        &sums,
        new.to_str().unwrap(),
        copy.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{text}{err}");
    assert!(text.contains("# written 1 lost 0"), "{text}");
    fs::write(copy.join("a.txt"), b"z").unwrap();
    let again = work.path().join("again");
    let (code, text, _) = call(&[
        "rebuild",
        &sums,
        again.to_str().unwrap(),
        copy.to_str().unwrap(),
    ]);
    assert_eq!(code, 1, "{text}");
    assert!(!text.contains("a.txt") && !again.exists(), "{text}");
}
