# text-normalizer-jp

[![crates.io](https://img.shields.io/crates/v/text-normalizer-jp.svg)](https://crates.io/crates/text-normalizer-jp)
[![docs.rs](https://img.shields.io/docsrs/text-normalizer-jp)](https://docs.rs/text-normalizer-jp)
[![license](https://img.shields.io/crates/l/text-normalizer-jp.svg)](LICENSE)

English README: [README.md](README.md)

Rust 製の日本語テキスト正規化ライブラリです。NLP パイプラインで
[neologdn](https://github.com/ikegami-yukino/neologdn) が担っている位置
——トークナイザに渡す前のクリーニング——を Rust で行います。

- **依存クレートゼロ・正規表現なし・panic する経路なし。** 変換テーブルは
  クレートに同梱され、ビルド時に外部から何も取得しません。
- 形態素解析器（Lindera / Vibrato / sudachi.rs）の**前段**として設計:
  クリーニング → 正規化 → マスキング、そのあと形態素解析へ渡します。
- ビルダー API。宣言した順に処理が実行されます。

## こんな用途に

- 全角・半角の統一（全角英数 `１２３ＡＢＣ` → `123ABC`、半角カナ `ｶﾞｷﾞ` → `ガギ`。濁点の合成つき）
- 検索インデックスや突合キーの正規化（表記ゆれの吸収、重複データの検出）
- LLM / RAG 向けコーパスの前処理（見えない文字の除去、HTML タグ除去、URL・メールアドレスのマスク）
- 漢数字からアラビア数字への変換（`二十三` → `23`、`一万二千` → `12000`）
- neologdn 互換の前処理を Rust でやりたいとき

## インストール

```sh
cargo add text-normalizer-jp
```

`html` / `mask` フィーチャーを使う場合:

```sh
cargo add text-normalizer-jp --features html,mask
```

## 使い方

```rust
use text_normalizer_jp::Normalizer;

let n = Normalizer::new()
    .kana_fullwidth()   // ｶﾞｷﾞ → ガギ
    .ascii_halfwidth()  // １２３ＡＢＣ → 123ABC
    .space_unify()
    .space_collapse();
assert_eq!(n.apply("１２３ＡＢＣ　ｶﾞｷﾞ"), "123ABC ガギ");
```

プリセットを使う場合:

```rust
use text_normalizer_jp::preset;

let n = preset::neologdn();
assert_eq!(n.apply("ＰＲＭＬ　　副　読　本"), "PRML副読本");
assert_eq!(n.apply("Coding the Matrix"), "Coding the Matrix");
```

## 処理一覧

| 分類 | 処理 |
|---|---|
| 幅（全角・半角） | `ascii_halfwidth` `digits_halfwidth` `kana_fullwidth`（濁点合成: `ｶ`+`ﾞ`→`ガ`） |
| スペース・改行 | `space_unify` `space_collapse` `newline_unify` `newline_collapse` `newline_collapse_all` `trim_lines` `ja_space_remove` `ja_space_remove_aggressive` |
| 記号 | `hyphen_unify`（前後の文字を見て判定） `wave_dash_unify` `tilde_remove` `prolonged_sound_unify` `prolonged_sound_collapse` `repeat_suppress(n)` |
| 数字 | `kanji_numeral_to_arabic`（位取り対応） `digit_comma_remove` |
| クリーニング | `invisible_remove`（ゼロ幅文字・BOM・異体字セレクタ・C0/C1 制御文字） `ascii_lowercase` |
| ユーザー辞書 | `with_replacements(&[(from, to)])` |
| HTML（feature `html`） | `html_detect` `html_strip` |
| マスキング（feature `mask`） | `url_mask` `email_mask` `mention_remove` `hashtag_remove` `phone_mask` |

### 前後の文字を見るダッシュ統一

ダッシュに似た文字は、**かなの直後なら `ー`**（長音は直前の音を伸ばす文字だから）、
それ以外は文字の素性で決めます——ハイフン形（`˗ ֊ ‐ ‑ ‒ – ⁃ ⁻ ₋ −`）は `-`、
長音形（`﹣ － ｰ — ― ─ ━`）は `ー`。連続は neologdn と同様 1 つに潰します。
一律の置換だと `ス−パ−` が `ス-パ-` になってしまいますが、この処理では `スーパー`
になり、`03−1234` は `03-1234`、`majika━` は `majikaー` のままです。

### 位取りつきの漢数字変換

`二十三`→`23`、`百五`→`105`、`一万二千`→`12000`、`二〇二五`→`2025`、`〇`→`0`。
1文字ずつ置き換える素朴な方法では `2十3` になってしまいますが、これは位取りを
解釈する本物のパーサです。ただし**変換に徹する**ため、地名は守られません
（`四日市`→`4日市`）。住所や数量など、**どのフィールドに掛けるか**は呼び出し側で
決めてください。形の崩れた並びや桁あふれする並びはそのまま残します。

### neologdn 互換

`preset::neologdn()` の対象は **neologdn 0.5.6**（既定オプション）です。本家の
テストスイートは全量移植済みで（`tests/neologdn_compat.rs`）、そのまま全て通ります。
本家テストに無い端の挙動も PyPI の実物と突き合わせて確認しました。意図的に変えて
いる箇所——上記のかな文脈ダッシュ・`¥`→`\` の JIS 遺産変換をしない・孤立濁点は
全角に寄せる・ひらがな全行の濁点合成——は理由つきで
[NEOLOGDN_COMPAT.md](NEOLOGDN_COMPAT.md) にまとめています。

オプション対応: `repeat=n` → `.repeat_suppress(n)`、`remove_space=False` →
`preset::neologdn_keep_spaces()`、`tilde='normalize_zenkaku'` → `.wave_dash_unify()`。

## プリセット

| プリセット | 用途 |
|---|---|
| `preset::free_text()` | ユーザー入力テキストの安全な汎用クリーニング |
| `preset::search_key()` | 検索・重複排除用キーの生成（小文字化・スペース除去まで踏み込む） |
| `preset::neologdn()` | NLP 前処理向けの neologdn 0.5.6 互換パイプライン |
| `preset::neologdn_keep_spaces()` | 同上・`remove_space=False` 相当 |

## フィーチャーフラグ

- `html` — `html_detect` / `html_strip`。閉じたタグだけを HTML と判定
  （`a < b` のような裸の `<` は HTML 扱いしない）、実体参照のデコード、
  `<script>` / `<style>` の中身は破棄。
- `mask` — URL・メールアドレス・`@メンション`・`#ハッシュタグ`・日本の電話番号を
  ルールベースで検出。コーパスのクリーニング向けで、NER 水準の個人情報マスクでは
  **ありません**。

## やらないこと

- ローマ字 ⇔ かなの変換（それは翻字であって正規化ではないため）
- 形態素解析が必要な処理（読みの推定、地名の保護）
- 文分割、重複排除（MinHash 等）、NER ベースの個人情報マスク
- 深い字形の変換（旧字体、IVS）——それは
  [yosina](https://crates.io/crates/yosina) の領域
- 完全な NFC / NFD —— unicode-normalization を使ってください

## ライセンス

[MIT](LICENSE)
