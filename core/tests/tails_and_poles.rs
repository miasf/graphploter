//! 途中で切った値・発散を隠した値を出さないこと: 等式で書いた曲線の上の発散（`core/src/expand/traced.rs`）、有限の和・積分・関数の中の
//! ∞ までの和（`core/src/expand/wide_sums.rs`）、経路の上の主値 Log（`core/src/contour/principal.rs`）。
//! 文は `latexToText` の出力。答えは手計算。値の出る行と、発散する行・偽の行を対で置く。

use graph_core::eval::Params;
use num_complex::Complex64 as C;

/// 行の種類の文（誤りなら Err）
fn said(rows: &[&str]) -> Result<String, String> {
    let params = Params::new();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params)?;
    let space = graph_core::equation::Space::standard();
    graph_core::views::look(&own[0], &params, &space, [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").map(|l| l.kind)
}

/// 最後の行の値（前の行は定義）
fn value(rows: &[&str]) -> Result<C, String> {
    let params = Params::new();
    let _defs = graph_core::expand::install(graph_core::expand::Defs::parse(&rows[..rows.len() - 1].join("\n"), &params));
    graph_core::equation::eval_constant_complex(rows[rows.len() - 1], &params)
}

#[track_caller]
fn is(rows: &[&str], want: C, tol: f64) {
    let got = value(rows).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!((got - want).norm() <= tol * (1.0 + want.norm()), "{rows:?}: {got}（正しくは {want}）");
}

#[track_caller]
fn real(rows: &[&str], want: f64) {
    is(rows, C::new(want, 0.0), 1e-9);
}

/// 値を出さず、`word` のある文で断る
#[track_caller]
fn refused(rows: &[&str], word: &str) {
    match value(rows) {
        Err(e) => assert!(e.contains(word), "{rows:?}: {e}"),
        Ok(v) => panic!("{rows:?}: 値 {v} が出た"),
    }
}

#[track_caller]
fn verdict(rows: &[&str], yes: bool) {
    let got = said(rows).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!(got.contains(if yes { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}: {got}");
}

fn arc(cond: &str, f: &str) -> String {
    format!("@intset((x,y),{cond}; {{d_s}})({f})")
}

/// 曲線の上の点で、中身が距離の −1 乗かそれより速く大きくなる
#[test]
fn line_integrals_that_diverge() {
    for (cond, f) in [
        ("x^(2)+y^(2)=1", "1/(1-x)"),
        ("x^(2)+y^(2)=1", "1/x"),
        ("x^(2)+y^(2)=1", "1/x^(2)"),
        ("x^(2)+y^(2)=2", "1/(x-1)"),
        ("x^(2)+y^(2)=1", "1/sqrt(1-x)"),
        ("x^(2)+y^(2)=1", "1/(1-2x+x^(2))"),
        ("x^(2)+y^(2)=1", "tan(2x)"),
        ("x^(2)+y^(2)=1,y>=0", "1/y"),
        ("(x^(2)+y^(2))^(2)=x^(2)-y^(2)", "1/x"),
    ] {
        refused(&[&arc(cond, f)], "発散します");
    }
    refused(&["@intset((x,y),x^(2)+y^(2)=1; {vec},{d_r})((-y/((x-1)^(2)+y^(2)),x/((x-1)^(2)+y^(2))))"], "発散します");
    refused(&["@intset((x,y,z),x^(2)+y^(2)+z^(2)=1,x+y+z=0; {d_s})(1/x)"], "発散します");
}

/// 特異点があっても収束するもの・曲線のすぐ近くを通るだけのもの
#[test]
fn line_integrals_that_converge() {
    use std::f64::consts::PI;
    // ∫₀^{2π} |cos θ|^{−1/2} dθ、∫₀^{2π} (1 − cos θ)^{−1/4} dθ、∫₀^π sin^{−1/2}
    let half = 5.244_115_108_584_239_6;
    is(&[&arc("x^(2)+y^(2)=1", "1/sqrt(abs(x))")], C::new(2.0 * half, 0.0), 1e-9);
    is(&[&arc("x^(2)+y^(2)=1", "1/(1-x)^(1/4)")], C::new(8.819_515_191_972_66, 0.0), 1e-9);
    // 2√π Γ(1/20)/Γ(11/20): ぎりぎりで収束する
    is(&[&arc("x^(2)+y^(2)=1", "1/abs(x)^(0.9)")], C::new(42.70689866496007, 0.0), 1e-7);
    is(&[&arc("x^(2)+y^(2)=1,y>=0", "1/sqrt(y)")], C::new(half, 0.0), 1e-9);
    real(&[&arc("x^(2)+y^(2)=1", "ln(abs(x))")], -2.0 * PI * 2f64.ln());
    // 2π/√(a² − 1)
    real(&[&arc("x^(2)+y^(2)=1", "1/(1.0001-x)")], 2.0 * PI / (1.0001f64 * 1.0001 - 1.0).sqrt());
    real(&[&arc("x^(2)+y^(2)=1", "x")], 0.0);
    // 除ける特異点: 接線の成分が打ち消す
    real(&["@intset((x,y),x^(2)+y^(2)=1; {d_y})(1/x)"], 2.0 * PI);
    real(&["@intset((x,y),x^(2)+y^(2)=1; {vec},{d_r})((-y/(x^(2)+y^(2)),x/(x^(2)+y^(2))))"], 2.0 * PI);
    // 左右を入れ替えると時計回り
    real(&["@intset((x,y),1=x^(2)+y^(2); {d_y})(1/x)"], -2.0 * PI);
    real(&["@intset((x,y,z),x^(2)+y^(2)+z^(2)=1,x+y+z=0; {d_s})(x^(2))"], 2.0 * PI / 3.0);
}

/// 外側が有限で、内側が ∞ までの和
#[test]
fn finite_sums_of_endless_sums() {
    let z2 = std::f64::consts::PI.powi(2) / 6.0;
    real(&["@sum(n,1,3) @sum(m,1,∞) 1/(m+n)^(2)"], 3.0 * z2 - 65.0 / 18.0);
    real(&["@sum(n,1,10) @sum(m,1,∞) 1/(m^(2)n^(2))"], z2 * (1..=10).map(|n| 1.0 / f64::from(n * n)).sum::<f64>());
    real(&["@sum(n,1,3000) @sum(m,1,∞) 1/(m^(2)n^(2))"], z2 * (1..=3000).rev().map(|n| 1.0 / (f64::from(n) * f64::from(n))).sum::<f64>());
    real(&["@sum(n,1,3) @sum(k,1,2) @sum(m,1,∞) 1/(m+n+k)^(2)"], {
        let tail = |a: i32| z2 - (1..=a).map(|j| 1.0 / f64::from(j * j)).sum::<f64>();
        (1..=3).flat_map(|n| (1..=2).map(move |k| n + k)).map(tail).sum()
    });
    let t = |a: i32| z2 - (1..=a).map(|j| 1.0 / f64::from(j * j)).sum::<f64>();
    real(&["@prod(n,1,3) @sum(m,1,∞) 1/(m+n)^(2)"], t(1) * t(2) * t(3));
    real(&["@sumset(n; n∈⦃1,2,3⦄) @sum(m,1,∞) 1/(m+n)^(2)"], t(1) + t(2) + t(3));
    real(&["@choicemax(n∈⦃1,2,3⦄) @sum(m,1,∞) 1/(m+n)^(2)"], t(1));
    real(&["@choicemin(n∈⦃1,2,3⦄) @sum(m,1,∞) 1/(m+n)^(2)"], t(3));
    verdict(&["@sum(n,1,3) @sum(m,1,∞) 1/(m+n)^(2)=pi^(2)/2-65/18"], true);
    verdict(&["@sum(n,1,3) @sum(m,1,∞) 1/(m+n)^(2)=pi^(2)/2-64/18"], false);
    // 中の和が発散する
    refused(&["@sum(n,1,3) @sum(m,1,∞) 1/(m+n)"], "収束しない");
    refused(&["@sum(n,1,3000) @sum(m,1,∞) 1/(m+n)"], "収束しない");
}

/// ∞ までの和で決めた関数の値・微分係数・積分・最大
#[test]
fn functions_given_by_endless_sums() {
    let z2 = std::f64::consts::PI.powi(2) / 6.0;
    let f = "f(n)=@sum(m,1,∞) 1/(m+n)^(2)";
    real(&[f, "f(1)"], z2 - 1.0);
    real(&[f, "f(1)+f(2)"], 2.0 * z2 - 2.25);
    real(&[f, "@sum(n,1,2) f(n)"], 2.0 * z2 - 2.25);
    // −2(ζ(3) − 1)
    real(&[f, "f'(1)"], -2.0 * 0.202_056_903_159_594_3);
    real(&[f, "@int(x,0,1) f(x)"], 1.0);
    real(&["@int(x,0,1) @sum(n,1,∞) x^(n)/n^(2)"], z2 - 1.0);
    refused(&["g(n)=@sum(m,1,∞) 1/(m+n)", "g(1)"], "収束しない");
    refused(&["g(x)=@sum(m,0,∞) x^(m)", "g(2)"], "発散");
    real(&["g(x)=@sum(m,0,∞) x^(m)", "g(1/2)"], 2.0);
}

/// 大文字の Log は主値のまま、ln は経路に沿って続けて積分する
#[test]
fn principal_logarithm_on_paths() {
    let on = |f: &str| format!("@intset((z),abs(z)=1; {{d_z}})({f})");
    let tau = 2.0 * std::f64::consts::PI;
    is(&[&on("{Log} z")], C::new(0.0, -tau), 1e-10);
    is(&[&on("ln z")], C::new(0.0, tau), 1e-10);
    is(&["f(z)={Log} z", &on("f(z)")], C::new(0.0, -tau), 1e-10);
    is(&[&on("({Log} z)/z")], C::new(0.0, 0.0), 1e-10);
    // 続ける関数との和は、分けて
    is(&[&on("{Log} z-ln z")], C::new(0.0, -2.0 * tau), 1e-10);
    is(&[&on("{Log} z+sqrt(z)")], C::new(-4.0 / 3.0, -tau), 1e-10);
    for (row, yes) in [
        (on("{Log} z") + "=-2 pi i", true),
        (on("{Log} z") + "=2 pi i", false),
        (on("ln z") + "=2 pi i", true),
        (on("ln z") + "=-2 pi i", false),
        (on("{Arg} z") + "=-2 pi", true),
        (on("{Arg} z") + "=2 pi", false),
        (on("{Log} z-ln z") + "=-4 pi i", true),
        (on("{Log} z-ln z") + "=0", false),
        ("@intset((z),abs(z)=3; {d_z})({Log} z)=-6 pi i".into(), true),
        ("@intset((z),abs(z)=3; {d_z})({Log} z)=-2 pi i".into(), false),
        // 切れ目を通らない輪
        ("@intset((z),abs(z-2)=1; {d_z})({Log} z)=-2 pi i".into(), false),
    ] {
        verdict(&[&row], yes);
    }
    verdict(&["f(z)={Log} z", &(on("f(z)") + "=-2 pi i")], true);
    verdict(&["f(z)={Log} z", &(on("f(z)") + "=2 pi i")], false);
}
