//! Port of the neologdn test suite.
//!
//! Source: <https://github.com/ikegami-yukino/neologdn> `test_neologdn.py`
//! at version 0.5.6 (Apache-2.0). Every assertion from the upstream file is
//! ported below, in the same order, against `preset::neologdn()` and
//! `symbol::shorten_repeat`. Cases affected by intentional divergences carry a
//! `DIVERGENCE` comment and assert *our* behavior next to the upstream
//! expectation; the full divergence list lives in NEOLOGDN_COMPAT.md.

use text_normalizer_jp::preset;
use text_normalizer_jp::symbol::shorten_repeat;

fn normalize(s: &str) -> String {
    preset::neologdn().apply(s)
}

/// Upstream `test_normalize` — all 21 assertions.
#[test]
fn test_normalize() {
    assert_eq!(normalize("０"), "0");
    assert_eq!(normalize("ﾊﾝｶｸ"), "ハンカク");
    assert_eq!(normalize("o₋o"), "o-o");
    assert_eq!(normalize("majika━"), "majikaー");
    assert_eq!(normalize("わ〰い"), "わい");
    assert_eq!(normalize("スーパーーーー"), "スーパー");
    assert_eq!(normalize("!#"), "!#");
    assert_eq!(normalize("ゼンカク　スペース"), "ゼンカクスペース");
    assert_eq!(normalize("お             お"), "おお");
    assert_eq!(normalize("      おお"), "おお");
    assert_eq!(normalize("おお      "), "おお");
    assert_eq!(
        normalize("検索 エンジン 自作 入門 を 買い ました!!!"),
        "検索エンジン自作入門を買いました!!!"
    );
    assert_eq!(normalize("アルゴリズム C"), "アルゴリズムC");
    assert_eq!(
        normalize("　　　ＰＲＭＬ　　副　読　本　　　"),
        "PRML副読本"
    );
    assert_eq!(normalize("Coding the Matrix"), "Coding the Matrix");
    assert_eq!(
        normalize("南アルプスの　天然水　Ｓｐａｒｋｉｎｇ　Ｌｅｍｏｎ　レモン一絞り"),
        "南アルプスの天然水Sparking Lemonレモン一絞り"
    );
    assert_eq!(
        normalize("南アルプスの　天然水-　Ｓｐａｒｋｉｎｇ*　Ｌｅｍｏｎ+　レモン一絞り"),
        "南アルプスの天然水- Sparking*Lemon+レモン一絞り"
    );
    assert_eq!(normalize("ﾊﾟﾊﾟ"), "パパ");
    assert_eq!(normalize("a˗֊‐‑‒–⁃⁻₋−"), "a-");
    assert_eq!(normalize("あ﹣－ｰ—―─━ー"), "あー");
    assert_eq!(normalize("チルダ~∼∾〜〰～"), "チルダ");
    assert_eq!(normalize("う゛ほﾟ"), "ゔぽ");
}

/// Upstream `test_shorten_repeat` — all 6 assertions, exact port.
#[test]
fn test_shorten_repeat() {
    assert_eq!(
        shorten_repeat("うまああああああああああああい", 7, 0),
        "うまあああああああい"
    );
    assert_eq!(
        shorten_repeat("かわいいいいいるい", 6, 0),
        "かわいいいいいるい"
    );
    assert_eq!(shorten_repeat("オラオラオラオラーッ", 2, 0), "オラオラーッ");
    assert_eq!(shorten_repeat("無駄無駄無駄無駄ァ", 1, 0), "無駄ァ");
    assert_eq!(
        shorten_repeat(
            "隣の客はよく柿食う客だ、隣の客はよく柿食う客だ、隣の客はよく柿食う客だ、言えた！",
            1,
            0
        ),
        "隣の客はよく柿食う客だ、言えた！"
    );
    assert_eq!(
        shorten_repeat(
            "隣の客はよく柿食う客だ、隣の客はよく柿食う客だ、隣の客はよく柿食う客だ、言えた！",
            1,
            11
        ),
        "隣の客はよく柿食う客だ、隣の客はよく柿食う客だ、隣の客はよく柿食う客だ、言えた！"
    );
}

/// Upstream `test_suppress_removal_of_spaces_between_Japanese`
/// (`remove_space=False` → [`preset::neologdn_keep_spaces`]).
#[test]
fn test_suppress_removal_of_spaces_between_japanese() {
    assert_eq!(preset::neologdn_keep_spaces().apply("巴 マミ"), "巴 マミ");
}

/// Upstream `test_handling_tilde`. The default (`tilde='remove'`) is the
/// preset; `normalize_zenkaku` maps to `wave_dash_unify`; `ignore` means "don't
/// add a tilde op". `tilde='normalize'` (→ ASCII `~`) is not provided
/// (DIVERGENCE: no use case on our side; see NEOLOGDN_COMPAT.md).
#[test]
fn test_handling_tilde() {
    use text_normalizer_jp::Normalizer;

    // tilde='normalize_zenkaku': '1467~1487年' → '1467〜1487年'
    assert_eq!(
        Normalizer::new().wave_dash_unify().apply("1467~1487年"),
        "1467〜1487年"
    );
    // tilde='ignore': そのまま
    assert_eq!(Normalizer::new().apply("1467〜1487年"), "1467〜1487年");
    // tilde='remove'（既定）
    assert_eq!(normalize("1467〜1487年"), "14671487年");
}

/// Upstream `test_tilde_boundary_handling`.
#[test]
fn test_tilde_boundary_handling() {
    assert_eq!(normalize("A ˗あ"), "A -あ");
    assert_eq!(normalize("A ーあ"), "A ーあ");
    // tilde='normalize_zenkaku' 相当: 'A ~あ' → 'A 〜あ'
    {
        use text_normalizer_jp::Normalizer;
        assert_eq!(Normalizer::new().wave_dash_unify().apply("A ~あ"), "A 〜あ");
    }
    assert_eq!(normalize("A ～あ"), "Aあ");
}

/// Not in the upstream suite: the intentional divergences, asserted so the
/// difference is pinned down rather than implied.
#[test]
fn divergences_pinned() {
    // 1. かな直後の HYPHENS は ー になる（neologdn: 'ス-パ-'）
    assert_eq!(normalize("ス−パ−"), "スーパー");
    // 2. ¥ は \ に変換しない（neologdn: '\\1000'）
    assert_eq!(normalize("¥1000"), "¥1000");
    // 3. 孤立した濁点は全角に寄せる（neologdn: 'あﾞ'）
    assert_eq!(normalize("あ゛"), "あ゛");
    // 4. ひらがな全行の濁点合成（neologdn: 'かﾞ'）
    assert_eq!(normalize("か゛"), "が");
}
