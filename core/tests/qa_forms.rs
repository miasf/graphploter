//! 検算 q12: 微分・ベクトル解析・微分形式・外積代数の答えを、sympy・分数の計算・素直な総当たりの答えと突き合わせて見つけた違いと、
//! その根ごとの、正しい主張と少しだけ違う主張の対。式を大量に作る台本は `core/scripts/qa_forms/`（`run.sh 種 1組の数`）。
//!
//! `data/qa_forms.tsv`: 組 <TAB> 答え <TAB> 行（` ; ` 区切り。最後が調べる行、`$n=4` はスライダー）。
//! 答え: 真・偽／`=` 値（小数か分数）／`無` 値が無い／`文` 種類の文に入る字

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::{equation, generic, mesh};
use num_complex::Complex64;
use sets::Sets;

const TABLE: &str = include_str!("data/qa_forms.tsv");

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
    claims_about_moving_vectors "動くベクトルの恒等式"
    derivatives_of_letter_order "階数が文字の導関数"
    minors_of_the_jacobian "関数行列式"
    derivatives_of_integrals "積分の微分"
    fields_acting_on_functions "ベクトル場の作用"
    pullbacks "引き戻し"
    line_integrals "線積分とグリーン"
    sizes_of_wedges "外積の大きさ"
    identities_of_fields "場の恒等式"
    logic_of_derivatives_at_points "点での微分の論理"
    written_out_definitions "微分の定義の式"
    limits_of_difference_quotients "微分の定義の極限"
    many_rows "大量の行"
    directional_derivatives_that_vanish "方向微分の零"
}
