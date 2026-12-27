//! 集合の組・条件・判定の残り: 組のまま量化した文・多面体でない集合と開いた集合の上の最大・連続の成分が 2 つ以上の直積・
//! 範囲を省いた成分の番号・番号つきの関数と集合の族の主張・倍精度を超える値の真偽・$\mathbb C^2$ の空集合・導集合。
//!
//! 行と答えは `tests/data/set_pairs_rest.tsv`（正しい主張と、間違えた主張の対。答えは手計算）。新しく打った行（`latexToSetText`）と、
//! 保存した行（`latexToText`）の両方の文がある（保存した行では $\{0,1\}$ と $(0,1)$ が同じ文になるので、どちらとも読める行は新しい行だけ）

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use sets::Sets;

const TABLE: &str = include_str!("data/set_pairs_rest.tsv");

/// 種類の文と、図の注（誤りなら、誤りの文）
fn seen(s: &Sets, row: &str) -> String {
    match s.read(row) {
        Err(e) => e,
        Ok(kind) => match s.plot(row) {
            Ok(Plot::Scene(p)) => format!("{kind} {}", p.notes.join(" ")),
            _ => kind,
        },
    }
}

/// 組 `group` の行を全部調べる
#[track_caller]
fn check(group: &str) {
    let mut wrong = Vec::new();
    let mut count = 0;
    for line in TABLE.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let [g, form, want, text] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("表の形が違う: {line}") };
        if g.trim_end_matches('!') != group {
            continue;
        }
        count += 1;
        let mut s = Sets::new();
        if form == "新" {
            s = s.set("line=true");
        }
        let mut rows: Vec<&str> = text.split(" ; ").collect();
        let row = rows.pop().unwrap();
        for r in rows {
            s = match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
                Some((n, v)) => s.slider(&n.replace('_', ""), v.parse().unwrap()),
                None => s.def(r),
            };
        }
        let want = match want {
            "真" => "成り立つ（真）",
            "偽" => "成り立たない（偽）",
            w => w,
        };
        let got = seen(&s, row);
        if !got.contains(want) {
            wrong.push(format!("{text}（{form}）\n    {want} のはず: {got}"));
        }
    }
    assert!(count > 5, "{group} の行が少ない: {count}");
    assert!(wrong.is_empty(), "{count} 行のうち {} 行が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn sentences_over_pairs() {
    check("pairs");
}

/// 円板・楕円・球面・開いた箱の上の 1 次式。双対ノルム $\max_{x^\top Qx\le1}c\cdot x=\sqrt{c^\top Q^{-1}c}$ で手計算
#[test]
fn largest_values_on_round_and_open_sets() {
    check("best");
}

/// $k=\sum x_i$ ごとに $y+z=2-k$（$[0,1]\times[0,2]$ の中）: k = 0・1 で線分、2 で 1 点、3 で空
#[test]
fn several_moving_components() {
    check("split");
}

#[test]
fn indices_without_a_range() {
    check("index");
}

#[test]
fn claims_about_numbered_functions() {
    check("family");
}

#[test]
fn members_of_numbered_sets() {
    check("named");
}

#[test]
fn truth_beyond_the_range_of_doubles() {
    check("range");
}

#[test]
fn exponentials_have_no_zero() {
    check("complex");
}

#[test]
fn derived_sets() {
    check("derived");
}

/// 保存した行の `X=(0,1)^(4)` は $\{0,1\}^4$ かもしれないので、開いた箱と読まない
#[test]
fn a_saved_list_is_not_an_open_box() {
    let k = Sets::new().read("X=(0,1)^(4)");
    assert!(k.is_err(), "{k:?}");
}

/// 傾いた楕円の上の最大は $\frac2{\sqrt3}$。1 次でない縁（$x_1^2\le x_2\le1$）も、縁に沿って登り切る（前は 0.3 % 小さく止まることがあった）
#[test]
fn the_search_follows_a_curved_edge() {
    let s = Sets::new().set("line=true").def("D= ⦃x∣(x∈[-∞,∞]×[-∞,∞])∧(abs(x_1)^(3)+ abs(x_2)^(3)<=1)⦄");
    // max x₁ + x₂ = 2^{2/3}（ヘルダーの不等式）: 1e-7 だけ上と下
    for (row, want) in [("@choicemax(x∈D) (1,1)*x<1.5874012", "真"), ("@choicemax(x∈D) (1,1)*x>1.5874009", "真"), ("@choicemax(x∈D) (1,1)*x>1.5874012", "偽")] {
        let k = s.read(row).unwrap();
        assert!(k.contains(&format!("（{want}）")), "{row}: {k}");
    }
}

/// 名前の無い番号・別の文字で書いても同じ
#[test]
fn letters_do_not_matter() {
    let s = Sets::new().set("line=true").slider("n", 4.0);
    for (x, i) in [("x", "i"), ("v", "j"), ("p", "k")] {
        let k = s.read(&format!("{{count}} (⦃{x}∣({x}∈⦃0,1⦄^(n))∧(@choicemax({i}) {x}_({i})=1)⦄)=15")).unwrap();
        assert!(k.contains("（真）"), "{x} {i}: {k}");
    }
    // スライダー n を動かすと、数も変わる
    let k = s.slider("n", 6.0).read("{count} (⦃x∣(x∈⦃0,1⦄^(n))∧(@choicemax(i) x_(i)=1)⦄)=63").unwrap();
    assert!(k.contains("（真）"), "{k}");
}
