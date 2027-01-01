//! 2 本の曲線が高い次数で触れながら横切る交点（$y=\tan x$ と $y=x$ の原点。3 重の根）。
//!
//! ふつうの交点はニュートン法で寄せるが、3 重より高い根では 1 歩で誤差が 2/3 にしか縮まず、決まった回数で寄り切らないので捨てていた
//! （$\sin x = x$ の交点が 1 つも無い図になっていた）。$F_1=0$ の線分の両端で $F_2$ の符号が違うなら、そのあたりに必ず交点があるので、二分で詰める。

use super::{newton_onto_in, values_of};
use crate::eval::{OpView, Program};
use crate::functions::Func;
use crate::parser::BinOp;

/// 極のありうる式か（変数で割る・負の累乗・tan・Γ など）
pub(super) fn has_poles(f: &Program) -> bool {
    let (ops, _) = f.view();
    let constant = |k: &usize| matches!(ops[*k], OpView::Const(_));
    ops.iter().any(|op| match op {
        OpView::Bin(BinOp::Div, _, b) => !constant(b),
        OpView::Bin(BinOp::Pow, _, b) => !matches!(ops[*b], OpView::Const(c) if c.re >= 0.0),
        OpView::Call(Func::Tan | Func::Sec | Func::Csc | Func::Cot | Func::Gamma, _) => true,
        _ => false,
    })
}

/// 曲線 `f1` = 0 の線分 a → b（両端で `f2` の符号が違う）のあたりの、`f2` = 0 の点。値が小さくならない所（極・跳び）は None。
///
/// 折れ線の頂点は曲線から 10⁻⁶ ほどずれていて、触れている 2 本の曲線の差はそれより小さい。頂点を曲線の上へ寄せてから、
/// 線分を両側へ 1 本分ずつ延ばした範囲で、符号の変わる所を選び直す
pub(super) fn bisect(f1: &Program, f2: &Program, [a, b]: [[f64; 3]; 2], h: f64) -> Option<[f64; 3]> {
    let value = |p: [f64; 3]| values_of(f2)(&[p])[0];
    let on = |s: f64| -> Option<([f64; 3], f64)> {
        let p = newton_onto_in(&[f1], &[[0, 1, 2].map(|c| a[c] + s * (b[c] - a[c]))], h, 2)[0]?;
        Some((p, value(p))).filter(|q| q.1.is_finite())
    };
    let line: Vec<(f64, f64)> = [-1.0, 0.0, 0.5, 1.0, 2.0].into_iter().filter_map(|s| on(s).map(|q| (s, q.1))).collect();
    let first = line.iter().fold(0.0f64, |m, q| m.max(q.1.abs()));
    // 符号の変わる区間が、極のこともある。零点に詰まるものが出るまで見る
    line.windows(2).filter(|w| (w[0].1 < 0.0) != (w[1].1 < 0.0)).find_map(|w| close_in(&on, w, first)).map(|p| shorten(f1, f2, p, h))
}

/// 区間 `w`（両端の位置と値）の中の零点。値が小さくならなければ None
fn close_in(on: &dyn Fn(f64) -> Option<([f64; 3], f64)>, w: &[(f64, f64)], first: f64) -> Option<[f64; 3]> {
    let ((mut lo, below), mut hi) = (w[0], w[1].0);
    let mut best = (f64::INFINITY, [0.0; 3]);
    for _ in 0..50 {
        let mid = 0.5 * (lo + hi);
        let (p, g) = on(mid)?;
        if g.abs() <= best.0 {
            best = (g.abs(), p);
        }
        if g == 0.0 {
            break;
        }
        if (g < 0.0) == (below < 0.0) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (best.0 <= 1e-6 * first).then_some(best.1)
}

/// 点 p のすぐそばの、いちばん短い小数の点
fn shorten(f1: &Program, f2: &Program, p: [f64; 3], h: f64) -> [f64; 3] {
    // 差が丸めに埋もれる幅（10⁻⁸ ほど）の中では、どの点でも 0 に見える。いちばん短い小数の点でも 0 なら、それを答えにする
    let short = [0, 1, 2].map(|c| if c < 2 { crate::boundary::outline::shortest(p[c] - 1e-5 * h, p[c] + 1e-5 * h) } else { p[c] });
    let same = |f: &Program| values_of(f)(&[short])[0].abs() <= values_of(f)(&[p])[0].abs().max(1e-15 * (short[0].abs() + short[1].abs()));
    if same(f1) && same(f2) { short } else { p }
}

/// 曲線 `f1` = 0 に沿って点 p の両脇（1/100 マス先）へ進むと、`f2` の符号が変わるか。向きの決まらない点（`f1` の特異点）・進めない点は真
pub(super) fn crosses(f1: &Program, f2: &Program, p: [f64; 3], h: f64) -> bool {
    let d = 1e-5 * h;
    let at = |x: f64, y: f64| [p[0] + x, p[1] + y, p[2]];
    let v = values_of(f1)(&[at(d, 0.0), at(-d, 0.0), at(0.0, d), at(0.0, -d)]);
    let g = [v[0] - v[1], v[2] - v[3]];
    let l = g[0].hypot(g[1]);
    if !(l.is_finite() && l > 0.0) {
        return true;
    }
    let step = [-g[1] / l * 0.01 * h, g[0] / l * 0.01 * h];
    let sides = newton_onto_in(&[f1], &[at(step[0], step[1]), at(-step[0], -step[1])], h, 2);
    let (Some(a), Some(b)) = (sides[0], sides[1]) else { return true };
    let w = values_of(f2)(&[a, b]);
    !(w[0] < 0.0 && w[1] < 0.0 || w[0] > 0.0 && w[1] > 0.0)
}
