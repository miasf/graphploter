//! 検算 qa6: 集合・論理・整数・数え上げ・関係の答えを、Python の総当たり・端の厳密な計算・z3 の答えと突き合わせて見つけた違いと、
//! その根ごとの、正しい主張と少しだけ違う主張の対。式を大量に作る台本は `core/scripts/qa_logic/`（`run.sh 種 1組の数`）。
//!
//! `data/qa_logic.tsv`: 組 <TAB> 答え <TAB> 行（` ; ` 区切り。最後が調べる行、`$n=4` はスライダー）。
//! 答え: 真・偽／`=` 値（小数か分数）／`無` 値が無い／`文` 種類の文に入る字

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::{equation, generic, mesh};
use num_complex::Complex64;
use sets::Sets;

const TABLE: &str = include_str!("data/qa_logic.tsv");

/// 行の値（数の行だけ。無い・決められないは None）
fn value(rows: &[&str], sliders: &[(String, f64)], row: &str) -> Option<f64> {
    mesh::set_fixed_timing(true);
    let params: Params = sliders.iter().map(|(n, v)| (n.clone(), Complex64::new(*v, 0.0))).collect();
    let mut own = [row.to_string()];
    let _defs = generic::install(&rows.join("\n"), &mut own, &params).ok()?;
    let v = equation::eval_constant_with(&own[0], &params).ok()?.0;
    v.is_finite().then_some(v)
}

fn wrong(want: &str, line: &str) -> Option<String> {
    let mut rows: Vec<&str> = line.split(" ; ").collect();
    let row = rows.pop().unwrap();
    let (given, rows): (Vec<&str>, Vec<&str>) = rows.into_iter().partition(|r| r.starts_with('$'));
    let sliders: Vec<(String, f64)> = given.iter().map(|s| s[1..].split_once('=').map(|(n, v)| (n.to_string(), v.parse().unwrap())).unwrap()).collect();
    let mut s = Sets::new().set("line=true");
    for r in &rows {
        s = s.def(r);
    }
    for (n, v) in &sliders {
        s = s.slider(n, *v);
    }
    if let Some(v) = want.strip_prefix('=') {
        let v = v.split_once('/').map_or_else(|| v.parse::<f64>().unwrap(), |(a, b)| a.parse::<f64>().unwrap() / b.parse::<f64>().unwrap());
        let got = value(&rows, &sliders, row);
        return (!got.is_some_and(|g| (g - v).abs() <= 1e-9 * (1.0 + v.abs()))).then(|| format!("{got:?}"));
    }
    if want == "無" {
        return value(&rows, &sliders, row).map(|v| v.to_string());
    }
    let word = match want {
        "真" => "成り立つ（真）",
        "偽" => "成り立たない（偽）",
        w => w.strip_prefix('文').unwrap(),
    };
    match s.read(row) {
        Ok(k) if if want.starts_with('文') { k.contains(word) } else { k.starts_with(word) } => None,
        other => Some(format!("{other:?}")),
    }
}

#[track_caller]
fn check(group: &str) {
    let rows: Vec<(&str, &str)> = TABLE
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let [g, want, line] = l.split('\t').collect::<Vec<_>>()[..] else { panic!("表の形が違う: {l}") };
            (g == group).then_some((want, line))
        })
        .collect();
    assert!(rows.len() >= 4, "{group} の行が少ない: {}", rows.len());
    let bad: Vec<String> = rows.iter().filter_map(|(w, l)| wrong(w, l).map(|e| format!("{l}\n    答え {w}、出たもの {}", e.chars().take(300).collect::<String>()))).collect();
    assert!(bad.is_empty(), "{} 行のうち {} 行が違う:\n{}", rows.len(), bad.len(), bad.join("\n"));
}

macro_rules! groups {
    ($($name:ident $group:literal)*) => { $( #[test] fn $name() { check($group); } )* };
}

groups! {
    index_extremes "番号の最大最小"
    maxima_over_subsets "部分集合の最大"
    images_of_absolute_values "絶対値の像"
    ends_written_as_fractions "分数の端"
    periods_of_remainders "余りの周期"
    images_as_claims "像の主張"
    single_point_sets "1点の集合"
    relation_equations "関係"
    words_for_primes "素数の言葉"
    not_dividing "割り切らない"
    empty_intersections "空の共通部分"
    finite_pairs "有限個の組"
    indexed_intervals "番号の区間"
}

/// 残り: 値の無い所（$k=3$ の $\frac{k+2}{k-3}$）のある条件で選んだ集合の上の Σ。その点は集合に入らないので 5（教科書の約束）。
/// 番号を選ぶ所が、値の無い条件を「入らない」と読まずに断る（違う数は出さない）
#[test]
#[ignore = "値の無い点のある条件の Σ は、まだ断る（Σ・Π の条件が実数の値になりません）"]
fn sums_over_conditions_with_a_hole() {
    let line = "S= ⦃k∣(k∈ℤ)∧(0<=k<=6∧(((k+2)/(k-3))>=0)∧mod((k^(2))-(1),4)=0)⦄ ; @sumset(j; j∈S) j";
    assert_eq!(wrong("=5", line), None);
}

/// 残り: ∪・∩・∖ を重ねた有限集合 $E=\{0,2,4\}$ の上の Σ。E の行・個数・最大は答えるのに、Σ だけが条件を「または」に開いて断る
/// （`expand::listed_index` が要素を並べる前に、別の道が条件を開いている見込み。原因はまだ絞れていない）
#[test]
#[ignore = "∪・∖ を重ねた有限集合の上の Σ は、条件が 64 個を超えると断る（条件が複雑すぎます）"]
fn sums_over_deeply_built_sets() {
    let line = "A=(⦃1,2,4,5,6⦄) ; B=(⦃0,2,3,4⦄) ; C=(⦃0,1,2,4,6⦄) ; D=((⦃2⦄∖B)∪(C∩B))∪((B∩A)∖(⦃5⦄∖A)) ; @sumset(k; k∈D) k^(2)";
    assert_eq!(wrong("=20", line), None);
}
