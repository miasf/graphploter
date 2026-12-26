//! 等式で書いた曲面の上で、被積分関数が限りなく大きくなる面積分（`core/src/expand/surface_poles.rs`）。発散と収束を対で。
//! 値は手計算: 半径 $R$ の球面の帯の面積は $2\pi R\,dh$ なので、$\iint g(z)\,dS=2\pi R\int_{-R}^Rg(h)\,dh$

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;
use std::f64::consts::PI;

fn over(surface: &str, f: &str) -> String {
    format!("@intset((x,y,z),{surface}; {{d_S}})({f})")
}

const UNIT: &str = "x^(2)+y^(2)+z^(2)=1";

fn kind(row: &str) -> String {
    Sets::new().read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

#[track_caller]
fn near(row: &str, want: f64) {
    let v = Sets::new().mesh(row).values()[5];
    assert!((v - want).abs() < 2e-7 * want.abs().max(1.0), "{row}: {v} ≠ {want}");
}

#[track_caller]
fn diverges(row: &str) {
    let k = kind(row);
    assert!(k.starts_with("誤り") && k.contains("発散します"), "{row}: {k}");
}

/// 曲線に沿って大きくなる: 1 乗から発散
#[test]
fn along_a_curve() {
    for f in ["((1)/(z))", "((1)/(abs(z)))", "((1)/(z^(2)))", "((x)/(z))", "((1)/(x))", "((1)/(x+y))", "((1)/(2z-1))"] {
        diverges(&over(UNIT, f));
        // 打ち消し合わせた 0 とも等しくない
        assert!(!kind(&format!("{}=0", over(UNIT, f))).contains("（真）"), "{f}");
    }
    diverges(&over("x^(2)+y^(2)+z^(2)=4", "((1)/(x))"));
    diverges(&over("x^(2)+4y^(2)+z^(2)=4", "((1)/(y))"));
    near(&over(UNIT, "((1)/(sqrt(abs(z))))"), 8.0 * PI);
    near(&over(UNIT, "((1)/(sqrt(abs(x))))"), 8.0 * PI);
    // x + y = √2 h
    near(&over(UNIT, "((1)/(sqrt(abs(x+y))))"), 8.0 * PI / 2f64.powf(0.25));
    near(&over("x^(2)+y^(2)+z^(2)=4", "((1)/(sqrt(abs(z))))"), 16.0 * 2f64.sqrt() * PI);
    near(&over(UNIT, "ln abs(z)"), -4.0 * PI);
    near(&over(UNIT, "((1)/(abs(z)^(1/3)))"), 6.0 * PI);
}

/// 点のまわりで大きくなる: 2 乗から発散
#[test]
fn at_a_point() {
    for f in ["((1)/(1-z))", "((1)/(x^(2)+y^(2)))", "((1)/(1+x))"] {
        diverges(&over(UNIT, f));
    }
    // 2π∫(1−h)^{-1/2}dh = 4√2π、∬ 1/sinθ dS = 2π²
    near(&over(UNIT, "((1)/(sqrt(1-z)))"), 4.0 * 2f64.sqrt() * PI);
    near(&over(UNIT, "((1)/(sqrt(x^(2)+y^(2))))"), 2.0 * PI * PI);
    // 1 次式に解ける曲面 z = x² + y² の頂点
    diverges(&over("z=x^(2)+y^(2),z<=1", "((1)/(z))"));
}

/// 流束の中身は、場と法線の内積で見る
#[test]
fn fluxes() {
    let flux = |f: &str| format!("@intset((x,y,z),{UNIT}; {{vec}},{{d_S}})({f})");
    // (0, 0, 1/z)・n = 1
    near(&flux("(0,0,((1)/(z)))"), 4.0 * PI);
    diverges(&flux("(((1)/(z)),0,0)"));
}

/// 特異点の無い積分・曲面の外にある特異点は、前と同じ値
#[test]
fn nothing_changes_without_a_singularity() {
    near(&over(UNIT, "z^(2)"), 4.0 * PI / 3.0);
    near(&over(UNIT, "((1)/(x-2))"), -2.0 * PI * 3f64.ln());
    near(&over(UNIT, "((1)/(1+z^(2)))"), PI * PI);
    near(&over(&format!("{UNIT},z>=1/2"), "((1)/(z))"), 2.0 * PI * 2f64.ln());
    diverges(&over(&format!("{UNIT},z>=0"), "((1)/(z))"));
    for row in [over(UNIT, "z^(2)"), over(UNIT, "((1)/(x-2))")] {
        assert!(!kind(&row).contains("収束"), "{}", kind(&row));
    }
    // スライダーで、特異点が曲面に乗る・離れる
    let row = over(UNIT, "((1)/(z-a))");
    let at = |a: f64| Sets::new().slider("a", a).read(&row);
    assert!(at(0.5).is_err_and(|e| e.contains("発散します")) && at(2.0).is_ok());
}

/// 等式は、厳密な値と
#[test]
fn equations() {
    let half = over(UNIT, "((1)/(sqrt(abs(z))))");
    assert!(kind(&format!("{half}=8 pi")).starts_with("成り立つ（真）"), "{}", kind(&format!("{half}=8 pi")));
    assert!(kind(&format!("{half}=4 pi")).starts_with("成り立たない（偽）"), "{}", kind(&format!("{half}=4 pi")));
}
