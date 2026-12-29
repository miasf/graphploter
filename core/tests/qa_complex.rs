//! 検算 q11: 複素解析・級数・特殊関数・厳密値の答えを、ガウス有理数のべき級数・mpmath の 40 桁・分数の計算と突き合わせて見つけた違いと、
//! その根ごとの、正しい主張と少しだけ違う主張の対。式を大量に作る台本は `core/scripts/qa_complex/`（`run.sh 種 1組の数`）。
//!
//! `data/qa_complex.tsv`（手で書いた行）・`data/qa_complex_made.tsv`（台本が作った行）: 組 <TAB> 答え <TAB> 行（` ; ` 区切り。最後が調べる行、`$n=4` はスライダー）。
//! 答え: 真・偽／`=` 値（小数か分数）／`無` 値が無い／`文` 種類の文に入る字／`断` 誤りか種類の文に入る字（決まらないものを決めない）

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::{equation, generic, mesh};
use num_complex::Complex64;
use sets::Sets;

const TABLE: &str = include_str!("data/qa_complex.tsv");
const MADE: &str = include_str!("data/qa_complex_made.tsv");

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
            Err(e) | Ok(e) if e.contains(word) => None,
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
fn check(table: &str, group: &str, least: usize) {
    let rows: Vec<(&str, &str)> = table
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let [g, want, line] = l.split('\t').collect::<Vec<_>>()[..] else { panic!("表の形が違う: {l}") };
            (g == group).then_some((want, line))
        })
        .collect();
    assert!(rows.len() >= least, "{group} の行が少ない: {}", rows.len());
    let bad: Vec<String> = rows.iter().filter_map(|(w, l)| wrong(w, l).map(|e| format!("{l}\n    答え {w}、出たもの {}", e.chars().take(300).collect::<String>()))).collect();
    assert!(bad.is_empty(), "{} 行のうち {} 行が違う:\n{}", rows.len(), bad.len(), bad.join("\n"));
}

/// 手で書いた行
macro_rules! by_hand {
    ($($name:ident $group:literal)*) => { $( #[test] fn $name() { check(TABLE, $group, 4); } )* };
}

by_hand! {
    roots_of_negative_and_complex_numbers "複素数の平方根"
    series_whose_terms_do_not_vanish "項が0に近づかない級数"
    slow_series "遅い級数"
    removable_limits "除去できる点の極限"
    inverses_of_moebius_maps "一次変換の逆"
    kinds_of_singular_points "特異点の種類"
    kinds_of_convergence "収束の種類"
    growth_of_terms "項の増え方"
    algebraic_numbers "代数的数"
    special_identities "特殊関数の恒等式"
    special_integrals "特殊関数の積分"
    radii "収束半径"
    paths_in_brackets "経路の書き方"
    logarithms_on_circles "対数の円の積分"
    closed_series "級数の閉じた形"
    essential_residues "真性特異点の留数"
    kept_as_before "今までどおり"
}

/// 台本の組ごとの行（`core/scripts/qa_complex/table.py` が作る）
macro_rules! made {
    ($($name:ident)*) => { mod made { $( #[test] fn $name() { super::check(super::MADE, stringify!($name), 4); } )* } };
}

made! {
    residues_rational residues_entire_top residues_trig_bottom pole_orders residue_by_derivative laurent_coefficients circle_integrals circle_integrals_entire
    argument_principle windings path_integrals holomorphic moebius_maps moebius_circles real_integrals_by_residues
    principal_arguments log_and_root_values root_identities imaginary_powers branch_circles
    nested_square_roots cube_roots near_misses trig_values arctan_sums exp_log_equalities
    geometric_series rational_term_series zeta_like_series exponential_series slow_and_conditional_series infinite_products radii convergence_kinds
    gamma_values beta_values zeta_values error_function bessel elliptic polylogarithms
    cauchy_formula residue_definitions special_functions_by_integrals radius_by_limits complex_elementary fixed_points_and_orders euler_and_wallis
    trigonometric_series divergent_and_slow complex_products powers_and_principal_values keyhole_and_cauchy polynomials_and_zeros
}
