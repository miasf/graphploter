//! 検算 q10: 微分方程式・漸化式・確率・統計の答えを、別の方法（sympy・mpmath・分数・総当たり）の答えと突き合わせて見つけた違いと、
//! その根ごとの、正しい主張と少しだけ違う主張の対。式を大量に作る台本は `core/scripts/qa_random/`（`run.sh 種 1組の数`）。
//!
//! `data/qa_random.tsv`・`data/qa_random_seeds.tsv`（台本の表から組ごとに抜いた行）: 組 <TAB> 答え <TAB> 行
//! （` ; ` 区切り。最後が調べる行、`$n=4` はスライダー）。答え: 真・偽／`=` 値（小数か分数）／`無` 値が無い／`文` 種類の文か誤りに入る字

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::{equation, generic, mesh, views};
use num_complex::Complex64;

const TABLE: &str = include_str!("data/qa_random.tsv");
const SEEDS: &str = include_str!("data/qa_random_seeds.tsv");

/// 行の種類の文と注（断ったら誤りの文）と、値
fn read(line: &str) -> (Result<String, String>, Option<f64>) {
    mesh::set_fixed_timing(true);
    let mut rows: Vec<&str> = line.split(" ; ").collect();
    let row = rows.pop().unwrap();
    let (given, rows): (Vec<&str>, Vec<&str>) = rows.into_iter().partition(|r| r.starts_with('$'));
    let params: Params = given.iter().map(|s| s[1..].split_once('=').map(|(n, v)| (n.to_string(), Complex64::new(v.parse().unwrap(), 0.0))).unwrap()).collect();
    let mut own = [row.to_string()];
    let _defs = match generic::install(&rows.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return (Err(e), None),
    };
    let view = [-30.0, 30.0, -30.0, 30.0, -30.0, 30.0];
    let kind = views::look(&own[0], &params, &Space::standard(), view, true, "line=true").map(|l| {
        let notes = if let Plot::Scene(s) = &l.plot { s.notes.join("・") } else { String::new() };
        format!("{} ‖ {notes}", l.kind)
    });
    let value = equation::eval_constant_with(&own[0], &params).ok().map(|v| v.0).filter(|v| v.is_finite());
    (kind, value)
}

fn wrong(want: &str, line: &str) -> Option<String> {
    let (kind, value) = read(line);
    let text = match &kind {
        Ok(k) => k.clone(),
        Err(e) => format!("誤り: {e}"),
    };
    let said = |words: [&str; 2]| kind.is_ok() && words.iter().any(|w| text.contains(w));
    let fine = match want {
        // 値を並べる行は「両辺は同じ値です」と言う（厳密に決まらないときは、丸めの範囲でと添える）
        "真" => said(["（真）", "両辺は同じ値です"]) && !text.contains("（偽）"),
        "偽" => said(["（偽）", "両辺は違う値です"]) && !text.contains("（真）"),
        "無" => value.is_none(),
        w => match (w.strip_prefix('='), w.strip_prefix('文')) {
            (Some(v), _) => {
                let v = v.split_once('/').map_or_else(|| v.parse::<f64>().unwrap(), |(a, b)| a.parse::<f64>().unwrap() / b.parse::<f64>().unwrap());
                // 値の文だけに書く行（E[X]）は、書いた 6 桁で
                let written = text.strip_prefix("値 ").and_then(|t| t.split(['（', ' ']).next()).and_then(|t| t.replace('−', "-").parse::<f64>().ok());
                let off = |g: f64| (g - v).abs() / (1.0 + v.abs());
                value.map_or_else(|| written.is_some_and(|g| off(g) <= 1e-5), |g| off(g) <= 1e-9)
            }
            (_, Some(t)) => text.contains(t),
            _ => panic!("答えの形が違う: {w}"),
        },
    };
    (!fine).then(|| format!("{} / {value:?}", text.chars().take(300).collect::<String>()))
}

fn rows<'a>(table: &'a str, group: &str) -> Vec<(&'a str, &'a str)> {
    table
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let [g, want, line] = l.split('\t').collect::<Vec<_>>()[..] else { panic!("表の形が違う: {l}") };
            (g == group).then_some((want, line))
        })
        .collect()
}

#[track_caller]
fn check(rows: &[(&str, &str)]) {
    let bad: Vec<String> = rows.iter().filter_map(|(w, l)| wrong(w, l).map(|e| format!("{l}\n    答え {w}、出たもの {e}"))).collect();
    assert!(bad.is_empty(), "{} 行のうち {} 行が違う:\n{}", rows.len(), bad.len(), bad.join("\n"));
}

macro_rules! groups {
    ($($name:ident $group:literal)*) => {
        $( #[test] fn $name() {
            let rows = rows(TABLE, $group);
            assert!(rows.len() >= 4, "{} の行が少ない: {}", $group, rows.len());
            check(&rows);
        } )*

        /// 表の組は、どれも上のテストのどれかで調べている
        #[test]
        fn every_group_is_checked() {
            let known = [$($group),*];
            for l in TABLE.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
                assert!(known.contains(&l.split('\t').next().unwrap()), "{l}");
            }
        }
    };
}

groups! {
    chances_of_events "事象の確率"
    given_means_and_variances "平均と分散の条件"
    tables_of_chances "確率を並べた表"
    order_statistics "順序統計量"
    claims_about_laws "分布の主張"
    conditions_at_a_point "点の条件"
    ways_of_writing_chances "確率の書き方"
    sums_of_normals "正規分布の和"
    sums_of_whole_values "とびとびの値の和"
    statistics_of_data "データの統計量"
    fits_as_claims "当てはめの等式"
    places_of_the_maximum "最大を取る点"
    limits_of_chains "マルコフの極限"
    stationary_pi "定常分布のπ"
    values_of_solutions "解の値"
    limits_of_solutions "解の極限と積分"
    identities_of_solutions "解の恒等式"
    rounding_in_sequences "丸めと数列"
    linear_recurrences "線形の漸化式"
    periods "周期"
    bounds_and_monotone "限りと単調"
    limits_of_ratios "比と不動点の極限"
    generating_functions "母関数の和"
    binomial_recurrences "二項係数の漸化式"
}

/// 台本の表から、組ごとに抜いた行を `part` 番目の 4 分の 1 ずつ
fn seeds(part: usize) {
    let mut names: Vec<&str> = SEEDS.lines().filter_map(|l| l.split('\t').next()).collect();
    names.dedup();
    assert!(names.len() > 40, "{}", names.len());
    let own: Vec<(&str, &str)> = names.iter().skip(part).step_by(4).flat_map(|g| rows(SEEDS, g)).collect();
    check(&own);
}

#[test]
fn seeds_1() {
    seeds(0);
}

#[test]
fn seeds_2() {
    seeds(1);
}

#[test]
fn seeds_3() {
    seeds(2);
}

#[test]
fn seeds_4() {
    seeds(3);
}

/// 数列の項を書いた行は、漸化式から分数で計算した値と比べる（前は f64 で比べて、近い整数も「数値では同じ」と言っていた）
#[test]
fn terms_written_again() {
    let rule = "c_(m+2)=c_(m+1)+c_(m) ; $c0=1 ; $c1=3";
    assert_eq!(wrong("真", &format!("{rule} ; c_45=4106118243")), None);
    assert_eq!(wrong("偽", &format!("{rule} ; c_45=4106118244")), None);
    assert_eq!(wrong("真", "a_(n+1)=((1)/(1-a_(n))) ; $a0=-2 ; a_74=((3)/(2))"), None);
    assert_eq!(wrong("真", "a_(n+1)=3a_(n)-2 ; $a1=2 ; a_(n)=3^(n-1)+1"), None);
}

/// 前からの読みのまま: 分布の行のある乱数・円周率・1 行だけの P(A)・媒介変数の曲線
#[test]
fn other_readings_stay() {
    assert_eq!(wrong("=4", "X∼N(3,4) ; E[X]=3 ; V[X]"), None);
    assert_eq!(wrong("=6.283185307179586", "A= ⟦1/2,1/2;1/3,2/3⟧ ; 2 pi"), None);
    assert_eq!(wrong("真", "X_(k)∼⦃1,2,3,4⦄ ; E[X_1X_2]=25/4"), None);
    assert_eq!(wrong("偽", "X_(k)∼⦃1,2,3,4⦄ ; E[X_1X_2]=6"), None);
    let (kind, _) = read("y'=2y, y(0)=1 ; y=e^(2x)");
    assert!(kind.is_ok_and(|k| k.starts_with("y = f(x")), "曲線の行");
}

/// 残り: 定数係数の線形の漸化式の、どの番号でもの不等式。一般項 $2-2^{1-n}<2$ に直せば決まる
#[test]
#[ignore = "漸化式の一般項を入れた不等式は、まだ試していない（調べた個数だけを言う）"]
fn inequalities_from_the_general_term() {
    assert_eq!(wrong("真", "a_(n+1)=a_(n)+((1)/(2^(n))) ; $a1=1 ; @forall(n∈ℕ) a_(n)<2"), None);
}

/// 残り: 同時分布から求めた周辺の密度の式の等式（今は新しい密度の定義と読む）
#[test]
#[ignore = "周辺の密度の式の等式は、まだ確かめる文と読まない"]
fn marginal_densities_as_claims() {
    assert_eq!(wrong("真", "f_(X,Y)(x,y)=8xy (0<=x<=y<=1) ; f_(X)(x)=4x(1-x^(2))"), None);
}

/// 残り: 係数に π のある定数係数の微分方程式の解の式
#[test]
#[ignore = "係数が分数でない微分方程式は、まだ数値の解だけ"]
fn equations_with_pi() {
    assert_eq!(wrong("真", "y''+ pi ^(2)y=0, y(0)=0, y'(0)= pi ; y(1/2)=1"), None);
}
