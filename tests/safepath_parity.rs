// =============================================================================
// EH3D-VALIDATION-LAB - tests/safepath_parity.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rule for a safe path is the one of the suite (`eh3d-safepath`). This file keeps the rule that the manifest had of its own
//! before, and shows that the shared one refuses everything that it refused and takes everything that it took.

use eh3d_validation_lab::config::Config;
use eh3d_validation_lab::error::LabError;
use eh3d_validation_lab::manifest::check_path;

mod legacy {
    use eh3d_validation_lab::config::Config;
    use eh3d_validation_lab::error::LabError;

    /// Check that a path is a safe relative path: `/` separated, no empty, `.` or `..` part, no
    /// backslash, colon or control character, within the configured length, and nothing that Windows
    /// reads as something else (the name of a device such as `NUL` or `COM1` with or without an
    /// extension, a part that ends in a dot or a space, one of the characters `< > " | ? *`).
    pub fn legacy_check_path(path: &str, config: &Config, line: usize) -> Result<(), LabError> {
        let bad = LabError::BadPath { line };
        if path.is_empty() || path.len() > config.max_path_bytes {
            return Err(bad);
        }
        if path
            .chars()
            .any(|c| c.is_control() || c == '\\' || c == ':')
        {
            return Err(bad);
        }
        if path.split('/').any(|part| !legacy_is_plain_part(part)) {
            return Err(bad);
        }
        Ok(())
    }

    fn legacy_is_plain_part(part: &str) -> bool {
        !part.is_empty()
            && part != "."
            && part != ".."
            && !part.ends_with('.')
            && !part.ends_with(' ')
            && !part
                .chars()
                .any(|c| matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
            && !legacy_is_device_name(part)
    }

    /// Whether Windows takes the name for a device: the part before the first dot, without the spaces that end it, is one of the reserved names in any case.
    fn legacy_is_device_name(part: &str) -> bool {
        let stem = part
            .split('.')
            .next()
            .unwrap_or("")
            .trim_end_matches(' ')
            .to_ascii_uppercase();
        if matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) {
            return true;
        }
        ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|digit| {
                matches!(
                    digit,
                    "1" | "2"
                        | "3"
                        | "4"
                        | "5"
                        | "6"
                        | "7"
                        | "8"
                        | "9"
                        | "\u{b9}"
                        | "\u{b2}"
                        | "\u{b3}"
                )
            })
        })
    }
}

fn corpus() -> Vec<String> {
    let mut corpus: Vec<String> = [
        "",
        "/",
        "/a",
        "a",
        "a/b.c",
        "a//b",
        "a/",
        "./a",
        "a/./b",
        "../a",
        "a/..",
        "a\\b",
        "c:x",
        "C:/x",
        "a:b",
        "nul",
        "NUL",
        "nul.txt",
        "a/Nul.tar.gz",
        "a/nul .txt",
        "a/nul  ",
        "CON",
        "con.x",
        "prn",
        "aux.c",
        "CONIN$",
        "conout$.x",
        "com1",
        "COM9.txt",
        "lpt1",
        "LPT9",
        "com\u{b9}",
        "LPT\u{b2}.x",
        "COM\u{b3} .y",
        "com0",
        "com10",
        "lpt0",
        "console",
        "null",
        "nullable",
        "out/.nul",
        "out/a.nul",
        "a/b ",
        "a/b.",
        "a/b...",
        "a/b?",
        "a/b*",
        "a/<b>",
        "a/\"b\"",
        "a/b|c",
        "a/b\nc",
        "a/b\u{7}",
        "a/\u{85}b",
        "a/\u{7f}",
        "a/b c.txt",
        "\u{fc}/\u{f1}.brd",
        "libs/x y.lbr",
        "a/.hidden",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let pieces = [
        "a",
        "",
        ".",
        "..",
        "nul",
        "NUL.txt",
        "com1",
        "lpt\u{b9}",
        "x ",
        "x.",
        "y?",
        "z|",
        "q:",
        "w\\v",
        "k\u{1}",
        "ok.txt",
        "CONOUT$",
        "aux ",
    ];
    for first in pieces {
        corpus.push(first.to_string());
        for second in pieces {
            corpus.push(format!("{first}/{second}"));
            corpus.push(format!("/{first}/{second}"));
        }
    }
    corpus
}

#[test]
fn the_shared_rule_takes_and_refuses_the_same_paths_as_the_old_rule() {
    let config = Config::default();
    for path in corpus() {
        let old = legacy::legacy_check_path(&path, &config, 3);
        let new = check_path(&path, &config, 3);
        assert_eq!(old.is_ok(), new.is_ok(), "{path:?}");
        if let Err(error) = new {
            assert!(matches!(error, LabError::BadPath { line: 3 }), "{path:?}");
        }
    }
}

#[test]
fn the_shared_rule_keeps_the_configured_limit_and_adds_a_limit_for_a_part() {
    let small = Config {
        max_path_bytes: 5,
        ..Config::default()
    };
    assert!(check_path("abcde", &small, 1).is_ok());
    assert!(check_path("abcdef", &small, 1).is_err());
    let none = Config {
        max_path_bytes: 0,
        ..Config::default()
    };
    assert!(check_path("a", &none, 1).is_err());
    let wide = Config {
        max_path_bytes: 4000,
        ..Config::default()
    };
    let part = "a".repeat(256);
    assert!(legacy::legacy_check_path(&part, &wide, 1).is_ok());
    assert!(check_path(&part, &wide, 1).is_err());
    assert!(check_path(&"a".repeat(255), &wide, 1).is_ok());
}
