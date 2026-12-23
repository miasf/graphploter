//! 幅が δ より小さい分割の作り方（文書 28 の 2.4）: 今の分割を細かくしたもの・等分・片寄せ・1 か所だけ粗いもの・乱数。
//!
//! 等分だけでは見えない違いがある: 区間の数と幅の積は等分なら一定で、片側を細かくすれば限りなく大きい。$\mathbf1_{\mathbb Q}$ の左端の和は、
//! 点が有理数か無理数かで変わる。それで、点の置き方も、点の数の種類（有理数・無理数）も変えて試す

use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::views::partition::{from_points, Nodes};
use fieldnum::rng::unit;

/// 作り方
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// 今の分割の小区間を、それぞれ等しく割る（もとの点は残る）
    Refine,
    Even,
    /// 左の端・右の端に点を寄せる
    Left,
    Right,
    /// 初めの小区間だけ粗く、残りはそれより細かい（δ を縮めるほど、比が大きくなる）
    Coarse,
    /// 幅を乱数で（種）
    Random(u64),
    /// 乱数の、端のほかの点が全部無理数のもの
    Irrational(u64),
}

/// 1 段で試す作り方。分割が 2 つ以上あれば、作り方と幅（δ の何倍まで）の組
pub(super) fn plans(count: usize) -> Vec<Vec<(Kind, f64)>> {
    use Kind::*;
    let kinds = [Refine, Even, Left, Right, Coarse, Random(1), Irrational(2), Random(3)];
    let mut out: Vec<Vec<(Kind, f64)>> = kinds.iter().map(|k| vec![(*k, 1.0); count]).collect();
    if count > 1 {
        // 片方だけがずっと細かい組と、作り方の違う組
        for i in 0..count {
            out.push((0..count).map(|j| (Even, if i == j { 1.0 } else { 0.25 })).collect());
        }
        out.push((0..count).map(|j| (kinds[2 + j % 4], 1.0)).collect());
    }
    out
}

/// 幅が δ（$= u2^{-k}$。u は 2 の累乗で、区間の長さ以上）より小さい分割
pub(super) fn make(kind: Kind, base: &Nodes, delta: f64, k: usize) -> Result<Nodes, String> {
    let (a, b) = base.ends();
    let (from, to) = (base.expr(0), base.expr(base.count()));
    let length = b - a;
    match kind {
        Kind::Refine => refined(base, delta),
        Kind::Even => {
            // δ を半分にするたびに、区間の数をちょうど 2 倍にする（極限の値を延ばして求めるため）
            let unit = delta * (k as f64).exp2();
            let c = length / unit;
            let n = if c >= 1.0 { 2.0 * (k as f64).exp2() } else if c > 0.5 { (k as f64).exp2() } else { (length / delta).floor() + 1.0 };
            even(from, to, n)
        }
        Kind::Left | Kind::Right => {
            // a + (b − a)(j/n)²: いちばん広い幅は (2n − 1)/n² の割合
            let n = (2.0 * length / (0.9 * delta)).ceil().max(1.0) as usize;
            let share = |j: usize| (j as f64 / n as f64).powi(2);
            let at = |j: usize| if kind == Kind::Left { a + length * share(j) } else { b - length * share(n - j) };
            placed(base, delta, (1..n).map(at), false)
        }
        Kind::Coarse => {
            let wide = (0.9 * delta).min(0.5 * length);
            let n = (length - wide) / wide * (0.5 * k as f64 + 1.0);
            let n = n.ceil().max(1.0) as usize;
            placed(base, delta, (0..n).map(|j| a + wide + (length - wide) * j as f64 / n as f64), false)
        }
        Kind::Random(seed) | Kind::Irrational(seed) => {
            let mut points = Vec::new();
            let mut v = a;
            for j in 0.. {
                v += delta * (0.15 + 0.8 * unit(seed, 28, k as i64, j, 0));
                if v >= b - 0.1 * delta {
                    break;
                }
                points.push(v);
            }
            placed(base, delta, points.into_iter(), matches!(kind, Kind::Irrational(_)))
        }
    }
}

fn even(a: Expr, b: Expr, n: f64) -> Result<Nodes, String> {
    let e = Expr::Op { op: "partition".into(), args: vec![Expr::list(vec![a, b]), Expr::Num(n)] };
    let defs = crate::expand::current_defs();
    let params = crate::expand::sliders();
    crate::views::partition::nodes_of(&mut crate::expand::Expander::new(&defs, &params), &e)
}

/// 小区間をそれぞれ、幅が δ より小さくなるまで等しく割る
pub(super) fn refined(base: &Nodes, delta: f64) -> Result<Nodes, String> {
    if let Some((a, b, n)) = base.even() {
        let parts = (base.mesh() / delta * (1.0 + 1e-12)).floor() + 1.0;
        return even(a, b, n as f64 * parts);
    }
    let (mut v, mut e) = (vec![base.at(0)], vec![base.expr(0)]);
    for k in 1..=base.count() {
        let (a, b) = (base.at(k - 1), base.at(k));
        let m = ((b - a) / delta * (1.0 + 1e-12)).floor() + 1.0;
        for j in 1..m as usize {
            let s = j as f64 / m;
            v.push(a + (b - a) * s);
            // もとの点の式のまま割る（有理数かどうかが分かるように）
            let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
            let part = bin(BinOp::Div, bin(BinOp::Mul, Expr::Num(j as f64), bin(BinOp::Sub, base.expr(k), base.expr(k - 1))), Expr::Num(m));
            e.push(bin(BinOp::Add, base.expr(k - 1), part));
        }
        v.push(b);
        e.push(base.expr(k));
    }
    from_points(v, e)
}

/// 両端の間に、点を短い小数（有理数と分かる）で置く。`odd` なら小さい √2 の倍数を足して無理数にする
fn placed(base: &Nodes, delta: f64, inner: impl Iterator<Item = f64>, odd: bool) -> Result<Nodes, String> {
    let (a, b) = base.ends();
    let digits = (-(delta / 64.0).log10()).ceil() as i32;
    let step = 10f64.powi(digits);
    // 0.1 の倍数の割り算は、書いた小数と同じ値になる
    let round = |v: f64| if digits >= 0 { (v * step).round() / step } else { (v * step).round() * 10f64.powi(-digits) };
    let (mut v, mut e) = (vec![a], vec![base.expr(0)]);
    let small = 10f64.powi(digits.max(0) + 1);
    for p in inner {
        let p = round(p);
        let (at, expr) = if odd {
            let bit = Expr::Bin(BinOp::Div, Box::new(Expr::Call(Func::Sqrt, vec![Expr::Num(2.0)])), Box::new(Expr::Num(small)));
            (p + std::f64::consts::SQRT_2 / small, Expr::Bin(BinOp::Add, Box::new(Expr::Num(p)), Box::new(bit)))
        } else {
            (p, Expr::Num(p))
        };
        if at > v[v.len() - 1] && at < b {
            v.push(at);
            e.push(expr);
        }
    }
    v.push(b);
    e.push(base.expr(base.count()));
    from_points(v, e)
}
