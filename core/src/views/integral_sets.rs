//! 条件に積分のある数直線の集合 $\{x\mid\int_{-2}^2e^{-t^2}\cos(xt)\,dt>1\}$ を、見えている範囲で調べて区間の並びにする。
//!
//! 積分を開いた式は長く、数直線の全体を区間演算で解く道（`line_set`）は、時間が切れるまで何も見つけられない。ここは、見えている範囲に
//! 等しい間隔の点を取り、両辺の差の符号の変わる所を二分法で詰める。範囲の外と、点の間に収まる狭い所は調べないので、いつも近似と書く。
//! 値の決まらない所（積分の誤差が大きい）は描かず、そう書く。続けて決まる所が無ければ、今までの道に任せる

use crate::eval::{Params, Program};
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 見えている範囲に取る点の数
const POINTS: usize = 1200;
/// 値の決まる点が、続けてこの数より少ない所は、決まらない所とみなす（誤差の見積もりがたまたま小さい、飛び飛びの点）
const RUN: usize = 12;

/// 差 l − r と、関係
struct Side {
    gap: Program,
    rel: Rel,
}

/// 条件の木（葉は [`Side`] の番号）
enum Tree {
    Leaf(usize),
    Always,
    And(Vec<Tree>),
    Or(Vec<Tree>),
    Not(Box<Tree>),
}

fn read(f: &Formula, v: &str, params: &Params, sides: &mut Vec<Side>) -> Option<Tree> {
    let mut all = |list: &[Formula]| list.iter().map(|g| read(g, v, params, sides)).collect::<Option<Vec<_>>>();
    match f {
        Formula::True => Some(Tree::Always),
        Formula::And(list) => all(list).map(Tree::And),
        Formula::Or(list) => all(list).map(Tree::Or),
        Formula::Not(g) => read(g, v, params, sides).map(|t| Tree::Not(Box::new(t))),
        Formula::In(Expr::Var(w), SetE::Numbers('ℝ')) if w == v => Some(Tree::Always),
        Formula::Chain(c) => {
            let mut out = Vec::new();
            for (pair, rel) in c.exprs.windows(2).zip(&c.rels) {
                let gap = Expr::Bin(BinOp::Sub, Box::new(pair[0].clone()), Box::new(pair[1].clone()));
                let gap = crate::expand::expand(&gap, params).ok()?;
                sides.push(Side { gap: Program::compile_with(&gap, &[v], params).ok()?, rel: *rel });
                out.push(Tree::Leaf(sides.len() - 1));
            }
            Some(Tree::And(out))
        }
        _ => None,
    }
}

/// 差の符号から、条件が成り立つか
fn holds(t: &Tree, sides: &[Side], sign: &[i32]) -> bool {
    match t {
        Tree::Always => true,
        Tree::And(v) => v.iter().all(|t| holds(t, sides, sign)),
        Tree::Or(v) => v.iter().any(|t| holds(t, sides, sign)),
        Tree::Not(t) => !holds(t, sides, sign),
        Tree::Leaf(k) => match sides[*k].rel {
            Rel::Eq => sign[*k] == 0,
            Rel::Lt => sign[*k] < 0,
            Rel::Le => sign[*k] <= 0,
            Rel::Gt => sign[*k] > 0,
            Rel::Ge => sign[*k] >= 0,
        },
    }
}

fn values(p: &Program, xs: &[f64]) -> Vec<f64> {
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    p.eval_batch(&[xs], &mut out);
    out.into_iter().map(crate::eval::as_real).collect()
}

fn sign(v: f64) -> i32 {
    if v > 0.0 { 1 } else if v < 0.0 { -1 } else { 0 }
}

/// 条件に積分のある集合を、見えている範囲での区間の並びに。ほかの集合・調べられない集合は None
pub(crate) fn seen(s: &SetE, params: &Params) -> Option<SetE> {
    let SetE::Builder { point: Expr::Var(v), cond } = s else { return None };
    if !super::topology::integrated(s) {
        return None;
    }
    let [x0, x1, ..] = crate::expand::view_box();
    if !(x0.is_finite() && x1.is_finite() && x1 > x0) {
        return None;
    }
    let mut sides = Vec::new();
    let tree = read(cond, v, params, &mut sides)?;
    let xs: Vec<f64> = (0..=POINTS).map(|k| x0 + (x1 - x0) * k as f64 / POINTS as f64).collect();
    // 符号の変わる所
    let mut cuts: Vec<f64> = Vec::new();
    let gaps: Vec<Vec<f64>> = sides.iter().map(|s| values(&s.gap, &xs)).collect();
    // 値の決まる点。決まる所と決まらない所の境（決まる側の点）でも分ける
    let mut known: Vec<bool> = (0..xs.len()).map(|k| gaps.iter().all(|g| g[k].is_finite())).collect();
    let mut k = 0;
    while k < known.len() {
        let end = (k..known.len()).find(|&j| known[j] != known[k]).unwrap_or(known.len());
        if known[k] && end - k < RUN {
            known[k..end].fill(false);
        }
        k = end;
    }
    if !known.contains(&true) {
        return None;
    }
    let edges: Vec<f64> = (1..xs.len()).filter(|&k| known[k] != known[k - 1]).map(|k| if known[k] { xs[k] } else { xs[k - 1] }).collect();
    cuts.extend(&edges);
    for (s, at) in sides.iter().zip(&gaps) {
        cuts.extend((0..xs.len()).filter(|&k| known[k] && at[k] == 0.0).map(|k| xs[k]));
        for k in 1..xs.len() {
            if known[k - 1] && known[k] && at[k - 1] * at[k] < 0.0 {
                let (mut a, mut b) = (xs[k - 1], xs[k]);
                for _ in 0..60 {
                    let mid = 0.5 * (a + b);
                    if mid <= a || mid >= b {
                        break;
                    }
                    if sign(values(&s.gap, &[mid])[0]) == sign(at[k - 1]) { a = mid } else { b = mid }
                }
                cuts.push(0.5 * (a + b));
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() <= 1e-12 * (1.0 + b.abs()));
    let signs = |x: f64| -> Vec<i32> { sides.iter().map(|s| sign(values(&s.gap, &[x])[0])).collect() };
    // 境目の上では、そこで変わる差を 0 とみなす
    let settled = |x: f64| known[(((x - x0) / (x1 - x0) * POINTS as f64).round().max(0.0) as usize).min(POINTS)];
    let defined = |x: f64| settled(x) && sides.iter().all(|s| values(&s.gap, &[x])[0].is_finite());
    let on = |x: f64| -> bool {
        if edges.contains(&x) {
            return holds(&tree, &sides, &signs(x));
        }
        let (l, r) = (signs(x - 1e-9 * (1.0 + x.abs())), signs(x + 1e-9 * (1.0 + x.abs())));
        let here: Vec<i32> = signs(x).into_iter().zip(l.iter().zip(&r)).map(|(s, (l, r))| if l != r { 0 } else { s }).collect();
        holds(&tree, &sides, &here)
    };
    // 境目で分けた区間ごとに、真ん中で調べる（見えている範囲の端までの区間は、その先へ続くものとして描く）
    let ends: Vec<f64> = std::iter::once(f64::NEG_INFINITY).chain(cuts).chain([f64::INFINITY]).collect();
    let mut found: Vec<(f64, f64, bool, bool)> = Vec::new();
    for w in ends.windows(2) {
        let (lo, hi) = (w[0].max(x0), w[1].min(x1));
        if w[0].is_finite() && on(w[0]) {
            match found.last_mut() {
                Some(l) if l.1 == w[0] => l.3 = false,
                _ => found.push((w[0], w[0], false, false)),
            }
        }
        let mid = 0.5 * (lo + hi);
        if lo < hi && defined(mid) && holds(&tree, &sides, &signs(mid)) {
            match found.last_mut() {
                Some(l) if l.1 == w[0] && !l.3 => (l.1, l.3) = (w[1], true),
                _ => found.push((w[0], w[1], true, true)),
            }
        }
    }
    // 決まらない所の端の点だけなのは、集合の点が 1 つという意味ではない
    found.retain(|f| f.0 < f.1 || !edges.contains(&f.0));
    let number = |x: f64| if x < 0.0 { Expr::Neg(Box::new(Expr::Num(-x))) } else { Expr::Num(x) };
    let sets = found.into_iter().map(|(lo, hi, lo_open, hi_open)| if lo == hi { SetE::Finite(vec![number(lo)]) } else { SetE::Interval { lo: number(lo), hi: number(hi), lo_open, hi_open } });
    crate::expand::add_note("見えている範囲を細かい間隔で調べた近似です（範囲の外と、間隔より狭い所は調べていません）");
    if known.contains(&false) {
        crate::expand::add_note("積分の値が決まらない所は描いていません");
    }
    Some(sets.reduce(|a, b| SetE::Union(Box::new(a), Box::new(b))).unwrap_or(SetE::Empty))
}
