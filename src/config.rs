// =============================================================================
// EH3D-VALIDATION-LAB - src/config.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every tuned value of the laboratory lives here and is read from a plain `key = value` file.
//! The defaults are the conservative ones; a file only has to name what it changes.

use crate::error::LabError;

/// The settings of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Fewest copies that must agree with the manifest for a golden set to count as redundant.
    pub min_copies: usize,
    /// When false, a file in a copy that the manifest does not list is a failure.
    pub allow_extra_files: bool,
    /// Most entries a manifest or a directory may hold.
    pub max_entries: usize,
    /// Longest path, in bytes, a manifest may hold.
    pub max_path_bytes: usize,
    /// Largest manifest file, in bytes.
    pub max_manifest_bytes: u64,
    /// Largest results or baseline file, in bytes.
    pub max_results_bytes: u64,
    /// Text mixed into the hash that stands for a case in reports, so short names cannot be guessed.
    pub report_salt: String,
    /// When true, a case that passed in the baseline and fails now fails the gate even if the rate holds.
    pub fail_on_new_failure: bool,
    /// When true, a case of the baseline that is missing now fails the gate.
    pub fail_on_missing_case: bool,
    /// The extensions of the files a corpus run reads and copies (any of `lbr`, `sch`, `brd`).
    pub corpus_extensions: Vec<String>,
    /// How many bytes of the start of a design file are looked at to tell its family and version.
    pub corpus_head_bytes: usize,
    /// The most questions a reduction of a failing case may ask (each one runs the check of the caller).
    pub reduce_max_tests: usize,
    /// The most seconds the program of `reduce` may run for one question.
    pub reduce_timeout_seconds: u64,
    /// Anonymising a case replaces its numbers too, so that no recognisable geometry leaves the machine (off: the numbers stay).
    pub anonymise_numbers: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            min_copies: 2,
            allow_extra_files: false,
            max_entries: 100_000,
            max_path_bytes: 240,
            max_manifest_bytes: 64 * 1024 * 1024,
            max_results_bytes: 64 * 1024 * 1024,
            report_salt: String::new(),
            fail_on_new_failure: true,
            fail_on_missing_case: true,
            corpus_extensions: vec!["lbr".into(), "sch".into(), "brd".into()],
            corpus_head_bytes: 4096,
            reduce_max_tests: 10_000,
            anonymise_numbers: true,
            reduce_timeout_seconds: 60,
        }
    }
}

impl Config {
    /// Parse a configuration text. Blank lines and lines starting with `#` are ignored.
    pub fn parse(text: &str) -> Result<Config, LabError> {
        let mut config = Config::default();
        let mut seen = std::collections::BTreeSet::new();
        // the byte order mark that some editors of Windows put at the start of a UTF-8 file is not part of the text
        for (index, raw) in text
            .strip_prefix('\u{feff}')
            .unwrap_or(text)
            .lines()
            .enumerate()
        {
            let line = index + 1;
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let (key, value) = trimmed
                .split_once('=')
                .ok_or(LabError::ConfigSyntax { line })?;
            let key = key.trim();
            let value = value.trim();
            let bad = || LabError::ConfigBadValue {
                line,
                key: key.to_string(),
            };
            // the last of two lines would win without a word
            if !seen.insert(key.to_string()) {
                return Err(bad());
            }
            match key {
                "min_copies" => {
                    config.min_copies = value.parse().ok().filter(|n| *n >= 1).ok_or_else(bad)?
                }
                "allow_extra_files" => {
                    config.allow_extra_files = parse_bool(value).ok_or_else(bad)?
                }
                "max_entries" => {
                    config.max_entries = value.parse().ok().filter(|n| *n >= 1).ok_or_else(bad)?
                }
                // a size of zero would refuse every path or every file
                "max_path_bytes" => {
                    config.max_path_bytes =
                        value.parse().ok().filter(|n| *n >= 1).ok_or_else(bad)?
                }
                "max_manifest_bytes" => {
                    config.max_manifest_bytes =
                        value.parse().ok().filter(|n| *n >= 1).ok_or_else(bad)?
                }
                "max_results_bytes" => {
                    config.max_results_bytes =
                        value.parse().ok().filter(|n| *n >= 1).ok_or_else(bad)?
                }
                "report_salt" => config.report_salt = value.to_string(),
                "fail_on_new_failure" => {
                    config.fail_on_new_failure = parse_bool(value).ok_or_else(bad)?
                }
                "fail_on_missing_case" => {
                    config.fail_on_missing_case = parse_bool(value).ok_or_else(bad)?
                }
                "corpus_extensions" => {
                    let list: Vec<String> = value
                        .split(',')
                        .map(|e| e.trim().to_ascii_lowercase())
                        .collect();
                    if list.is_empty()
                        || list
                            .iter()
                            .any(|e| !matches!(e.as_str(), "lbr" | "sch" | "brd"))
                    {
                        return Err(bad());
                    }
                    config.corpus_extensions = list;
                }
                "corpus_head_bytes" => {
                    let n: usize = value.parse().map_err(|_| bad())?;
                    if !(16..=1_048_576).contains(&n) {
                        return Err(bad());
                    }
                    config.corpus_head_bytes = n;
                }
                "reduce_max_tests" => {
                    config.reduce_max_tests =
                        value.parse().ok().filter(|n| *n >= 1).ok_or_else(bad)?
                }
                "reduce_timeout_seconds" => {
                    config.reduce_timeout_seconds = value
                        .parse()
                        .ok()
                        .filter(|n| (1..=3600).contains(n))
                        .ok_or_else(bad)?
                }
                "anonymise_numbers" => {
                    config.anonymise_numbers = parse_bool(value).ok_or_else(bad)?
                }
                _ => {
                    return Err(LabError::ConfigUnknownKey {
                        line,
                        key: key.to_string(),
                    })
                }
            }
        }
        Ok(config)
    }
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_written_twice_is_refused() {
        assert!(matches!(
            Config::parse("min_copies = 3\nmin_copies = 1\n"),
            Err(LabError::ConfigBadValue { line: 2, .. })
        ));
    }

    #[test]
    fn empty_text_gives_the_conservative_defaults() {
        let config = Config::parse("").unwrap();
        assert_eq!(config, Config::default());
        assert_eq!(config.min_copies, 2);
        assert!(!config.allow_extra_files);
        assert!(config.fail_on_new_failure);
    }

    #[test]
    fn a_file_changes_only_what_it_names() {
        let config = Config::parse("# comment\nmin_copies = 3\n\nreport_salt = abc\n").unwrap();
        assert_eq!(config.min_copies, 3);
        assert_eq!(config.report_salt, "abc");
        assert_eq!(config.max_entries, Config::default().max_entries);
    }

    #[test]
    fn unknown_keys_and_bad_values_are_refused_with_the_line() {
        assert!(matches!(
            Config::parse("min_copies = 2\ncolour = red"),
            Err(LabError::ConfigUnknownKey { line: 2, .. })
        ));
        assert!(matches!(
            Config::parse("allow_extra_files = yes"),
            Err(LabError::ConfigBadValue { line: 1, .. })
        ));
        assert!(matches!(
            Config::parse("min_copies = -1"),
            Err(LabError::ConfigBadValue { line: 1, .. })
        ));
        assert!(matches!(
            Config::parse("just words"),
            Err(LabError::ConfigSyntax { line: 1 })
        ));
    }

    #[test]
    fn a_byte_order_mark_and_windows_line_ends_of_a_settings_file_are_read() {
        let config = Config::parse("\u{feff}min_copies = 3\r\nreport_salt = abc\r\n").unwrap();
        assert_eq!(config.min_copies, 3);
        assert_eq!(config.report_salt, "abc");
        assert_eq!(Config::parse("\u{feff}").unwrap(), Config::default());
        assert!(Config::parse("min_copies = 3\n\u{feff}min_copies = 4\n").is_err());
    }

    #[test]
    fn a_size_of_zero_is_refused_and_the_numbers_are_read_as_written() {
        for key in [
            "max_path_bytes",
            "max_manifest_bytes",
            "max_results_bytes",
            "max_entries",
            "min_copies",
        ] {
            assert!(
                matches!(
                    Config::parse(&format!("{key} = 0\n")),
                    Err(LabError::ConfigBadValue { line: 1, .. })
                ),
                "{key}"
            );
            assert!(Config::parse(&format!("{key} = 1\n")).is_ok(), "{key}");
            for bad in ["-1", "1.5", "1e3", "", "one"] {
                assert!(
                    Config::parse(&format!("{key} = {bad}\n")).is_err(),
                    "{key} {bad:?}"
                );
            }
        }
        for bad in [
            "corpus_head_bytes = 15",
            "corpus_head_bytes = 1048577",
            "corpus_extensions = lbr,",
            "corpus_extensions = LBR,xyz",
            "corpus_extensions = ",
        ] {
            assert!(Config::parse(&format!("{bad}\n")).is_err(), "{bad:?}");
        }
        let c = Config::parse("corpus_extensions = LBR , Sch\ncorpus_head_bytes = 16\n").unwrap();
        assert_eq!(c.corpus_extensions, vec!["lbr", "sch"]);
        assert_eq!(c.corpus_head_bytes, 16);
    }
}
