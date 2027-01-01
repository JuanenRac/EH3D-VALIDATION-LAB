<!-- =============================================================================
EH3D-VALIDATION-LAB
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_VALIDATION_LAB_BANNER.svg" alt="EH3D-VALIDATION-LAB banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-VALIDATION-LAB

<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-VALIDATION-LAB: the test environment of the PHOENIX family: manifests of golden files with redundant copies, classified failures and a gate that a measured rate never drops. Early code.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust%20%2B%20Python-blue.svg" alt="Rust and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-266-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Honesty check - what actually runs today:** a small Rust library and command line that write and verify the checksum manifest of a golden set against redundant copies, read results files in which every failure must carry a class, and compare a run with a baseline through a gate. It has 263 tests of its own and they pass on a computer. It has only been used on data made by its own tests: never on a real corpus or a real golden set. It reads no design file, runs no reference tool and takes no output from a design tool by itself yet. The comparison with golden files (`oracle`) compares, check by check, the values written in a golden file and in an observed file. The invariant tests do not exist, and the case reducer (`reduce`) and `anonymise` have only run on cases made by its own tests. It can also make a new clean copy from the intact files of damaged copies (`rebuild`) and write the result of the gate as a document in the eight languages of the suite (`gate-report --lang`). `observed` turns the figures of a study of the design explorer into an observed file that `oracle` reads.

---

> **Safety and security status:** this repository is at its first steps and is not a safety system. Nothing written here replaces the limits, interlocks and emergency stop of the machine and its controller.

## 📋 At a glance

| | |
|---|---|
| Version | `0.1.1` |
| Maturity | Scaffolding |
| Tests | 266 |
| Stack | Rust, Python 3.10+ |
| On real hardware | Not run on hardware yet |

**Jump to:** [Overview](#-overview) · [Architecture](#-architecture) · [Quick start](#-quick-start) · [Testing](#-testing) · [Repository Structure](#-repository-structure) · [Related Projects](#-related-projects)

## 🚦 Project status

Each line is one part of this repository and the light says how far it is today. It is written from what the repository can show (tests, builds, runs), not from what is planned.

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Repository checks | 🟡 | The repository check, the check of the pictures and the 3 tests of the base run in CI and pass. |
| Tests | 🟡 | The 263 tests of the Rust code and the 3 of the base pass on a computer. They use only data made by the tests themselves; none has run on a real corpus. They include a simulated golden set whose copies fail on purpose (a bit changed, a file gone, an extra file, a folder in place of a file) and a simulated tool that gets worse, loses cases or returns cut results. One test runs every corpus command over a synthetic corpus made from a seed; no file of a real design is read. |
| Real hardware | 🟠 | Not run on any machine or board: nothing here has been tried on hardware. |
| Planned function | 🟠 | Written: manifests of golden sets, verification of copies, classified results, the comparison with golden files and the gate. Not written: the invariant tests and the reduction of a real project, which waits for the readers of the design tool. |
| Requirements | 🟠 | Of the 57 requirements, 50 are implemented, 5 are at prototype and 2 are planned; none is validated, and everything has only run on data made by the tests. |

## 🎯 Overview

* **What exists:** a library and a command line, without a window. They write and verify the `SHA256SUMS` manifest of a golden set against redundant copies, read results files where every failure carries one of three classes, and compare a run with a baseline: the measured rate of each level must not drop. The `oracle` command compares an observed file with a golden file, check by check, and writes the results file. Reports show only hashes, levels, classes and counts. It also anonymises a case (`anonymise`): every word and number is replaced by a neutral one except the words of a keep list, and with a list of names that must not leave it prints nothing when one is still there; the reduction of a failing case to a small one (delta debugging) is the `reduce` command, which asks a program that the person names. `observed` turns the figures of a study of the design explorer into an observed file that `oracle` reads.
* **Planned:** the readers of the design tool that say whether a case still fails, the named tests for the invariants of the design model and, when it applies, a kind of server task. None of this exists yet.

## 🧩 Role in EH3D

EH3D-VALIDATION-LAB is part of the PHOENIX family of the EH3D Fabrication Suite. What it will do, what it will not do yet, its requirements and its relations with other repositories are written in the `docs/` folder.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-VALIDATION-LAB architecture: who uses it, what it holds and what it depends on" width="100%">
</p>

How the parts of this repository fit together: who uses it, what it holds and what it depends on. The picture is drawn from `docs/architecture.json` and checked against the code.

## 🚀 Quick start

You need Python 3.10 or newer for the checks and a Rust toolchain for the code. The repository EH3D-COMMON must be cloned beside this one: the shared crates are taken from it by path.

```bash
cargo build --release
cargo test
cargo run -- manifest <golden-folder>
cargo run -- observed <level> <study.json>
python -I tools/ci_validate.py
python -I tools/make_architecture.py --check
python -I tools/make_structure.py --check --readmes
python -I -m unittest discover -s tools -p "test_*.py"
```

## 🧪 Testing

The code has 263 tests (`cargo test`) and the base has 3 (`python -I -m unittest discover -s tools -p "test_*.py"`); all pass on a computer. The CI runs the repository check, the check of the pictures, the tests of the base and, for the Rust code, the format check, clippy with warnings as errors and the tests on Linux and Windows.

## 🏗️ Build & Release

The version lives in the `VERSION` file and in `eh3d.project.json`, and each version has its entry in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` builds the library and the `eh3d-validation-lab` program; releases are published on GitHub.

## 📂 Repository Structure

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of EH3D-VALIDATION-LAB" width="100%">
</p>

<details>
<summary>Text version of the tree</summary>

```text
EH3D-VALIDATION-LAB/
├── docs/
│   ├── architecture.json structure.json         the data of the two pictures
│   ├── SCOPE.md REQUIREMENTS.md                 the scope, and the register of requirements with the test of each
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relations with other repositories and the threat model
│   ├── DECISIONS.md STATUS.md                   decisions that apply here and the honest status
│   ├── NOT_YET.md RULES.md                      ideas left for later and rules for writing code
│   ├── SUITE_FLOW.md                            one example project through five programs
│   └── adr/                                     the accepted decision records
├── AGENTS.md                                    rules for anyone who changes the repository
├── deny.toml                                    licence and advisory policy of the dependencies
├── src/                                         the library and the command line
├── tests/                                       tests, among them requirements and the flow
├── config/                                      the settings file (every tuned value)
├── Cargo.toml Cargo.lock                        the Rust package and its locked dependencies
├── rust-toolchain.toml                          the pinned Rust toolchain
├── tools/                                       the repository check, its tests and the picture tools
├── images/                                      banner and the Architecture and Repository Structure pictures
├── .github/                                     CI and dashboard workflows, issue and pull-request templates
├── eh3d.project.json                            manifest: version, role, maturity and build command
├── VERSION                                      the version of the repository
├── CHANGELOG.md                                 what changed in each version
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   how to contribute, the code of conduct and the licence
```

</details>

## 🗺️ Roadmap & Known limits

**Known limits today**

* Early code: it has run only on data made by its own tests, never on a real corpus or a real golden set.
* It checks that copies hold the same bytes; putting them on different media is up to the owner.
* The invariant tests are not written, and the case reducer has only run on cases made by its own tests.

**Next**

* Write the invariant tests once the contracts this project depends on are accepted (see `docs/DEPENDENCIES.md`).

## 🌍 Languages

README and texts exist in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 🔗 Related Projects

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): the map of the suite, its architecture, the conventions and the shared checks
* Planned relations, not built yet ([EH3D-PHOENIX-PCB](https://github.com/JuanenRac/EH3D-PHOENIX-PCB), [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON), [EH3D-LAB-BRIDGE](https://github.com/JuanenRac/EH3D-LAB-BRIDGE)): see [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentation

* [The conventions of the suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Changelog](CHANGELOG.md)
* [Scope](docs/SCOPE.md): what the program is for, what it will not do and what it never decides.
* [Requirements](docs/REQUIREMENTS.md): the register of capabilities, the state of each and the test that shows it.
* [Status](docs/STATUS.md): what exists, what is missing and what is still open.
* [Not yet](docs/NOT_YET.md): good ideas that are left out of this version.
* [Flow between the programs](docs/SUITE_FLOW.md): one example project through five programs of the suite, step by step.
* [Rules for changing the repository](AGENTS.md): the rules for anyone who changes the repository.

## 🤝 Contributing & Community

* Before a pull request run `python -I tools/ci_validate.py` and the tests of the base: all must pass. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
* The README exists in eight languages: a change to the text is made in all eight files, and the two pictures are drawn from `docs/architecture.json` and `docs/structure.json` by `tools/make_architecture.py` and `tools/make_structure.py`.
* Report a vulnerability privately: [SECURITY.md](SECURITY.md). Questions, ideas and reports: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE). Hardware designs of the suite use CERN OHL-S.
