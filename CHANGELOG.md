# Changelog

All notable changes to this project are documented here.

## [Unreleased]

## [0.1.1] - Corpus copies and inventories that tell what is wrong

**Fixes:** a failed rebuild leaves nothing behind, a mistyped corpus folder is an error, and repeated settings and differing checksum manifests are told.

**Tests:** a pass of the corpus commands over a synthetic corpus.

### Fixed

- **A rebuild that fails leaves nothing behind (fix):** the copy is written beside the target and renamed at the end; a large manifest is no longer searched once for each file.
- **A copy with another `SHA256SUMS` is told (fix).**
- **The warning of an empty `report_salt` comes with every command that writes hashes of names (fix).**
- **A key written twice in the settings is refused (fix).**
- **A mistyped corpus folder is not an empty corpus (fix):** `corpus-inventory` of a folder that cannot be read ends with an error instead of the digest of nothing.
- An unclassified difference is reported with the real line of the observed file, comments and blank lines counted (fix).
- A change of documents only runs the tests, because they read those documents.
- `oracle` ignores the byte order mark at the start of a golden or observed file, which made the first case count as lost.

### Added

- A zizmor check of the GitHub workflows runs on every pull request and push that changes them; it is advice, only findings of high severity or above fail the run.

- **A pass of the corpus commands over a synthetic corpus:** a test builds design files from a seed (XML headers, the legacy binary form and others, with random content) and runs `corpus-inventory`, `corpus-copy`, `verify`, damage and `rebuild` through the command line; it says nothing about the readers of design files, and no real design is read.

### Fixed

- **The eight READMEs name the checksum manifest `SHA256SUMS` again (fix):** they named a file that does not exist.

## [0.1.0] - The flow between the five traceability programs

### Added

- **`observed`:** the figures of a study of the design explorer as an observed file that `oracle` reads.
- **An example of the flow between the programs of the suite** (`docs/SUITE_FLOW.md`), with a test of the step of this program.

### Fixed

- **`--help` and `-h` print the usage and end with 0 (fix).** They printed it on the error output as a wrong use (exit code 2), although the convention of the suite says that `--help` ends with 0.

### Added

- `rebuild` makes a new clean copy of a golden set from the intact files of damaged copies, which are only read; the new folder must not exist, every file written is read back, and when one file has no intact copy nothing is written (exit 1).
- `reduce` cuts the lines of a failing case down to the ones that keep the failure, asking a program that the person names (exit 1: it still fails, 0: it does not; `{}` stands for the file of the case). Any other ending, a program that cannot be run or one that takes longer than `reduce_timeout_seconds` (60 by default) stops the reduction with an error. No real project has been reduced.
- `gate-report` writes the result of the gate as a document in the eight languages of the suite with `--lang` (en, es, de, fr, it, ja, zh, pt of Portugal), with hashes only. The translations have not been reviewed by a native speaker.

### Changed

- **The documents follow the flow between the programs:** the eight README files, the documents in `docs/` and the repository tree state what the repository does now, with the current numbers of tests and requirements.
- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Chinese says "机器" for the machine. The term the suite already used most was taken; no native speaker reviewed it.

## [0.0.9] - Shared command kit, one lint block and refreshed documents

### Changed

- Documentation: the At a glance table and the tests badge count the Rust tests together with the base tests, the stack names Rust, and the quick start, testing and build sections describe the Rust code (including that EH3D-COMMON must be cloned beside the repository)

- The documents no longer say that the case reducer does not exist: it is written and has only run on cases made by the tests, and the invariant tests are still missing; The requirement row of the project status in the eight READMEs gives the numbers of the register of requirements (implemented, prototype and planned).

- The README now starts with the name and e-mail of the author.

- The third-party notices list every dependency of this version again.

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.

- **The checked output, the text of a file printed on one line and the bounded read of an input file come from the shared command kit:** `eh3d-cli-kit` of EH3D-COMMON holds what the command line carried as its own copy; the exit codes are the convention of the whole suite and do not change: 0 done, 1 a check that did not pass, 2 a wrong use or an input that cannot be used.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

## [0.0.8] - Files are read with their size limit held, and a result that cannot be written is told, and a case can be reduced and anonymised

- **A failing case can be reduced and anonymised:** `reduce` (in the library) is delta debugging: it removes pieces of a failing case, asking the caller whether the case still fails, until no single piece can be removed (a selection that still fails and is 1-minimal), in at most `reduce_max_tests` questions (10 000 by default); when it stops at the limit the result says so and still fails. A case that does not fail as it is is an error. `anonymise <input> [<keep-words> [<names>]]` replaces every word and number of a text with a neutral one (`w0001`, `1000`...), equal ones with equal replacements, except the words of the keep list; with a list of names that must not leave, it prints nothing and exits with 1 when one of them is still in the result. New settings `reduce_max_tests` and `anonymise_numbers` (on by default, so no recognisable geometry leaves the machine). The question of whether a real case still fails needs the readers of the design tool, so nothing has reduced a real project.
- **25 more tests** of the Rust code for the above, among them seeded campaigns that check that a reduction is always a failing selection that is 1-minimal and that no word of the original survives except the keep list. Written on a branch and run on one computer only (`cargo clippy -D warnings` and `cargo test`).

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **A result that cannot be written ends with the exit code 2:** an error writing the result (a full disk, a closed pipe) was ignored and the program ended with 0 and a JSON cut short; every write and the flush at the end are now checked.
- **An input file is read with its size limit held while it is read:** only a regular file is read (a device or a named pipe is refused) and a file that grows past `max_file_bytes` after its size was looked at is refused instead of being read whole.
- **4 more tests** of the Rust code, for the above.

- **The rule for a safe path is the one of the suite:** the check of a path of a manifest is `eh3d-safepath` from EH3D-COMMON (built next to this repository like the other siblings) instead of a copy of its own. Nothing that was refused is taken now; a part of more than 255 bytes is refused too, besides the configured limit of the whole path. 2 more tests of the Rust code compare the shared rule with the old one on a list of awkward paths.

## [0.0.7] - Reserved Windows names and files with a byte order mark are handled safely

- **The test count in the README is the current one:** the README in the eight languages says 217 tests of the Rust code, as the status page does; the translations have no native review.
- **A name that Windows reads as something else is not a safe path of a golden set:** the name of a device (`NUL`, `CON`, `AUX`, `PRN`, `COM1` to `COM9`, `LPT1` to `LPT9`, in any case and with any extension), a part that ends in a dot or a space, and the characters `< > " | ? *`. A manifest that lists one is refused, and a directory that holds one is skipped by the corpus run instead of being opened.
- **A results file saved with a byte order mark keeps the name of its first case:** the mark became part of the name, so the first case of a run was a different case from the same case of the baseline and the gate reported it as missing.
- **A manifest, a baseline or a settings file saved with a byte order mark is read:** editors of Windows put the mark at the start of a UTF-8 file and it was refused.
- **The settings refuse a size of zero for `max_path_bytes`, `max_manifest_bytes` and `max_results_bytes`:** each would refuse every path or every file.
- **10 more tests** of the Rust code: the names of Windows in a manifest, the byte order mark in a manifest, a results file, a baseline and the settings, line ends and blank lines in a manifest, the parts of a results line, an empty baseline and an empty run, and the numbers of the settings.

## [0.0.6] - Case names with control characters are refused

- **A case name with a control character is refused by `oracle`:** the names are printed in the results file that `baseline` reads; a golden or observed file whose case name holds a lone carriage return, an escape, another control character or a line separator is refused with its line number.
- **1 new test** of the Rust code, for the above.
- **The README files say that the comparison with golden files exists** (the `oracle` command); the case reducer and the invariant tests are still not written.

## [0.0.5] - No pass without checks and output stays on one line

- **An empty manifest verifies nothing:** `verify` printed PASS for a `SHA256SUMS` that lists no file. It is now refused.
- **An empty baseline passes nothing:** `gate` let every run pass against a baseline without cases. It is now refused.
- **1 more test** of the Rust code, for the above.
- **A name read from a file can no longer forge a line of the output:** line breaks and control characters in the paths of `verify --show-paths` and the error messages are printed as spaces. What is compared, hashed and the exit codes do not change.
- **1 more test** of the Rust code, for the above.

## [0.0.4] - Simulated laboratory, requirement register and many more tests

- **Product tests of the behaviour:** `tests/product.rs` adds 124 deterministic tests without changing the behaviour: the levels and failure classes, the results files (every limit at its exact edge, damaged lines with their line number, round trip of a rendered run), the manifest and its unsafe paths, the verification of copies (missing, changed, unreadable and extra files), the gate that a rate never drops (new failures, missing cases, empty runs, independence of the order), the comparison with golden files, the corpus inventory and copy, the seeded simulation and the shape and exit codes of every command.
- **A baseline or an oracle run with no cases is refused:** `baseline` and `oracle` exit with 1 and say so when the results or the golden file hold no cases (a baseline of nothing would let every run pass), `min_copies` and `max_entries` must be at least 1 in the settings file, and `baseline` warns on the error output when `report_salt` is empty. Tests cover each.
- **A simulated laboratory (`sim`):** a golden set made from a seed whose redundant copies fail on purpose (a bit changed, a file gone, an extra file, a folder in place of a file) and are repaired, a tool under test that fails a chosen share of the cases (a larger share fails every case that a smaller one failed, and more), results with cases lost and results cut at every place, and a baseline cut at every place. Nine new tests (69 in all) check that each fault is found in the right copy and that the gate fails for a tool that gets worse, passes for one that does as well or better, reports the cases that never came back and refuses cut results and baselines, over 20 seeds. It has only run on a computer: no corpus and no reference program were used.
- **The register of requirements names a test for each row:** `docs/REQUIREMENTS.md` has one row for each capability with an identifier (`VLAB-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence (simulator, host-test or none), the test that shows it and its limits; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. `docs/SCOPE.md`, `docs/STATUS.md` and `docs/NOT_YET.md` are rewritten to the same shape and the eight READMEs link the five documents.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.

## [0.0.3] - Shared validation checks, split CI workflows and pinned Rust toolchain

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.
- **The CI is split in two workflows:** the validation of the repository (manifest, documentation, pictures, tools) stays in `ci.yml` and the Rust jobs move to `rust.yml`, which does not run for a change that only touches Markdown files or pictures, so a change of the documentation no longer builds the code on two systems, and they keep a cache of the build. The names of the jobs are the same.
- **The Rust toolchain is pinned:** `rust-toolchain.toml` fixes the version of Rust (the same one in every repository of the suite) with `rustfmt` and `clippy`, the workflows install that version and not `stable`, so a new release of Rust cannot turn the CI red by itself.

## [0.0.2] - First release: the library, the command line, the stable error codes and the tests

- **Brand:** Add the application icon and the logos of the program.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.

- Write and read the checksum manifest of a golden set (`SHA256SUMS`), with safe relative paths, no duplicates and bounded sizes.
- Verify redundant copies of a golden set against its manifest and report changed, missing and extra files per copy.
- Read results files in which every failure must carry one of three classes, with levels L0 to L5.
- Add the gate that the measured rate of a level must not drop, compared as exact fractions, with a baseline that holds only hashed case names.
- Show only hashes, levels, classes and counts in reports, with a test that no name of a case leaks.
- Add the `manifest`, `verify`, `baseline` and `gate` commands and a settings file for every tuned value.
- Run format, lints and tests of the Rust code on Linux and Windows in the CI.
- Add `corpus-inventory`: counts the design files of a folder by level (library, schematic, board) and by format family and version, with one digest of the set and no names.
- Add `corpus-copy`: makes a working copy of the design files with a `SHA256SUMS`, reads each copy back, opens the originals only for reading and refuses a target inside the original, around it or not empty.
- Add the `oracle` command: compares what a tool says with a golden file check by check, by level, and writes the results file that the baseline and the gate read; a difference needs a class and a missing check counts as an error of the tool.
- Add the settings `corpus_extensions` and `corpus_head_bytes`.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.

## [0.0.1] - The base of the repository

- **The base that every repository of the suite has:** the manifest, the README files in eight languages, this changelog, the CI workflow, the issue and pull-request templates, and the shared checks of EH3D-DOCS (the repository check and the drawers of the two README pictures).
- **A planned project, described honestly:** the scope, the requirements (all planned), the relations with other repositories, the threat model, the decisions that apply and the rules for writing code are in `docs/`; there is no code yet.
