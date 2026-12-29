// =============================================================================
// EH3D-VALIDATION-LAB - tests/synthetic_corpus.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A whole pass of the corpus commands over a corpus made from a seed: inventory, two working copies, verification, damage and rebuild, all through the
//! command line. No file of a real design is read: each one is a header written here followed by random bytes, so this shows the handling of a corpus and
//! says nothing about any reader of design files.

use eh3d_validation_lab::cli::run;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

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

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

const EXTENSIONS: [(&str, &str); 3] = [("lbr", "library"), ("sch", "schematic"), ("brd", "board")];
const FAMILIES: [&str; 4] = ["xml 9.5.2", "xml 7.7.0", "legacy-binary", "other"];

/// The design files made and how many there are of each level and family.
struct Corpus {
    files: Vec<PathBuf>,
    cells: BTreeMap<(String, String), u64>,
}

fn generate(root: &Path, seed: u64) -> Corpus {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut corpus = Corpus {
        files: Vec::new(),
        cells: BTreeMap::new(),
    };
    let count = 6 + (rng.next() % 10) as usize;
    for index in 0..count {
        let (extension, level) = EXTENSIONS[(rng.next() % 3) as usize];
        let family = FAMILIES[(rng.next() % 4) as usize];
        let mut bytes = match family {
            "legacy-binary" => vec![0x10],
            "other" => b"synthetic ".to_vec(),
            xml => format!(
                "<?xml version=\"1.0\"?><eagle version=\"{}\">",
                &xml["xml ".len()..]
            )
            .into_bytes(),
        };
        bytes.extend((0..16 + rng.next() % 64).map(|_| rng.next() as u8));
        let relative = PathBuf::from(format!("group{}", index % 3))
            .join(format!("synthetic_{index:02}.{extension}"));
        let path = root.join(&relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
        corpus.files.push(relative);
        *corpus
            .cells
            .entry((level.to_string(), family.to_string()))
            .or_default() += 1;
    }
    fs::write(root.join("notes.txt"), "not a design file").unwrap();
    corpus
}

fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn contents(root: &Path, files: &[PathBuf]) -> Vec<Vec<u8>> {
    files
        .iter()
        .map(|f| fs::read(root.join(f)).unwrap())
        .collect()
}

fn pass(seed: u64) {
    let work = tempfile::tempdir().unwrap();
    let original = work.path().join("original");
    fs::create_dir(&original).unwrap();
    let corpus = generate(&original, seed);
    let before = contents(&original, &corpus.files);

    let (code, json, err) = call(&["corpus-inventory", text(&original)]);
    assert_eq!(code, 0, "seed {seed}: {err}");
    assert!(!json.contains("synthetic_"), "seed {seed}: {json}");
    let report: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(report["design_files"], corpus.files.len(), "seed {seed}");
    assert_eq!(report["total_files"], corpus.files.len() + 1, "seed {seed}");
    let mut cells = BTreeMap::new();
    for cell in report["cells"].as_array().unwrap() {
        cells.insert(
            (
                cell["level"].as_str().unwrap().to_string(),
                cell["family"].as_str().unwrap().to_string(),
            ),
            cell["files"].as_u64().unwrap(),
        );
    }
    assert_eq!(cells, corpus.cells, "seed {seed}");

    let (first, second) = (work.path().join("first"), work.path().join("second"));
    for copy in [&first, &second] {
        let (code, out, err) = call(&["corpus-copy", text(&original), text(copy)]);
        assert_eq!(code, 0, "seed {seed}: {err}");
        assert!(!out.contains("synthetic_"), "seed {seed}: {out}");
    }
    let sums = work.path().join("SHA256SUMS");
    fs::copy(first.join("SHA256SUMS"), &sums).unwrap();
    let (code, out, _) = call(&["verify", text(&sums), text(&first), text(&second)]);
    assert_eq!(code, 0, "seed {seed}: {out}");

    // a different file is damaged in each copy
    let broken = &corpus.files[0];
    let gone = &corpus.files[1];
    fs::write(first.join(broken), b"rotten").unwrap();
    fs::remove_file(second.join(gone)).unwrap();
    let (code, out, _) = call(&["verify", text(&sums), text(&first), text(&second)]);
    assert_eq!(code, 1, "seed {seed}: {out}");
    assert!(!out.contains("synthetic_"), "seed {seed}: {out}");

    let clean = work.path().join("clean");
    let (code, out, err) = call(&[
        "rebuild",
        text(&sums),
        text(&clean),
        text(&first),
        text(&second),
    ]);
    assert_eq!(code, 0, "seed {seed}: {out}{err}");
    assert_eq!(
        contents(&clean, &corpus.files),
        before,
        "seed {seed}: the rebuilt copy is the original"
    );

    // the same file damaged in every copy cannot be rebuilt, and nothing is written
    fs::write(second.join(broken), b"rotten").unwrap();
    let lost = work.path().join("lost");
    let (code, out, _) = call(&[
        "rebuild",
        text(&sums),
        text(&lost),
        text(&first),
        text(&second),
    ]);
    assert_eq!(code, 1, "seed {seed}: {out}");
    assert!(!lost.exists(), "seed {seed}");
    assert_eq!(
        contents(&original, &corpus.files),
        before,
        "seed {seed}: the originals were not written"
    );
}

#[test]
fn a_synthetic_corpus_goes_through_every_corpus_command_and_its_originals_stay() {
    for seed in 1..=20 {
        pass(seed);
    }
}
