# One project through five programs

The files of `tests/data/flow` follow one example project, the box of PHOENIX-CAD in two revisions, through five programs of the suite. Each program reads what the one before wrote, and the tests of each repository (`tests/flow.rs`) produce their own step from those files and compare it byte for byte with the file that the next one reads. The reports of the board tool and the figures of the reference are written by hand: they show the formats, not a real check of a real design.

| Step | Program | Reads | Writes |
|---|---|---|---|
| 1 | EH3D-DESIGN-HISTORY | `box-r1.eh3d`, `box-r2.eh3d` | `history.json` |
| 2 | EH3D-DESIGN-VERIFIER | `history.json`, the reports of the board tool | `results-r1.json`, `report-r1.json` and the same of `r2` |
| 3 | EH3D-DESIGN-EXPLORER | `report-r1.json`, `report-r2.json`, `study.json` | `study-collected.json` |
| 4 | EH3D-VALIDATION-LAB | `study-collected.json`, `golden.tsv` | `observed.tsv`, `results.tsv`, `baseline.json`, `gate.json` |
| 5 | EH3D-PROJECT-PASSPORT | `box-r2.eh3d` (as `box.eh3d`), `history.json`, `report-r2.json`, `gate.json` | `passport.json` |

## The commands

```
eh3d-design-history record - box-r1.eh3d --name r1 --out history-r1.json
eh3d-design-history record box-r1.eh3d box-r2.eh3d --history history-r1.json --name r2 --out history.json

eh3d-design-verifier gather --history history.json --state r1 box example-rules-1 report-schematic.json report-board.json report-rules-r1.json manufacturing=report-manufacturing.json > results-r1.json
eh3d-design-verifier report --json results-r1.json > report-r1.json
eh3d-design-verifier gather --history history.json --state r2 box example-rules-1 report-schematic.json report-board.json report-rules-r2.json manufacturing=report-manufacturing.json > results-r2.json
eh3d-design-verifier report --json results-r2.json > report-r2.json

eh3d-design-explorer figures r1 report-r1.json > figures-r1.json
eh3d-design-explorer figures r2 report-r2.json > figures-r2.json
eh3d-design-explorer collect study.json figures-r1.json figures-r2.json > study-collected.json

eh3d-validation-lab observed L3 study-collected.json > observed.tsv
eh3d-validation-lab oracle golden.tsv observed.tsv > results.tsv
eh3d-validation-lab baseline results.tsv > baseline.json
eh3d-validation-lab gate baseline.json results.tsv > gate.json

eh3d-project-passport from-project . box.eh3d --history history.json --check design-verifier=report-r2.json --check validation-lab=gate.json > passport.json
eh3d-project-passport verify passport.json .
```

A command that finds a failure says so with its exit code: the report of `r1` ends with 1, because its board has a confirmed error.
