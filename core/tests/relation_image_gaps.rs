//! 像・逆像（文書 13 の RL4）でまだ描けない形。直したら ignore を外す

use graph_core::equation::{compile, Plot};
use graph_core::eval::{Params, Program};
use graph_core::expand::{install, Defs};
use num_complex::Complex64 as C;

fn eval(p: &Program, pts: &[[f64; 3]]) -> Vec<f64> {
    let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| pts.iter().map(|q| q[c]).collect());
    let mut out = vec![C::new(0.0, 0.0); pts.len()];
    p.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
    out.iter().map(|v| v.re).collect()
}

/// y ∈ f[A] の領域の G（≤ 0 が中）
fn region(src: &str, defs: &str, pts: &[[f64; 3]]) -> Vec<f64> {
    let _d = install(Defs::parse(defs, &Params::new()));
    match compile(src) {
        Ok(Plot::System { cuts, eqs, .. }) if eqs.is_empty() && !cuts.is_empty() => {
            let all: Vec<Vec<f64>> = cuts.iter().map(|c| eval(c, pts)).collect();
            (0..pts.len()).map(|k| all.iter().map(|g| g[k]).fold(f64::NEG_INFINITY, f64::max)).collect()
        }
        Ok(p) => panic!("{src} が不等式の領域にならない（{}）", p.kind_label()),
        Err(e) => panic!("{src}: {e}"),
    }
}

/// #286: f が 3 次以上・超越関数のとき、y ∈ f[A] が「∃q の中の等式が q について解けません」になる
#[test]
fn image_membership_of_non_polynomial_map() {
    // f[A] = [sin 4, 1] ≈ [−0.7568, 1]（A = [0, 4]）
    let defs = "f(x)=sin(x)\nA= ⦃x∣0<=x<=4⦄";
    let pts: Vec<[f64; 3]> = [-0.9, -0.7, 0.0, 0.5, 0.99, 1.1].iter().map(|&y| [0.3, y, 0.0]).collect();
    let g = region("y∈f[A]", defs, &pts);
    let inside: Vec<bool> = g.iter().map(|v| *v <= 0.0).collect();
    assert_eq!(inside, vec![false, true, true, true, true, false], "G = {g:?}");
    // f(x) = x³ − x: f[A] = [−2/(3√3), 60] ≈ [−0.3849, 60]
    let defs = "f(x)=x^(3)-x\nA= ⦃x∣0<=x<=4⦄";
    let pts: Vec<[f64; 3]> = [-0.386, -0.384, 0.0, 59.99, 60.01].iter().map(|&y| [0.3, y, 0.0]).collect();
    let g = region("y∈f[A]", defs, &pts);
    let inside: Vec<bool> = g.iter().map(|v| *v <= 0.0).collect();
    assert_eq!(inside, vec![false, true, true, true, false], "G = {g:?}");
    // 連続でない f(x) = 1/x（A = [−1, 1]）は中間値の定理を使わない（f[A] = (−∞, −1] ∪ [1, ∞) に ±0.5 を入れない）
    let defs = "f(x)=1/x\nA= ⦃x∣-1<=x<=1⦄";
    let _d = install(Defs::parse(defs, &Params::new()));
    if let Ok(Plot::System { cuts, eqs, .. }) = compile("y∈f[A]") {
        if eqs.is_empty() && !cuts.is_empty() {
            for y in [-0.5, 0.5] {
                let g = cuts.iter().map(|c| eval(c, &[[0.3, y, 0.0]])[0]).fold(f64::NEG_INFINITY, f64::max);
                assert!(g > 0.0, "y = {y} が 1/x の像に入った（G = {g}）");
            }
        }
    }
}

/// #291: f が有限集合の関係のとき、条件の中の y ∈ f[{1, 2}] が「条件が複雑すぎます」になる
/// （RL4 の ∃ の道が有限集合の要素を並べない）。行 f[⦃1,2⦄] は描ける
#[test]
fn image_membership_of_finite_relation() {
    // A = {1, 2, 3, 4}、B = {0, 1, 2}、f(a) = floor(a / 2): f[{1, 2}] = {0, 1}
    let defs = "A=⦃1,2,3,4⦄\nB=⦃0,1,2⦄\nf= ⦃(a,y)∣((a,y)∈A×B)∧(y= floor(a/2))⦄";
    // 直れば y = 0 と y = 1 の 2 本の横線（描き方は問わず、誤りにならないこと）
    let _d = install(Defs::parse(defs, &Params::new()));
    let p = compile("y∈f[⦃1,2⦄]").unwrap_or_else(|e| panic!("y∈f[⦃1,2⦄]: {e}"));
    let q = compile("(y=0)∨(y=1)").unwrap_or_else(|e| panic!("y=0∨y=1: {e}"));
    assert_eq!(p.kind_label(), q.kind_label());
}
