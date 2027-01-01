// =============================================================================
// EH3D-VALIDATION-LAB - src/cli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command line. It is a thin layer: parsing the arguments and printing; the checks live in the other modules.
//!
//! Exit codes: 0 everything is as expected, 1 a check failed (a copy differs, the gate dropped), 2 the input or the arguments are unusable.

use crate::classify::parse_results;
use crate::classify::Level;
use crate::command;
use crate::config::Config;
use crate::corpus;
use crate::error::LabError;
use crate::gate::{evaluate, Baseline, GateReport};
use crate::gate_report;
use crate::hash::opaque_id;
use crate::manifest::{Manifest, MANIFEST_NAME};
use crate::oracle;
use crate::rebuild::rebuild;
use crate::reduce;
use crate::verify::{verify_copies, EntryStatus};
use eh3d_cli_kit::out::CheckedOut;
use eh3d_cli_kit::text::one_line;
use eh3d_i18n::Lang;
use std::io::Write;
use std::path::{Path, PathBuf};

const USAGE: &str = "\
eh3d-validation-lab [--config FILE] <command>

  manifest <dir>                          print the SHA256SUMS of a golden set
  verify [--show-paths] <manifest> <copy-dir>...
                                          check redundant copies against a manifest
  baseline <results.tsv>                  print the baseline of a run
  gate <baseline.json> <results.tsv>      compare a run with a baseline
  gate-report [--lang CODE] <baseline.json> <results.tsv>
                                          the same comparison as a document (--lang: en, es, de, fr, it, ja, zh or pt; English when it is not given)
  corpus-inventory <dir>                  count the design files of a folder by level and by family and version
  observed <level> <study.json>           the figures of a study of the design explorer as an observed file for `oracle`, at one level (L0 to L5)
  oracle <golden.tsv> <observed.tsv>      compare what the tool says with the golden file; prints a results file for `baseline` and `gate`
  corpus-copy <dir> <target>              make a checked working copy of the design files, with a SHA256SUMS
  rebuild <manifest> <new-dir> <copy-dir>...
                                          make a new clean copy from the intact files of damaged copies; the new folder must not exist, and nothing is
                                          written (exit 1) when a file has no intact copy
  reduce <case> <program> [<args>...]     cut the lines of a failing case down to the ones that keep the failure, asking the program: exit 1 it still
                                          fails, 0 it does not; {} stands for the file of the case (else it is the last argument). Only that program runs.
  anonymise <input> [<keep-words> [<names>]]
                                          print the text with every word and number replaced by a neutral one, except the words of the keep list
                                          (one per line, the words that make up the format); with a list of names that must not leave, it
                                          prints nothing and exits 1 when one of them is still in the result

Reports show only hashes, levels, classes and counts unless --show-paths is given.
";

/// Reads an input file by the rule of the suite (`eh3d-cli-kit`): only a regular file, never more than the limit, UTF-8.
fn read_text(path: &Path, limit: u64) -> Result<String, LabError> {
    eh3d_cli_kit::text::read_text(path, limit).map_err(|error| {
        let io = |kind, message: &str| LabError::Io {
            path: path.to_path_buf(),
            source: std::io::Error::new(kind, message.to_string()),
        };
        match error.code {
            eh3d_safepath::SafeCode::TooLarge => LabError::TooLarge { what: "input file" },
            eh3d_safepath::SafeCode::NotRegularFile => {
                io(std::io::ErrorKind::InvalidInput, "it is not a regular file")
            }
            eh3d_safepath::SafeCode::NotUtf8 => io(
                std::io::ErrorKind::InvalidData,
                "stream did not contain valid UTF-8",
            ),
            _ => LabError::Io {
                path: path.to_path_buf(),
                source: std::io::Error::other(error.detail),
            },
        }
    })
}

/// Run the command line with the given arguments (without the program name). Returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut checked = CheckedOut::new(out);
    let code = run_unchecked(args, &mut checked, err);
    match checked.finish() {
        Ok(()) => code,
        Err(error) => {
            let _ = writeln!(err, "error: the result could not be written: {error}");
            2
        }
    }
}

/// The command line itself; what it prints goes through [`CheckedOut`].
fn run_unchecked(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        let _ = out.write_all(USAGE.as_bytes());
        return 0;
    }
    match dispatch(args, out) {
        Ok(code) => code,
        Err(Failure::Usage) => {
            let _ = err.write_all(USAGE.as_bytes());
            2
        }
        Err(Failure::Lab(error)) => {
            let _ = writeln!(err, "error: {}", one_line(&error.to_string()));
            2
        }
    }
}

enum Failure {
    Usage,
    Lab(LabError),
}

impl From<LabError> for Failure {
    fn from(error: LabError) -> Failure {
        Failure::Lab(error)
    }
}

fn dispatch(args: &[String], out: &mut dyn Write) -> Result<i32, Failure> {
    let mut args = args.to_vec();
    let mut config = Config::default();
    if args.first().map(String::as_str) == Some("--config") {
        if args.len() < 3 {
            return Err(Failure::Usage);
        }
        let path = PathBuf::from(&args[1]);
        config = Config::parse(&read_text(&path, 1024 * 1024)?)?;
        args.drain(..2);
    }
    let (command, rest) = args.split_first().ok_or(Failure::Usage)?;
    match (command.as_str(), rest) {
        ("manifest", [dir]) => {
            let manifest = Manifest::from_dir(Path::new(dir), &config)?;
            let _ = out.write_all(manifest.render().as_bytes());
            Ok(0)
        }
        ("verify", rest) => verify_command(rest, &config, out),
        ("corpus-inventory", [dir]) => {
            let inventory = corpus::inventory(Path::new(dir), &config)?;
            let _ = writeln!(out, "{}", inventory.to_json()?);
            Ok(0)
        }
        ("corpus-copy", [dir, target]) => {
            let report = corpus::copy(Path::new(dir), Path::new(target), &config)?;
            let value = serde_json::json!({
                "copied": report.copied, "bytes": report.bytes, "skipped_path": report.skipped_path,
                "skipped_duplicate": report.skipped_duplicate, "skipped_unsupported": report.skipped_unsupported,
                "manifest_sha256": report.manifest_sha256, "set_digest": report.set_digest,
            });
            let _ = writeln!(out, "{value:#}");
            Ok(0)
        }
        ("anonymise", [input, extra @ ..]) if extra.len() <= 2 => {
            let text = read_text(Path::new(input), config.max_results_bytes)?;
            let keep = match extra.first() {
                Some(path) => {
                    reduce::word_list(&read_text(Path::new(path), config.max_results_bytes)?)
                }
                None => Default::default(),
            };
            let names: Vec<String> = match extra.get(1) {
                Some(path) => {
                    reduce::word_list(&read_text(Path::new(path), config.max_results_bytes)?)
                        .into_iter()
                        .collect()
                }
                None => Vec::new(),
            };
            let result = reduce::anonymise(&text, &keep, &config);
            let left = reduce::remaining(&result.text, &names);
            if !left.is_empty() {
                let _ = writeln!(
                    out,
                    "# refused: {} of the names that must not leave are still in the text (they are in the keep list or are part of a kept word)",
                    left.len()
                );
                return Ok(1);
            }
            let _ = write!(out, "{}", result.text);
            Ok(0)
        }
        ("observed", [level, study]) => {
            let level = Level::parse(level).ok_or(Failure::Usage)?;
            let study = read_text(Path::new(study), config.max_results_bytes)?;
            let text = oracle::observed_of_study(&study, level, &config)?;
            let _ = write!(out, "{text}");
            Ok(0)
        }
        ("oracle", [golden, observed]) => {
            let golden = read_text(Path::new(golden), config.max_results_bytes)?;
            let observed = read_text(Path::new(observed), config.max_results_bytes)?;
            let (results, summary) = oracle::compare(&golden, &observed, &config)?;
            if results.is_empty() {
                let _ = writeln!(
                    out,
                    "# refused: the golden file has no cases, so nothing was compared"
                );
                return Ok(1);
            }
            let _ = write!(out, "{}", oracle::render_results(&results));
            let _ = writeln!(
                out,
                "# agreed {} differed {} extra {}",
                summary.agreed, summary.differed, summary.extra
            );
            Ok(if summary.differed == 0 { 0 } else { 1 })
        }
        ("baseline", [results]) => {
            let results = parse_results(
                &read_text(Path::new(results), config.max_results_bytes)?,
                &config,
            )?;
            if results.is_empty() {
                let _ = writeln!(
                    out,
                    "# refused: the results have no cases, so a baseline of them would let every run pass"
                );
                return Ok(1);
            }
            warn_empty_salt(&config);
            let json = Baseline::from_results(&results, &config).to_json()?;
            let _ = writeln!(out, "{json}");
            Ok(0)
        }
        ("gate", [baseline, results]) => {
            warn_empty_salt(&config);
            match judge(baseline, results, &config, out)? {
                Some(report) => {
                    let _ = writeln!(out, "{}", report.to_json()?);
                    Ok(i32::from(!report.passed))
                }
                None => Ok(1),
            }
        }
        ("gate-report", rest) => {
            warn_empty_salt(&config);
            let (lang, files) = match rest {
                [flag, code, files @ ..] if flag == "--lang" => {
                    let lang = Lang::ALL.into_iter().find(|l| l.code() == code.as_str());
                    (lang.ok_or(Failure::Usage)?, files)
                }
                files => (Lang::En, files),
            };
            let [baseline, results] = files else {
                return Err(Failure::Usage);
            };
            match judge(baseline, results, &config, out)? {
                Some(report) => {
                    let _ = write!(out, "{}", gate_report::render(&report, lang));
                    Ok(i32::from(!report.passed))
                }
                None => Ok(1),
            }
        }
        ("rebuild", [manifest, target, first, others @ ..]) => {
            let manifest = Manifest::parse(
                &read_text(Path::new(manifest), config.max_manifest_bytes)?,
                &config,
            )?;
            if manifest.is_empty() {
                let _ = writeln!(
                    out,
                    "# refused: the manifest lists no file, so there is nothing to rebuild"
                );
                return Ok(1);
            }
            let copies: Vec<PathBuf> = std::iter::once(first)
                .chain(others)
                .map(PathBuf::from)
                .collect();
            warn_empty_salt(&config);
            let done = rebuild(&manifest, &copies, Path::new(target), &config)?;
            for (index, taken) in done.taken.iter().enumerate() {
                let _ = writeln!(out, "copy {}: {taken} files taken", index + 1);
            }
            for path in &done.lost {
                let _ = writeln!(
                    out,
                    "  no intact copy of {}",
                    opaque_id(&config.report_salt, path)
                );
            }
            let _ = writeln!(out, "# written {} lost {}", done.written, done.lost.len());
            Ok(i32::from(!done.lost.is_empty()))
        }
        ("reduce", [case, program, args @ ..]) => {
            let input = Path::new(case);
            let text = read_text(input, config.max_results_bytes)?;
            let extension = input
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| format!(".{e}"))
                .unwrap_or_default();
            let done = command::reduce_lines(&text, &extension, program, args, &config)?;
            for line in &done.items {
                let _ = writeln!(out, "{line}");
            }
            eprintln!(
                "# {} lines left after {} questions{}",
                done.items.len(),
                done.tests,
                if done.exhausted {
                    "; the limit of questions was reached, so it may still be reducible"
                } else {
                    ""
                }
            );
            Ok(0)
        }
        _ => Err(Failure::Usage),
    }
}

/// Read a baseline and a run and compare them; `None` when the baseline has no cases, which is said and is not a pass.
fn judge(
    baseline: &str,
    results: &str,
    config: &Config,
    out: &mut dyn Write,
) -> Result<Option<GateReport>, Failure> {
    let baseline = Baseline::from_json(
        &read_text(Path::new(baseline), config.max_results_bytes)?,
        config,
    )?;
    let results = parse_results(
        &read_text(Path::new(results), config.max_results_bytes)?,
        config,
    )?;
    if baseline.cases.is_empty() {
        let _ = writeln!(
            out,
            "# refused: the baseline has no cases, so every run would pass it"
        );
        return Ok(None);
    }
    Ok(Some(evaluate(&baseline, &results, config)))
}

/// The names of the cases appear in the reports only as hashes; with an empty salt anybody can hash a guessed name and compare.
fn warn_empty_salt(config: &Config) {
    if config.report_salt.is_empty() {
        eprintln!("warning: report_salt is empty; set it in the settings file so the hashes of the case names cannot be guessed");
    }
}

fn verify_command(rest: &[String], config: &Config, out: &mut dyn Write) -> Result<i32, Failure> {
    let (show_paths, rest) = match rest.first().map(String::as_str) {
        Some("--show-paths") => (true, &rest[1..]),
        _ => (false, rest),
    };
    let (manifest_path, copies) = rest.split_first().ok_or(Failure::Usage)?;
    if copies.is_empty() {
        return Err(Failure::Usage);
    }
    let manifest = Manifest::parse(
        &read_text(Path::new(manifest_path), config.max_manifest_bytes)?,
        config,
    )?;
    if manifest.is_empty() {
        let _ = writeln!(
            out,
            "# refused: the manifest lists no file, so nothing was verified"
        );
        return Ok(1);
    }
    let roots: Vec<PathBuf> = copies.iter().map(PathBuf::from).collect();
    let report = verify_copies(&manifest, &roots, config)?;
    if !show_paths {
        warn_empty_salt(config);
    }
    // the list inside a copy is not part of the comparison, so one that says something else is told
    let listed = manifest.render();
    for (index, root) in roots.iter().enumerate() {
        let own = root.join(MANIFEST_NAME);
        if !own.is_file() {
            continue;
        }
        let same = read_text(&own, config.max_manifest_bytes)
            .ok()
            .and_then(|text| Manifest::parse(&text, config).ok())
            .is_some_and(|m| m.render() == listed);
        if !same {
            let _ = writeln!(
                out,
                "# warning: the {MANIFEST_NAME} of copy {} is not the list given",
                index + 1
            );
        }
    }
    let name = |path: &str| {
        if show_paths {
            one_line(path)
        } else {
            opaque_id(&config.report_salt, path)
        }
    };
    for (index, copy) in report.copies.iter().enumerate() {
        let bad = copy
            .entries
            .iter()
            .filter(|(_, s)| *s != EntryStatus::Ok)
            .count();
        let _ = writeln!(
            out,
            "copy {}: {} listed, {} not intact, {} extra",
            index + 1,
            copy.entries.len(),
            bad,
            copy.extra.len()
        );
        for (path, status) in copy.entries.iter().filter(|(_, s)| *s != EntryStatus::Ok) {
            let _ = writeln!(out, "  {:?} {}", status, name(path));
        }
        for path in &copy.extra {
            let _ = writeln!(out, "  Extra {}", name(path));
        }
    }
    let redundant = report.copies.len() >= config.min_copies;
    if !redundant {
        let _ = writeln!(
            out,
            "only {} copies given, {} required",
            report.copies.len(),
            config.min_copies
        );
    }
    let clean = report.is_redundant_and_clean(config);
    let _ = writeln!(
        out,
        "{} ({MANIFEST_NAME})",
        if clean { "PASS" } else { "FAIL" }
    );
    Ok(if clean { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn call(list: &[&str]) -> (i32, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args(list), &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn no_arguments_and_unknown_commands_print_the_usage_and_exit_2() {
        for list in [
            &[][..],
            &["nonsense"],
            &["manifest"],
            &["verify"],
            &["verify", "m"],
            &["--config"],
        ] {
            let (code, out, err) = call(list);
            assert_eq!(code, 2, "{list:?}");
            assert!(out.is_empty());
            assert!(err.contains("manifest <dir>"));
        }
    }

    #[test]
    fn manifest_then_verify_then_tamper() {
        let work = tempfile::tempdir().unwrap();
        let (a, b) = (work.path().join("a"), work.path().join("b"));
        for d in [&a, &b] {
            fs::create_dir_all(d).unwrap();
            fs::write(d.join("case-secret.brd"), b"board bytes").unwrap();
        }
        let (code, text, _) = call(&["manifest", a.to_str().unwrap()]);
        assert_eq!(code, 0);
        let sums = work.path().join("SHA256SUMS");
        fs::write(&sums, text).unwrap();
        let (code, report, _) = call(&[
            "verify",
            sums.to_str().unwrap(),
            a.to_str().unwrap(),
            b.to_str().unwrap(),
        ]);
        assert_eq!(
            (code, report.lines().last()),
            (0, Some("PASS (SHA256SUMS)"))
        );

        fs::write(b.join("case-secret.brd"), b"BOARD bytes").unwrap();
        let (code, report, _) = call(&[
            "verify",
            sums.to_str().unwrap(),
            a.to_str().unwrap(),
            b.to_str().unwrap(),
        ]);
        assert_eq!(code, 1);
        assert!(report.contains("Mismatch"));
        assert!(
            !report.contains("case-secret"),
            "paths are hidden by default"
        );
        let (_, shown, _) = call(&[
            "verify",
            "--show-paths",
            sums.to_str().unwrap(),
            a.to_str().unwrap(),
            b.to_str().unwrap(),
        ]);
        assert!(shown.contains("case-secret.brd"));
    }

    #[test]
    fn a_copy_with_another_list_of_sums_is_told() {
        let work = tempfile::tempdir().unwrap();
        let (a, b) = (work.path().join("a"), work.path().join("b"));
        for d in [&a, &b] {
            fs::create_dir_all(d).unwrap();
            fs::write(d.join("case.brd"), b"board bytes").unwrap();
        }
        let (_, text, _) = call(&["manifest", a.to_str().unwrap()]);
        let sums = work.path().join("SHA256SUMS");
        fs::write(&sums, &text).unwrap();
        fs::write(a.join("SHA256SUMS"), &text).unwrap();
        fs::write(
            b.join("SHA256SUMS"),
            format!("{}  case.brd\n", "0".repeat(64)),
        )
        .unwrap();
        let (code, report, _) = call(&[
            "verify",
            sums.to_str().unwrap(),
            a.to_str().unwrap(),
            b.to_str().unwrap(),
        ]);
        assert_eq!(code, 0, "{report}");
        assert!(
            report.contains("of copy 2 is not the list given"),
            "{report}"
        );
        assert!(!report.contains("of copy 1 is not"), "{report}");
    }

    #[test]
    fn a_single_copy_fails_with_the_default_setting() {
        let work = tempfile::tempdir().unwrap();
        fs::write(work.path().join("f"), b"x").unwrap();
        let (_, text, _) = call(&["manifest", work.path().to_str().unwrap()]);
        let sums = work.path().join("SHA256SUMS");
        fs::write(&sums, text).unwrap();
        let (code, report, _) = call(&[
            "verify",
            sums.to_str().unwrap(),
            work.path().to_str().unwrap(),
        ]);
        assert_eq!(code, 1);
        assert!(report.contains("only 1 copies given, 2 required"));
    }

    #[test]
    fn baseline_and_gate_exit_codes() {
        let work = tempfile::tempdir().unwrap();
        let first = work.path().join("first.tsv");
        let second = work.path().join("second.tsv");
        fs::write(&first, "a\tL0\tpass\nb\tL0\tpass\n").unwrap();
        fs::write(&second, "a\tL0\tpass\nb\tL0\tfail:phoenix-error\n").unwrap();
        let (code, json, _) = call(&["baseline", first.to_str().unwrap()]);
        assert_eq!(code, 0);
        let base = work.path().join("base.json");
        fs::write(&base, json).unwrap();
        assert_eq!(
            call(&["gate", base.to_str().unwrap(), first.to_str().unwrap()]).0,
            0
        );
        let (code, report, _) = call(&["gate", base.to_str().unwrap(), second.to_str().unwrap()]);
        assert_eq!(code, 1);
        assert!(report.contains("\"passed\": false"));
    }

    #[test]
    fn a_baseline_or_an_oracle_run_without_cases_is_refused() {
        let work = tempfile::tempdir().unwrap();
        let empty = work.path().join("empty.tsv");
        fs::write(&empty, "# nothing\n").unwrap();
        let (code, out, _) = call(&["baseline", empty.to_str().unwrap()]);
        assert_eq!(code, 1);
        assert!(out.contains("refused"), "{out}");
        let (code, out, _) = call(&["oracle", empty.to_str().unwrap(), empty.to_str().unwrap()]);
        assert_eq!(code, 1);
        assert!(out.contains("refused"), "{out}");
    }

    #[test]
    fn zero_copies_or_zero_entries_in_the_settings_are_refused() {
        for bad in ["min_copies = 0", "max_entries = 0"] {
            assert!(Config::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn an_unclassified_failure_is_an_input_error_not_a_gate_result() {
        let work = tempfile::tempdir().unwrap();
        let bad = work.path().join("bad.tsv");
        fs::write(&bad, "a\tL0\tfail\n").unwrap();
        let (code, _, err) = call(&["baseline", bad.to_str().unwrap()]);
        assert_eq!(code, 2);
        assert!(err.contains("must carry a class"));
    }

    #[test]
    fn a_config_file_changes_the_settings() {
        let work = tempfile::tempdir().unwrap();
        fs::write(work.path().join("f"), b"x").unwrap();
        let cfg = work.path().join("lab.cfg");
        fs::write(&cfg, "min_copies = 1\nallow_extra_files = true\n").unwrap();
        let (_, text, _) = call(&["manifest", work.path().to_str().unwrap()]);
        let sums = work.path().join("SHA256SUMS");
        fs::write(&sums, text).unwrap();
        let (code, _, _) = call(&[
            "--config",
            cfg.to_str().unwrap(),
            "verify",
            sums.to_str().unwrap(),
            work.path().to_str().unwrap(),
        ]);
        assert_eq!(code, 0);
        fs::write(&cfg, "min_copes = 1\n").unwrap();
        assert_eq!(
            call(&[
                "--config",
                cfg.to_str().unwrap(),
                "manifest",
                work.path().to_str().unwrap()
            ])
            .0,
            2
        );
    }

    #[test]
    fn the_corpus_commands_print_counts_and_no_names() {
        let src = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(src.path().join("private_folder")).unwrap();
        std::fs::write(
            src.path().join("private_folder/secret_name.brd"),
            b"<?xml version=\"1.0\"?><eagle version=\"9.5.2\"></eagle>",
        )
        .unwrap();
        let dir = src.path().to_str().unwrap();
        let (code, json, err) = call(&["corpus-inventory", dir]);
        assert_eq!((code, err.as_str()), (0, ""), "{err}");
        assert!(json.contains("xml 9.5.2") && json.contains("\"design_files\": 1"));
        assert!(!json.contains("private_folder") && !json.contains("secret_name"));
        let target = out.path().join("copy");
        let (code, json, err) = call(&["corpus-copy", dir, target.to_str().unwrap()]);
        assert_eq!((code, err.as_str()), (0, ""), "{err}");
        assert!(json.contains("\"copied\": 1") && !json.contains("secret_name"));
        assert!(target.join("SHA256SUMS").is_file());
        // a second copy into the same place is refused, and so is a copy inside the original
        let (code, _, err) = call(&["corpus-copy", dir, target.to_str().unwrap()]);
        assert_eq!(code, 2);
        assert!(err.contains("inside the original"), "{err}");
        let inner = src.path().join("inside");
        let (code, _, _) = call(&["corpus-copy", dir, inner.to_str().unwrap()]);
        assert_eq!(code, 2);
        assert!(!inner.exists());
        assert_eq!(call(&["corpus-inventory"]).0, 2);
    }

    #[test]
    fn the_oracle_command_compares_and_its_output_feeds_the_gate() {
        let work = tempfile::tempdir().unwrap();
        let golden = work.path().join("golden.tsv");
        let same = work.path().join("same.tsv");
        let worse = work.path().join("worse.tsv");
        fs::write(&golden, "a\tL0:opens-clean\ttrue\na\tL3:drc-errors\t0\n").unwrap();
        fs::write(&same, "a\tL0:opens-clean\ttrue\na\tL3:drc-errors\t0\n").unwrap();
        fs::write(
            &worse,
            "a\tL0:opens-clean\ttrue\na\tL3:drc-errors\t2\tphoenix-error\n",
        )
        .unwrap();
        let (code, results, err) =
            call(&["oracle", golden.to_str().unwrap(), same.to_str().unwrap()]);
        assert_eq!((code, err.as_str()), (0, ""), "{err}");
        let first = work.path().join("first.tsv");
        fs::write(&first, &results).unwrap();
        let (_, base, _) = call(&["baseline", first.to_str().unwrap()]);
        let base_path = work.path().join("base.json");
        fs::write(&base_path, base).unwrap();
        let (code, results, _) =
            call(&["oracle", golden.to_str().unwrap(), worse.to_str().unwrap()]);
        assert_eq!(code, 1);
        assert!(results.contains("a\tL3\tfail:phoenix-error"), "{results}");
        let second = work.path().join("second.tsv");
        fs::write(&second, &results).unwrap();
        let (code, _, _) = call(&[
            "gate",
            base_path.to_str().unwrap(),
            second.to_str().unwrap(),
        ]);
        assert_eq!(
            code, 1,
            "a level that passed before and fails now stops the gate"
        );
        let bad = work.path().join("bad.tsv");
        fs::write(&bad, "a\tL3:drc-errors\t2\n").unwrap();
        assert_eq!(
            call(&["oracle", golden.to_str().unwrap(), bad.to_str().unwrap()]).0,
            2
        );
    }

    #[test]
    fn an_empty_manifest_and_an_empty_baseline_pass_nothing() {
        let work = tempfile::tempdir().unwrap();
        let manifest = work.path().join("SUMS");
        let baseline = work.path().join("base.json");
        let results = work.path().join("run.tsv");
        let (one, two) = (work.path().join("one"), work.path().join("two"));
        std::fs::write(&manifest, "").unwrap();
        std::fs::write(&baseline, r#"{"version":1,"cases":[]}"#).unwrap();
        std::fs::write(&results, "a\tL1\tfail:phoenix-error\n").unwrap();
        std::fs::create_dir(&one).unwrap();
        std::fs::create_dir(&two).unwrap();
        let run = |args: &[&str]| {
            let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = crate::cli::run(&args, &mut out, &mut err);
            (code, String::from_utf8(out).unwrap())
        };
        let (code, text) = run(&[
            "verify",
            manifest.to_str().unwrap(),
            one.to_str().unwrap(),
            two.to_str().unwrap(),
        ]);
        assert_eq!(code, 1, "{text}");
        assert!(text.contains("nothing was verified"), "{text}");
        let (code, text) = run(&[
            "gate",
            baseline.to_str().unwrap(),
            results.to_str().unwrap(),
        ]);
        assert_eq!(code, 1, "{text}");
        assert!(text.contains("the baseline has no cases"), "{text}");
    }

    #[test]
    fn names_read_from_the_input_cannot_start_a_line_of_their_own() {
        let work = tempfile::tempdir().unwrap();
        let file = |name: &str, text: &str| {
            let path = work.path().join(name);
            std::fs::write(&path, text).unwrap();
            path.to_string_lossy().into_owned()
        };
        let call = |list: &[&str]| {
            let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = run(&args, &mut out, &mut err);
            let out = String::from_utf8(out).unwrap();
            let err = String::from_utf8(err).unwrap();
            for c in out.chars().chain(err.chars()) {
                assert!(
                    c == '\n' || !(c.is_control() || c == '\u{2028}' || c == '\u{2029}'),
                    "{c:?} in {out}{err}"
                );
            }
            (code, out, err)
        };
        let settings = file("c.cfg", "ke\u{1b}forged = 1\n");
        let folder = work.path().to_string_lossy().into_owned();
        let (code, _, err) = call(&["--config", &settings, "manifest", &folder]);
        assert_eq!(code, 2, "{err}");
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(err.contains("forged"), "{err}");
        // Windows does not allow such a file name, so the listing of extra files is tried where it can exist.
        #[cfg(unix)]
        {
            let copy = work.path().join("copy");
            std::fs::create_dir(&copy).unwrap();
            std::fs::write(copy.join("a.txt"), b"1234").unwrap();
            std::fs::write(copy.join("b\nPASS forged"), b"x").unwrap();
            let manifest = file(
                "SHA256SUMS",
                "03ac674216f3e15c761ee1a5e255f067953623c8b388b4459e13f978d7c846f4  a.txt\n",
            );
            let copy = copy.to_string_lossy().into_owned();
            let (code, out, _) = call(&["verify", "--show-paths", &manifest, &copy]);
            assert_eq!(code, 1, "{out}");
            assert!(out.contains("Extra b PASS forged"), "{out}");
        }
    }
}

#[cfg(test)]
mod output_and_input_tests {
    use super::*;

    /// A writer whose writes fail, as a full disk or a closed pipe.
    struct Broken;

    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "closed",
            ))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// A writer that takes every byte and fails only when it is flushed.
    struct FailsOnFlush(Vec<u8>);

    impl Write for FailsOnFlush {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::other("no room"))
        }
    }

    #[test]
    fn a_write_that_fails_is_kept_and_the_later_ones_fail_too() {
        let mut sink = Broken;
        let mut out = CheckedOut::new(&mut sink);
        assert!(writeln!(out, "first").is_err());
        assert!(writeln!(out, "second").is_err());
        let error = out.finish().unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn the_flush_at_the_end_is_checked() {
        let mut sink = FailsOnFlush(Vec::new());
        let mut out = CheckedOut::new(&mut sink);
        writeln!(out, "all of it").unwrap();
        assert!(out.finish().is_err());
        let mut fine = Vec::new();
        let mut out = CheckedOut::new(&mut fine);
        writeln!(out, "all of it").unwrap();
        out.finish().unwrap();
        assert_eq!(fine, b"all of it\n");
    }

    #[test]
    fn a_result_that_cannot_be_written_ends_with_the_exit_code_2() {
        // --help and -h are not a wrong use: the usage goes to the normal output
        for flag in ["--help", "-h"] {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            assert_eq!(run(&[flag.to_string()], &mut out, &mut err), 0, "{flag}");
            assert!(!out.is_empty() && err.is_empty(), "{flag}");
        }
        // whatever the command prints, nothing of it can be written: the exit is never 0 or 1 with a result cut short
        let mut err = Vec::new();
        let code = run(
            &["--help".to_string()],
            &mut FailsOnFlush(Vec::new()),
            &mut err,
        );
        assert_eq!(code, 2);
    }

    #[test]
    fn only_a_regular_file_is_read_and_never_more_than_the_limit() {
        let dir = std::env::temp_dir().join(format!("cli-read-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // a folder is not a regular file
        assert!(read_text(&dir, 1024).is_err());
        let file = dir.join("input.json");
        std::fs::write(&file, "x".repeat(100)).unwrap();
        assert!(read_text(&file, 99).is_err());
        assert_eq!(read_text(&file, 100).unwrap().len(), 100);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
