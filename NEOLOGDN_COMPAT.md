# neologdn compatibility

`preset::neologdn()` targets **[neologdn](https://github.com/ikegami-yukino/neologdn) 0.5.6**
with its default options (`repeat=0, remove_space=True, tilde='remove'`).

- The upstream test suite (`test_neologdn.py`) is ported in full:
  [`tests/neologdn_compat.rs`](tests/neologdn_compat.rs). All ported assertions
  pass unmodified.
- Behavior was additionally cross-checked against the released `neologdn==0.5.6`
  wheel from PyPI, including edge cases not covered by the upstream tests.
- Option mapping: `repeat=n` → `.repeat_suppress(n)` /
  [`symbol::shorten_repeat`]; `remove_space=False` →
  `preset::neologdn_keep_spaces()`; `tilde='normalize_zenkaku'` →
  `.wave_dash_unify()`; `tilde='ignore'` → omit the tilde op.

## Intentional divergences

Each of these is a deliberate choice, not an oversight. Everything not listed
here matches neologdn 0.5.6.

| Input | neologdn 0.5.6 | text-normalizer-jp | Why |
|---|---|---|---|
| `ス−パ−` (U+2212 after kana) | `ス-パ-` | `スーパー` | A dash-like char right after kana is a prolonged sound. neologdn maps its HYPHENS set to `-` unconditionally, which corrupts words typed with the wrong dash. Choonpu-shaped chars (`majika━` → `majikaー`) behave identically in both. |
| `¥1000` (U+00A5) | `\1000` | `¥1000` | The `¥` → backslash mapping is a JIS X 0201 legacy artifact; applying it to modern UTF-8 text corrupts yen amounts. |
| `あ゛` (orphan mark) | `あﾞ` (halfwidth) | `あ゛` (fullwidth) | When a dakuten can't compose, we keep marks fullwidth, consistent with "halfwidth kana → fullwidth". neologdn converts fullwidth marks to halfwidth. |
| `か゛` (hiragana + mark) | `かﾞ` (no composition) | `が` | neologdn's composition table covers katakana rows plus `う` only. We compose all hiragana rows too — a superset. |
| `tilde='normalize'` (→ ASCII `~`) | supported | not provided | No use case for folding Japanese wave dashes *to* ASCII tilde on our side. `normalize_zenkaku` (→ `〜`) is provided as `wave_dash_unify`. |
| `é b` (space after non-ASCII Latin) | `éb` (removed) | `é b` (kept) | neologdn drops any space not following basic-Latin. Removing spaces inside non-Japanese text (French, German…) is collateral damage; we only remove spaces adjacent to Japanese. |
| `remove_space=False` fine points | keeps *all* space runs | collapses runs to one | `neologdn_keep_spaces()` still collapses runs — tidier, and the upstream test (`巴 マミ`) is unaffected. |

## Quirks ported faithfully (not divergences)

- A space right after `*` is always removed
  (`Sparking* Lemon` → `Sparking*Lemon`).
- `ー` as the *next* char never triggers space removal (`A ーあ` keeps its
  space), while `ー` as the *previous* char does (`ラー メン` → `ラーメン`).
- Dash runs collapse across literal `-` / `ー` (`a-−b` → `a-b`).
- `shorten_repeat`'s remaining-length bound `(len - i) / 2` means a short
  trailing repetition is left alone: `わははは` with threshold 2 stays
  `わははは` (verified against the PyPI wheel), while `わはははは` → `わはは`.
- `max_repeat_substr_length=0` means unlimited, and the default cap is 8.
