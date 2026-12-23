// =============================================================================
// EH3D-VALIDATION-LAB - src/gate_report.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The result of the gate written as a document a person can read, in the eight languages of the suite. Like the report it comes from, it carries only the
//! hashes of the cases, levels, classes and counts.

use crate::gate::GateReport;
use eh3d_i18n::{fill, Lang, COUNT};

type Text = [&'static str; COUNT];

const TITLE: Text = [
    "Regression gate",
    "Puerta de regresión",
    "Regressionsschranke",
    "Barrière de régression",
    "Sbarramento di regressione",
    "回帰ゲート",
    "回归门禁",
    "Barreira de regressão",
];
const PASSED: Text = [
    "Result: passed",
    "Resultado: superada",
    "Ergebnis: bestanden",
    "Résultat : réussie",
    "Risultato: superato",
    "結果: 合格",
    "结果：通过",
    "Resultado: aprovada",
];
const FAILED: Text = [
    "Result: failed",
    "Resultado: no superada",
    "Ergebnis: nicht bestanden",
    "Résultat : échec",
    "Risultato: non superato",
    "結果: 不合格",
    "结果：未通过",
    "Resultado: reprovada",
];
const RATES: Text = [
    "Rate of each level",
    "Tasa de cada nivel",
    "Quote jeder Stufe",
    "Taux de chaque niveau",
    "Tasso di ogni livello",
    "各レベルの率",
    "各级别的通过率",
    "Taxa de cada nível",
];
const COLUMNS: Text = [
    "| Level | Before | Now | Dropped |",
    "| Nivel | Antes | Ahora | Ha bajado |",
    "| Stufe | Vorher | Jetzt | Gesunken |",
    "| Niveau | Avant | Maintenant | En baisse |",
    "| Livello | Prima | Ora | Sceso |",
    "| レベル | 以前 | 現在 | 低下 |",
    "| 级别 | 之前 | 现在 | 下降 |",
    "| Nível | Antes | Agora | Desceu |",
];
const YES: Text = ["yes", "sí", "ja", "oui", "sì", "はい", "是", "sim"];
const NO: Text = ["no", "no", "nein", "non", "no", "いいえ", "否", "não"];
const NEW_FAILURES: Text = [
    "Cases that passed before and fail now: {0}",
    "Casos que antes pasaban y ahora fallan: {0}",
    "Fälle, die früher bestanden und jetzt fehlschlagen: {0}",
    "Cas qui réussissaient et échouent maintenant : {0}",
    "Casi che prima passavano e ora falliscono: {0}",
    "以前は合格で現在は不合格のケース: {0}",
    "以前通过、现在失败的用例：{0}",
    "Casos que passavam e agora falham: {0}",
];
const MISSING: Text = [
    "Cases of the baseline that are missing: {0}",
    "Casos de la referencia que faltan: {0}",
    "Fehlende Fälle der Referenz: {0}",
    "Cas de la référence manquants : {0}",
    "Casi del riferimento mancanti: {0}",
    "基準にあって今回ないケース: {0}",
    "基线中缺失的用例：{0}",
    "Casos da referência em falta: {0}",
];
const CLASSES: Text = [
    "Failures of this run by class",
    "Fallos de esta ejecución por clase",
    "Fehler dieses Laufs nach Klasse",
    "Échecs de cette exécution par classe",
    "Guasti di questa esecuzione per classe",
    "今回の失敗の分類別件数",
    "本次运行的失败分类",
    "Falhas desta execução por classe",
];
const NONE: Text = [
    "None.",
    "Ninguno.",
    "Keine.",
    "Aucun.",
    "Nessuno.",
    "ありません。",
    "无。",
    "Nenhum.",
];

#[cfg(test)]
const ALL_TEXTS: &[Text] = &[
    TITLE,
    PASSED,
    FAILED,
    RATES,
    COLUMNS,
    YES,
    NO,
    NEW_FAILURES,
    MISSING,
    CLASSES,
    NONE,
];

fn class_name(class: &crate::classify::FailureClass) -> &'static str {
    use crate::classify::FailureClass;
    match class {
        FailureClass::PhoenixError => "phoenix-error",
        FailureClass::FormatLimitation => "format-limitation",
        FailureClass::FileError => "file-error",
    }
}

/// The document of a gate in `lang`. The names of the classes are the ones of the results file, so they stay as they are.
pub fn render(report: &GateReport, lang: Lang) -> String {
    let say = |text: &Text| lang.pick(text).to_string();
    let count = |text: &Text, n: usize| fill(lang.pick(text), &[&n.to_string()]);
    let mut out = vec![
        format!("# {}", say(&TITLE)),
        String::new(),
        say(if report.passed { &PASSED } else { &FAILED }),
        String::new(),
        format!("## {}", say(&RATES)),
        String::new(),
        say(&COLUMNS),
        "|---|---|---|---|".to_string(),
    ];
    for level in &report.levels {
        out.push(format!(
            "| {} | {}/{} | {}/{} | {} |",
            level.level,
            level.baseline_passed,
            level.baseline_total,
            level.passed,
            level.total,
            say(if level.dropped { &YES } else { &NO })
        ));
    }
    out.push(String::new());
    out.push(format!(
        "## {}",
        count(&NEW_FAILURES, report.new_failures.len())
    ));
    out.push(String::new());
    out.extend(report.new_failures.iter().map(|f| {
        format!(
            "- `{}` {} {}",
            f.case.id,
            f.case.level,
            class_name(&f.class)
        )
    }));
    if report.new_failures.is_empty() {
        out.push(say(&NONE));
    }
    out.push(String::new());
    out.push(format!("## {}", count(&MISSING, report.missing.len())));
    out.push(String::new());
    out.extend(
        report
            .missing
            .iter()
            .map(|c| format!("- `{}` {}", c.id, c.level)),
    );
    if report.missing.is_empty() {
        out.push(say(&NONE));
    }
    out.push(String::new());
    out.push(format!("## {}", say(&CLASSES)));
    out.push(String::new());
    out.extend(
        report
            .failures_by_class
            .iter()
            .map(|(class, n)| format!("- {}: {n}", class_name(class))),
    );
    if report.failures_by_class.is_empty() {
        out.push(say(&NONE));
    }
    let mut text = out.join("\n");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::parse_results;
    use crate::config::Config;
    use crate::gate::{evaluate, Baseline};

    #[test]
    fn the_document_of_a_gate_is_written_in_every_language_without_a_case_name() {
        assert_eq!(eh3d_i18n::check_table(ALL_TEXTS), Ok(()));
        let config = Config::default();
        let before =
            parse_results("secret-board\tL1\tpass\nother-board\tL2\tpass\n", &config).unwrap();
        let now = parse_results("secret-board\tL1\tfail:phoenix-error\n", &config).unwrap();
        let report = evaluate(&Baseline::from_results(&before, &config), &now, &config);
        let mut seen = std::collections::BTreeSet::new();
        for lang in Lang::ALL {
            let text = render(&report, lang);
            assert!(
                !text.contains("secret") && !text.contains("other"),
                "{text}"
            );
            assert!(text.contains("| L1 | 1/1 | 0/1 |"), "{text}");
            assert!(text.contains("L1 phoenix-error"), "{text}");
            seen.insert(text);
        }
        assert_eq!(seen.len(), 8);
        assert!(render(&report, Lang::Es).contains("Resultado: no superada"));
    }
}
