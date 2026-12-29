//! 検算 qa9: 数論・群・環・体・多項式の答えを、Python の総当たり・sympy の答えと突き合わせて見つけた違いと、
//! その根ごとの、正しい主張と少しだけ違う主張の対。式を大量に作る台本は `core/scripts/qa_algebra/`（`run.sh 種 1組の数`）。
//!
//! `data/qa_algebra.tsv`: 組 <TAB> 答え <TAB> 行（` ; ` 区切り。最後が調べる行、`$n=4` はスライダー）。
//! 答え: 真・偽／`=` 値（小数か分数）／`無` 値が無い／`文` 種類の文に入る字／`断` 誤りの文に入る字（決まらないものを決めない）

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::{equation, generic, mesh};
use num_complex::Complex64;
use sets::Sets;

const TABLE: &str = include_str!("data/qa_algebra.tsv");
/// 同じことを、短い書き方と、教科書の定義の式そのまま（∀・∃・Σ・場合分けのまま）の両方で書いた行
const WAYS: &str = include_str!("data/qa_algebra_ways.tsv");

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
    if let Some(word) = want.strip_prefix('断') {
        return match s.read(row) {
            Err(e) if e.contains(word) => None,
            other => Some(format!("{other:?}")),
        };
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
        .chain(WAYS.lines())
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
    remainders_with_letters "文字の法の余り"
    the_identity_permutation "置換の単位元"
    named_permutations "置換の名前"
    single_point_subgroups "1点の部分群"
    subgroups_given_twice "もう決めた部分群"
    images_of_periodic_terms "余りの像"
    powers_dividing_factorials "階乗を割るべき"
    legendre_symbols "ルジャンドルの記号"
    periodic_continued_fractions "循環する連分数"
    primes_as_a_set "素数の集合"
    orders_modulo_n "法nの位数"
    polynomials_over_the_rationals "有理数の多項式"
    polynomials_modulo_p "法pの多項式"
    quadratic_integers "2次の整数"
    finitely_many_integer_points "有限個の整数の点"
    sizes_of_fields_and_groups "体と行列の群の個数"
    sums_over_roots "根のすべての和"
    cyclotomic_polynomials "円分多項式"
    more_group_words "群の言葉"
    claims_over_listed_integers "並べた整数の文"
    identities_over_the_complex_numbers "複素数の恒等式"
    several_arguments "3つ以上の最大公約数"
    kept_as_before "今までどおり"
    divisors_as_defined "約数の定義"
    primes_as_defined "素数の定義"
    congruences_as_defined "合同の定義"
    fractions_and_pell_as_defined "連分数とペル方程式の定義"
    permutations_as_defined "置換の定義"
    subgroups_as_defined "部分群の定義"
    nonabelian_groups_as_defined "非可換群の定義"
    homomorphisms_as_defined "準同型の定義"
    rings_as_defined "環の定義"
    polynomials_as_defined "多項式の定義"
    finite_fields_as_defined "有限体の定義"
    worked_by_hand "手計算の数論"
}
