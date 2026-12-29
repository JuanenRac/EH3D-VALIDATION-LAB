<!-- =============================================================================
EH3D-VALIDATION-LAB
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_VALIDATION_LAB_BANNER.svg" alt="EH3D-VALIDATION-LAB banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-VALIDATION-LAB

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | 🇯🇵 <b>日本語</b> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-VALIDATION-LAB：PHOENIX ファミリーのテスト環境：冗長コピーを持つ基準ファイルのマニフェスト、分類された失敗、そして測定済みの率が下がらないことを保証するゲート。初期段階のコード。

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust%20%2B%20Python-blue.svg" alt="Rust and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-262-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**正直さの確認 - 今日実際に動くもの：** 小さな Rust ライブラリとコマンドラインで、基準ファイル群のチェックサム マニフェストを書き出して冗長コピーと照合し、すべての失敗に分類を必須とする結果ファイルを読み、ゲートによって実行結果をベースラインと比較します。独自のテストが 258 件あり、コンピューター上で通っています。使われたのは自身のテストが作ったデータだけで、実際のコーパスや実際の基準ファイル群では一度も使われていません。設計ファイルは読まず、参照ツールは実行せず、設計ツールの出力を自分で取り込むこともまだしません。基準ファイルとの比較（`oracle`）は、基準ファイルと観測ファイルに書かれた値を検査ごとに比較します。不変条件のテストは存在せず、ケース縮小ツール（`reduce`）と `anonymise` は自身のテストが作ったケースでしか動かしていません。また、壊れたコピーに残る無傷のファイルから新しいきれいなコピーを作り（`rebuild`）、ゲートの結果をスイートの 8 言語の文書として書き出せます（`gate-report --lang`）。`observed` は、設計エクスプローラーのスタディの数値を、`oracle` が読む観測ファイルに変換します。

---

> **安全性とセキュリティの現状：** このリポジトリは最初の段階で、安全装置ではありません。ここに書かれたことが、機械とそのコントローラーの上限、インターロック、非常停止の代わりになることはありません。

## 📋 ひと目で

| | |
|---|---|
| バージョン | `0.1.0` |
| 成熟度 | 足場 |
| テスト | 262 |
| 技術スタック | Rust, Python 3.10+ |
| 実機での動作 | まだハードウェアでは実行していません |

**移動先：** [概要](#-概要) · [アーキテクチャ](#-アーキテクチャ) · [クイックスタート](#-クイックスタート) · [テスト](#-テスト) · [リポジトリの構成](#-リポジトリの構成) · [関連プロジェクト](#-関連プロジェクト)

## 🚦 プロジェクトの状況

各行はこのリポジトリの一部分で、信号は今日どこまで進んでいるかを示します。計画ではなく、リポジトリが示せるもの（テスト、ビルド、実行）に基づいて書かれています。

🟢 完了・検証済み · 🟡 動作する（既知の制限あり） · 🟠 一部のみ、または未検証 · 🔴 未実装または動作しない

| 領域 | 状態 | ここでの意味 |
|---|---|---|
| リポジトリ チェック | 🟡 | リポジトリ チェック、画像のチェック、基盤の 3 件のテストは CI で実行され、通っています。 |
| テスト | 🟡 | Rust コードの 259 件のテストと基盤の 3 件のテストは、コンピューター上で通っています。テスト自身が作ったデータだけを使っており、実際のコーパスで実行したものはありません。意図的に故障させたコピー（ビットの変更、ファイルの欠落、余分なファイル、ファイルの代わりのフォルダー）を持つ模擬基準ファイル群と、悪化し、ケースを失い、切れた結果を返す模擬ツールを含みます。 シード値から作る合成コーパスに対してすべてのコーパスコマンドを実行するテストがあります。実際の設計ファイルは読みません。 |
| 実機 | 🟠 | どの機械やボードでも実行していません。ここにあるものは、ハードウェア上で試していません。 |
| 計画中の機能 | 🟠 | 作成済み：基準ファイル群のマニフェスト、コピーの照合、分類された結果、基準ファイルとの比較、ゲート。未作成：不変条件のテスト、そして設計ツールの読み取り部を待つ実プロジェクトの縮小。 |
| 要件 | 🟠 | 57 件の要件のうち、50 件は実装済み、5 件はプロトタイプ、2 件は計画段階です。検証済みのものはなく、すべてテストが作ったデータでしか動かしていません。 |

## 🎯 概要

* **現在あるもの：** ウィンドウを持たないライブラリとコマンドライン。基準ファイル群の `SHA256SUMS` マニフェストを書き出して冗長コピーと照合し、すべての失敗が 3 つの分類のいずれかを持つ結果ファイルを読み、実行結果をベースラインと比較します（各レベルの測定済みの率は下がってはなりません）。レポートに出るのはハッシュ、レベル、分類、件数だけです。`oracle` コマンドは観測ファイルを基準ファイルと検査ごとに比較し、結果ファイルを書き出します。 ケースの匿名化も行います（`anonymise`）：保持リストの語を除くすべての語と数値が中立的なものに置き換えられ、外に出してはいけない名前のリストがあるとき、まだ残っていれば何も出力しません。失敗するケースを小さくする縮小（デルタデバッグ）は `reduce` コマンドで、利用者が指定したプログラムに問い合わせます。`observed` は、設計エクスプローラーのスタディの数値を、`oracle` が読む観測ファイルに変換します。
* **計画中：** ケースがまだ失敗するかを答える設計ツールの読み取り部、設計モデルの不変条件に名前を付けたテスト、そして必要に応じてサーバー タスクの種類。これらはまだ何も存在しません。

## 🧩 EH3D での役割

EH3D-VALIDATION-LAB は EH3D Fabrication Suite の PHOENIX ファミリーの一部です。何をするか、まだ何をしないか、要件、他のリポジトリとの関係は `docs/` フォルダーに書かれています。

## 🏛️ アーキテクチャ

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-VALIDATION-LAB のアーキテクチャ：誰が使い、何を持ち、何に依存するか" width="100%">
</p>

このリポジトリの各部分の関係：誰が使い、何を持ち、何に依存するか。図は `docs/architecture.json` から描かれ、コードと照合されます。

## 🚀 クイックスタート

チェックには Python 3.10 以降、コードには Rust ツールチェーンが必要です。リポジトリ EH3D-COMMON をこのリポジトリの隣にクローンしておく必要があります。共有クレートはそこからパスで取り込みます。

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

## 🧪 テスト

コードには 259 件のテスト（`cargo test`）、基盤には 3 件のテスト（`python -I -m unittest discover -s tools -p "test_*.py"`）があり、すべてコンピューター上で通っています。CI は、リポジトリ チェック、画像のチェック、基盤のテストに加え、Rust コードについては書式チェック、警告をエラーとする clippy、そしてテストを Linux と Windows で実行します。

## 🏗️ ビルドとリリース

バージョンは `VERSION` ファイルと `eh3d.project.json` にあり、各バージョンには [CHANGELOG.md](CHANGELOG.md) の項目があります。`cargo build --release` でライブラリと `eh3d-validation-lab` プログラムをビルドし、リリースは GitHub で公開されます。

## 📂 リポジトリの構成

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-VALIDATION-LAB のリポジトリ構成" width="100%">
</p>

<details>
<summary>ツリーのテキスト版</summary>

```text
EH3D-VALIDATION-LAB/
├── docs/
│   ├── architecture.json structure.json         2 つの図のデータ
│   ├── SCOPE.md REQUIREMENTS.md                 範囲と、要件一覧およびそれぞれのテスト
│   ├── DEPENDENCIES.md THREAT_MODEL.md          他のリポジトリとの関係と脅威モデル
│   ├── DECISIONS.md STATUS.md                   適用される決定事項と正直な状況
│   ├── NOT_YET.md RULES.md                      後回しにしたアイデアとコードの記述規則
│   ├── SUITE_FLOW.md                            5 つのプログラムを通る 1 つの例
│   └── adr/                                     承認された決定の記録
├── AGENTS.md                                    リポジトリを変更する人のための規則
├── deny.toml                                    依存関係のライセンスと勧告の方針
├── src/                                         ライブラリとコマンドライン
├── tests/                                       テスト（要件とプログラム間の流れを含む）
├── config/                                      設定ファイル（調整する値はすべてここ）
├── Cargo.toml Cargo.lock                        Rust パッケージと固定された依存関係
├── rust-toolchain.toml                          固定されたRustツールチェーン
├── tools/                                       リポジトリ チェック、そのテスト、画像のツール
├── images/                                      バナーとアーキテクチャ・リポジトリ構成の図
├── .github/                                     CI とダッシュボードのワークフロー、Issue と PR のテンプレート
├── eh3d.project.json                            マニフェスト：バージョン、役割、成熟度、ビルドコマンド
├── VERSION                                      リポジトリのバージョン
├── CHANGELOG.md                                 各バージョンの変更点
├── SECURITY.md SUPPORT.md                       脆弱性の報告方法と問い合わせ先
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   貢献方法、行動規範、ライセンス
```

</details>

## 🗺️ ロードマップと既知の制限

**現在の既知の制限**

* 初期段階のコード：自身のテストが作ったデータでしか動かしておらず、実際のコーパスや実際の基準ファイル群では一度も使っていません。
* コピーが同じバイト列を持つことは確認しますが、別々の媒体に置くのは所有者の役目です。
* 不変条件のテストは書かれておらず、ケース縮小ツールは自身のテストが作ったケースでしか動かしていません。

**次のステップ**

* このプロジェクトが依存する契約が承認されたら、不変条件のテストを書きます（`docs/DEPENDENCIES.md` を参照）。

## 🌍 言語

README とテキストは、英語、スペイン語、フランス語、イタリア語、ドイツ語、中国語、日本語、ヨーロッパポルトガル語で提供されています。

## 🔗 関連プロジェクト

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS)：スイートの地図、アーキテクチャ、規約、共有チェック
* 計画中の関係（未構築）（[EH3D-PHOENIX-PCB](https://github.com/JuanenRac/EH3D-PHOENIX-PCB), [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON), [EH3D-LAB-BRIDGE](https://github.com/JuanenRac/EH3D-LAB-BRIDGE)）：[docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) を参照

## 📚 ドキュメント

* [スイートの規約](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [変更履歴](CHANGELOG.md)
* [スコープ](docs/SCOPE.md)： このプログラムの目的、行わないこと、決して判断しないこと。
* [要件](docs/REQUIREMENTS.md)： 機能の一覧、それぞれの状態、それを示すテスト。
* [状況](docs/STATUS.md)： 存在するもの、足りないもの、まだ未決のこと。
* [まだ対象外](docs/NOT_YET.md)： このバージョンに含めなかった良いアイデア。
* [プログラム間の流れ](docs/SUITE_FLOW.md)： 1 つの例のプロジェクトがスイートの 5 つのプログラムを順に通る流れ。
* [リポジトリ変更の規則](AGENTS.md)： リポジトリを変更する人のための規則。

## 🤝 コントリビュートとコミュニティ

* プル リクエストの前に `python -I tools/ci_validate.py` と基盤のテストを実行してください。すべて通る必要があります。[CONTRIBUTING.md](CONTRIBUTING.md) と[行動規範](CODE_OF_CONDUCT.md)を参照してください。
* README は 8 言語あります。文章を変更するときは 8 つのファイルすべてを変更し、2 つの図は `docs/architecture.json` と `docs/structure.json` から `tools/make_architecture.py` と `tools/make_structure.py` で描画します。
* 脆弱性は非公開で報告してください：[SECURITY.md](SECURITY.md)。質問、アイデア、報告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 ライセンス

ソフトウェア：GPL-3.0-or-later。[LICENSE](LICENSE) を参照。スイートのハードウェア設計には CERN OHL-S を使います。
