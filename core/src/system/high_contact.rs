//! 2 本の曲線が高い次数で触れながら横切る交点（$y=\tan x$ と $y=x$ の原点。3 重の根）。
//!
//! ふつうの交点はニュートン法で寄せるが、3 重より高い根では 1 歩で誤差が 2/3 にしか縮まず、決まった回数で寄り切らないので捨てていた
//! （$\sin x = x$ の交点が 1 つも無い図になっていた）。$F_1=0$ の線分の両端で $F_2$ の符号が違うなら、そのあたりに必ず交点があるので、二分で詰める。

use super::{newton_onto_in, values_of};
use crate::eval::{OpView, Program};
use crate::functions::Func;
use crate::mesh::Domain;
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

/// 値が跳びうる式か
pub(crate) fn may_jump(f: &Program) -> bool {
    f.has_stairs() || f.branch_sites() > 0 || f.view().0.iter().any(|op| matches!(op, OpView::Call(Func::Piece | Func::Heaviside | Func::Sign | Func::Floor | Func::Ceil | Func::Round | Func::Mod, _)))
}

/// 値が跳ぶ式 `f` が、点 p で本当に 0 か。p のすぐそばのいちばん短い小数の点（跳びの所ちょうど）での値を、1 マス `h` 先の値と比べる。
/// $y=\lfloor x\rfloor$ と $y=\frac x2-2$ の $(-2,-3)$ は、左から近づくと 0 だが、$x=-2$ では $\lfloor x\rfloor=-2$ なので交点でない
pub(super) fn holds(f: &Program, p: [f64; 3], h: f64) -> bool {
    let q = nearest_short(p, h);
    let around = values_of(f)(&[[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].map(|d| [q[0] + h * d[0], q[1] + h * d[1], q[2]]));
    let size = around.into_iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    values_of(f)(&[q])[0].abs() <= 1e-3 * size
}

/// 曲線 `f1` = 0 の線分 a → b の上で、`f2` の符号が入れ替わる所ちょうど（跳びなら、その位置）
pub(super) fn jump_between(f1: &Program, f2: &Program, [mut a, mut b]: [[f64; 3]; 2], h: f64) -> Option<[f64; 3]> {
    let below = values_of(f2)(&[a])[0] < 0.0;
    for _ in 0..40 {
        let m = [0, 1, 2].map(|c| 0.5 * (a[c] + b[c]));
        let v = values_of(f2)(&[m])[0];
        if v.is_nan() {
            return None;
        }
        if (v < 0.0) == below { a = m } else { b = m }
    }
    // 弦の上の点なので、曲線の上へ寄せてから、短い小数にする
    newton_onto_in(&[f1], &[b], h, 2)[0].map(|p| nearest_short(p, h))
}

/// 曲線 `f1` = 0 が表示範囲の縁にちょうど乗る点（折れ線の端の頂点は縁から 10⁻⁶ ほど内側なので、縁の上だけの解 (5, 5) を見ない）
pub(super) fn on_border(f1: &Program, points: &[[f64; 3]], dom: Domain, h: f64) -> Vec<[f64; 3]> {
    let mut out: Vec<[f64; 3]> = Vec::new();
    for p in points {
        for (c, edge) in [(0, dom.lo[0]), (0, dom.hi[0]), (1, dom.lo[1]), (1, dom.hi[1])] {
            if (p[c] - edge).abs() > 1e-3 * h {
                continue;
            }
            let mut q = *p;
            q[c] = edge;
            let o = 1 - c;
            for _ in 0..4 {
                let d = 1e-5 * h;
                let at = |s: f64| std::array::from_fn(|k| if k == o { q[k] + s } else { q[k] });
                let v = values_of(f1)(&[at(0.0), at(d), at(-d)]);
                let step = v[0] * 2.0 * d / (v[1] - v[2]);
                if step.is_finite() && step.abs() <= h {
                    q[o] -= step;
                }
            }
            let q = nearest_short(q, h);
            if !out.contains(&q) {
                out.push(q);
            }
        }
    }
    out
}

/// 点 p から 10⁻⁵ マスの中の、いちばん短い小数の点
fn nearest_short(p: [f64; 3], h: f64) -> [f64; 3] {
    [0, 1, 2].map(|c| if c < 2 { crate::boundary::outline::shortest(p[c] - 1e-5 * h, p[c] + 1e-5 * h) } else { p[c] })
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
    let short = nearest_short(p, h);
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
