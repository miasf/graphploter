//! 数直線の集合の上を動く $\forall x\in A\,\exists y\in A\,(x<y)$ を、標本でなく正確に決める道具（文書 34 の NS6 の D。デデキントの切断）。
//!
//! 条件が大小 $x<y$・$x\le c$ と所属 $x\in A$ だけなら、真偽は**点の並び方**だけで決まる: 区間の端・もう選んだ点（印）で数直線を分けると、
//! 1 つの隙間の中の有理数どうし（無理数どうし）は、印を動かさずに順序を保って移り合う。だから、文字 $x$ には印の全部と、隙間ごとに
//! 有理数 1 つ・無理数 1 つを入れてみれば、すべての点を調べたのと同じになる。
//!
//! 集合は、整数・整数でない有理数・無理数ごとの区間の並び（[`Line`]。端は丸めない値）で持つ。端が式に直せない集合は決めない

use std::cmp::Ordering;

use super::super::setmath::Num;
use crate::groebner::Rat;
use crate::parser::{BinOp, Expr, SetE};

/// 数の種類（[`Line`] の並びの順）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Whole,
    Ratio,
    Other,
}

type End = Option<(Num, bool)>;

/// 数直線の集合。種類ごとの点と区間の並び
#[derive(Debug, Clone)]
pub(super) struct Line([Vec<(End, End)>; 3]);

/// 数の種類。式から決められなければ None
pub(super) fn kind(n: &Num) -> Option<Kind> {
    match &n.q {
        Some(q) => Some(if q.0.denominator() == &crate::exact::num::Nat::ONE { Kind::Whole } else { Kind::Ratio }),
        // 丸めた数だけの値
        None if matches!(n.expr(), Expr::Num(_)) => None,
        None => match crate::belongs::rational(&n.expr())? {
            Ok(false) => Some(Kind::Other),
            _ => None,
        },
    }
}

/// 集合の、種類ごとの区間の並び。端の値がちょうどに決まらなければ None
pub(super) fn line(s: &SetE) -> Option<Line> {
    if matches!(s, SetE::Empty) {
        return Some(Line([Vec::new(), Vec::new(), Vec::new()]));
    }
    if crate::logic::arity(s, &crate::expand::set_def) != Ok(1) {
        return None;
    }
    let whole = crate::line_set::Span::new(f64::NEG_INFINITY, f64::INFINITY, true, true);
    let parts = super::super::measure::classes(s, whole, &crate::expand::sliders()).ok()?;
    let sure = |e: &End| e.as_ref().is_none_or(|(n, _)| kind(n).is_some());
    parts.iter().flatten().all(|(a, b)| sure(a) && sure(b)).then_some(Line(parts))
}

impl Line {
    /// 種類 `k` の数 `n` が入るか
    pub fn has(&self, n: &Num, k: Kind) -> bool {
        self.0[k as usize].iter().any(|(lo, hi)| {
            let above = lo.as_ref().is_none_or(|(a, open)| match n.cmp(a) {
                Ordering::Greater => true,
                Ordering::Equal => !open,
                Ordering::Less => false,
            });
            let below = hi.as_ref().is_none_or(|(b, open)| match n.cmp(b) {
                Ordering::Less => true,
                Ordering::Equal => !open,
                Ordering::Greater => false,
            });
            above && below
        })
    }

    /// 区間の端の全部
    pub fn marks(&self, out: &mut Vec<Num>) {
        out.extend(self.0.iter().flatten().flat_map(|(a, b)| [a, b]).flatten().map(|e| e.0.clone()));
    }
}

/// 印を小さい順に、同じものは 1 つに
pub(super) fn sorted(mut marks: Vec<Num>) -> Vec<Num> {
    marks.sort_by(Num::cmp);
    marks.dedup_by(|a, b| a.cmp(b) == Ordering::Equal);
    marks
}

/// 隙間 1 つの代表: 整数（あれば）・整数でない有理数・無理数
pub(super) struct Gap {
    pub whole: Option<Num>,
    pub ratio: Num,
    pub other: Num,
}

/// 小さい順の印で分けた隙間の全部（印が無ければ、数直線の全体の 1 つ）
pub(super) fn gaps(marks: &[Num]) -> Option<Vec<Gap>> {
    let mut out = Vec::new();
    for k in 0..=marks.len() {
        let (lo, hi) = (k.checked_sub(1).map(|j| &marks[j]), marks.get(k));
        let inside = |n: &Num| lo.is_none_or(|a| n.cmp(a) == Ordering::Greater) && hi.is_none_or(|b| n.cmp(b) == Ordering::Less);
        // 読みやすいように、幅のあるときは 1 つ分だけ離れた所で
        let middle = match (lo, hi) {
            (None, None) => 0.0,
            (Some(a), None) => a.v + 1.0,
            (None, Some(b)) => b.v - 1.0,
            (Some(a), Some(b)) => (a.v + b.v) / 2.0,
        };
        let part = |n: i128, d: i128| Rat::new(n, d).map(|q| Num::new(Expr::Num(q.f()), q.f(), Some(q)));
        let from = middle.floor() as i128;
        if middle.abs() > 1e15 {
            return None;
        }
        let whole = [from, from + 1, from - 1].into_iter().filter_map(|n| part(n, 1)).find(&inside);
        let ratio = [2i128, 3, 5, 10, 100, 1000, 100_000, 10_000_000, 1_000_000_000].into_iter().find_map(|d| {
            let n = (middle * d as f64).round() as i128;
            [n, n + 1, n - 1].into_iter().filter(|n| n % d != 0).filter_map(|n| part(n, d)).find(&inside)
        })?;
        // 有理数の代表の近くの無理数
        let other = (0..60).step_by(4).find_map(|k| {
            let small = Expr::Bin(BinOp::Div, Box::new(Expr::Call(crate::functions::Func::Sqrt, vec![Expr::Num(2.0)])), Box::new(Expr::Num(2f64.powi(k + 2))));
            let near = Num::new(small, std::f64::consts::SQRT_2 / 2f64.powi(k + 2), None);
            Some(ratio.add(&near)).filter(&inside)
        })?;
        out.push(Gap { whole, ratio, other });
    }
    Some(out)
}

/// 数直線の集合の包含 $a\subseteq b$（$a$ にあって $b$ に無い数。含まれるなら `Ok(())`）。決められなければ None
pub(super) fn includes(a: &SetE, b: &SetE) -> Option<Result<(), Num>> {
    let (a, b) = (line(a)?, line(b)?);
    let mut marks = Vec::new();
    a.marks(&mut marks);
    b.marks(&mut marks);
    let marks = sorted(marks);
    let out = |n: &Num, k: Kind| a.has(n, k) && !b.has(n, k);
    for m in &marks {
        if out(m, kind(m)?) {
            return Some(Err(m.clone()));
        }
    }
    for g in gaps(&marks)? {
        let all = [(g.whole, Kind::Whole), (Some(g.ratio), Kind::Ratio), (Some(g.other), Kind::Other)];
        if let Some(n) = all.into_iter().find_map(|(n, k)| n.filter(|n| out(n, k))) {
            return Some(Err(n));
        }
    }
    Some(Ok(()))
}

/// 数 1 つの所属
pub(super) fn member(n: &Num, s: &SetE) -> Option<bool> {
    Some(line(s)?.has(n, kind(n)?))
}
