//! 数直線の集合（文書 26 の 2.4）: 点と区間の並び。図（線・点・○）・像の端・包含の主張・量化の範囲が、同じ値から答える。
//!
//! 条件から作る [`solve`]（中は `line_set/signs.rs`）、和・共通部分・補集合、像 [`LineSet::map`]（中は `line_set/image.rs`）

pub(crate) mod image;
pub(crate) mod signs;

use crate::eval::Params;
use crate::functions::Func;
use crate::logic::{Lit, Op};
use crate::parser::{BinOp, Constant, Expr};
pub use signs::set_budget_ms;
use signs::{Cut, Sign, Solver};

/// 区間 1 つ（`lo == hi` で両端が閉じていれば点）。端は ±∞ でもよい（そのときは開いた端とする）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    pub lo: f64,
    pub hi: f64,
    pub lo_open: bool,
    pub hi_open: bool,
}

impl Span {
    /// 区間。無限の端は開いた端にする
    pub fn new(lo: f64, hi: f64, lo_open: bool, hi_open: bool) -> Span {
        Span { lo, hi, lo_open: lo_open || lo.is_infinite(), hi_open: hi_open || hi.is_infinite() }
    }

    /// 閉区間 [lo, hi]
    pub fn closed(lo: f64, hi: f64) -> Span {
        Span::new(lo, hi, false, false)
    }

    /// 点 1 つ
    pub fn point(x: f64) -> Span {
        Span::closed(x, x)
    }

    /// 空か: 端が逆か、1 点でどちらかの端が開いている（端が数でないときも空）
    pub fn is_empty(&self) -> bool {
        !(self.lo < self.hi || (self.lo == self.hi && !self.lo_open && !self.hi_open))
    }

    /// 点 1 つか
    pub fn is_point(&self) -> bool {
        self.lo == self.hi && !self.is_empty()
    }

    /// x が入るか（端は開閉のとおり。丸めの許しは入れない）
    pub fn contains(&self, x: f64) -> bool {
        (self.lo < x || (self.lo == x && !self.lo_open)) && (x < self.hi || (x == self.hi && !self.hi_open))
    }
}

/// 数直線の集合。`spans` は小さい順で、重ならず、つながるもの（[0, 1) と [1, 2]）は 1 つにまとめてあり、空の区間は無い
#[derive(Debug, Clone, PartialEq)]
pub struct LineSet {
    pub spans: Vec<Span>,
    /// 全部を見つけたと言えるか。false は「ほかにもあるかもしれない」（時間で区切った・区間演算で無いと言えなかった）
    pub complete: bool,
}

impl LineSet {
    /// 空集合
    pub fn empty() -> LineSet {
        LineSet { spans: Vec::new(), complete: true }
    }

    pub fn contains(&self, x: f64) -> bool {
        self.spans.iter().any(|s| s.contains(x))
    }

    /// 区間の並び（順・重なりは自由）から作る。`tol(x)` より近い端は同じ点とみなす
    pub fn of(mut spans: Vec<Span>, tol: &dyn Fn(f64) -> f64) -> LineSet {
        spans.retain(|s| !s.is_empty());
        // 近い端を 1 つの値にそろえる（閉じた端の値を先に取る）
        let mut ends: Vec<(f64, bool)> = spans.iter().flat_map(|s| [(s.lo, s.lo_open), (s.hi, s.hi_open)]).collect();
        ends.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut groups: Vec<(f64, f64, f64, bool)> = Vec::new();
        for (x, open) in ends {
            match groups.last_mut() {
                Some(g) if x == g.0 || (g.0.is_finite() && x - g.0 <= tol(g.0)) => {
                    g.1 = x;
                    if g.3 && !open {
                        (g.2, g.3) = (x, false);
                    }
                }
                _ => groups.push((x, x, x, open)),
            }
        }
        let place = |x: f64| groups[groups.partition_point(|g| g.1 < x).min(groups.len() - 1)].2;
        for s in &mut spans {
            (s.lo, s.hi) = (place(s.lo), place(s.hi));
        }
        spans.retain(|s| !s.is_empty());
        spans.sort_by(|a, b| a.lo.total_cmp(&b.lo).then(a.lo_open.cmp(&b.lo_open)));
        let mut out: Vec<Span> = Vec::with_capacity(spans.len());
        for s in spans {
            match out.last_mut() {
                Some(l) if s.lo < l.hi || (s.lo == l.hi && !(s.lo_open && l.hi_open)) => {
                    if s.hi > l.hi {
                        (l.hi, l.hi_open) = (s.hi, s.hi_open);
                    } else if s.hi == l.hi {
                        l.hi_open &= s.hi_open;
                    }
                }
                _ => out.push(s),
            }
        }
        LineSet { spans: out, complete: true }
    }

    /// 和
    pub fn union(&self, o: &LineSet) -> LineSet {
        let spans = self.spans.iter().chain(&o.spans).copied().collect();
        LineSet { complete: self.complete && o.complete, ..LineSet::of(spans, &|_| 0.0) }
    }

    /// 共通部分
    pub fn inter(&self, o: &LineSet) -> LineSet {
        let mut spans = Vec::new();
        for a in &self.spans {
            for b in o.spans.iter().filter(|b| b.lo <= a.hi && a.lo <= b.hi) {
                let (lo, lo_open) = if a.lo > b.lo { (a.lo, a.lo_open) } else if b.lo > a.lo { (b.lo, b.lo_open) } else { (a.lo, a.lo_open || b.lo_open) };
                let (hi, hi_open) = if a.hi < b.hi { (a.hi, a.hi_open) } else if b.hi < a.hi { (b.hi, b.hi_open) } else { (a.hi, a.hi_open || b.hi_open) };
                spans.push(Span { lo, hi, lo_open, hi_open });
            }
        }
        LineSet { complete: self.complete && o.complete, ..LineSet::of(spans, &|_| 0.0) }
    }

    /// `dom` の中での補集合
    pub fn complement(&self, dom: Span) -> LineSet {
        let mut spans = Vec::new();
        let (mut lo, mut lo_open) = (dom.lo, dom.lo_open);
        for s in &self.spans {
            spans.push(Span { lo, hi: s.lo, lo_open, hi_open: !s.lo_open });
            (lo, lo_open) = (s.hi, !s.hi_open);
        }
        spans.push(Span { lo, hi: dom.hi, lo_open, hi_open: dom.hi_open });
        spans.retain(|s| !s.is_empty());
        let out = LineSet { spans, complete: self.complete };
        out.inter(&LineSet { spans: vec![dom], complete: true })
    }

    /// 像 {f(t) ∣ t ∈ この集合}（`var` は f の変数。係数の名前の値は `params`）。±∞ まで続く区間は、極限で端を決める
    pub fn map(&self, f: &Expr, var: &str, params: &Params) -> LineSet {
        let size = self.spans.iter().flat_map(|s| [s.lo, s.hi]).filter(|x| x.is_finite()).fold(10.0, |m: f64, x| m.max(2.0 * x.abs()));
        let mut solver = Solver::new(var, params, size);
        solver.near = 32.0_f64.max(size);
        let spans = self.spans.iter().map(|s| Span { lo: s.lo.max(-image::FAR), hi: s.hi.min(image::FAR), ..*s }).collect();
        let t = LineSet { spans, complete: self.complete };
        let out = image::image(&solver, f, &t, &[], (f64::NEG_INFINITY, f64::INFINITY));
        LineSet { complete: out.complete && self.complete, ..out }
    }

    /// ±∞ まで続く所を [lo, hi] の端で切る。切った端は閉じた端（集合の本当の端ではないので、○ を付けない）。[lo, hi] の外だけの半直線は取る
    pub(crate) fn clipped(&self, lo: f64, hi: f64) -> LineSet {
        let mut out = self.clone();
        // 画面の座標（32 ビット）に収まらない端も、±∞ と同じ。切らない側（端が無限）では、大きいだけの有限の端 e¹⁰⁰ を ∞ にしない
        for s in &mut out.spans {
            if s.lo < -1e30 && lo.is_finite() {
                s.lo = f64::NEG_INFINITY;
            }
            if s.hi > 1e30 && hi.is_finite() {
                s.hi = f64::INFINITY;
            }
        }
        out.spans.retain(|s| !(s.hi == f64::INFINITY && s.lo >= hi) && !(s.lo == f64::NEG_INFINITY && s.hi <= lo));
        for s in &mut out.spans {
            if s.lo == f64::NEG_INFINITY {
                (s.lo, s.lo_open) = (lo, lo.is_infinite());
            }
            if s.hi == f64::INFINITY {
                (s.hi, s.hi_open) = (hi, hi.is_infinite());
            }
        }
        out
    }
}

/// 条件が成り立つか（`Maybe` は決められなかった）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Truth {
    No,
    Yes,
    Maybe,
}

/// 選言標準形の条件（変数 1 つ）を、`dom` の中で解く
pub fn solve(clauses: &[Vec<Lit>], var: &str, params: &Params, dom: (f64, f64)) -> Result<LineSet, String> {
    for l in clauses.iter().flatten() {
        for e in [&l.l, &l.r] {
            crate::eval::Program::compile_with(e, &[var], params)?;
        }
    }
    let solver = Solver::new(var, params, dom.1 - dom.0);
    Ok(solve_in(&solver, clauses, dom, usize::MAX).0)
}

/// 選言標準形の条件（変数 1 つ。全部コンパイルできるもの）を、`dom` か数直線の全体で解く（点の所属の ∃。文書 26 の SN6）
pub(crate) fn solve_all(clauses: &[Vec<Lit>], var: &str, params: &Params, dom: Option<(f64, f64)>) -> LineSet {
    let mut solver = Solver::new(var, params, 10.0);
    solver.near = 32.0;
    solve_in(&solver, clauses, dom.unwrap_or((-image::FAR, image::FAR)), 4096).0
}

/// [`solve`] の中身。戻り値の 2 つ目は、決められなかった区間。`terms` は、範囲の決まらない整数を調べる数
pub(crate) fn solve_in(s: &Solver, clauses: &[Vec<Lit>], dom: (f64, f64), terms: usize) -> (LineSet, Vec<(f64, f64)>) {
    let mut spans = Vec::new();
    let mut unknown = Vec::new();
    for c in clauses {
        if c.iter().any(|l| is_integer(l, s.var)) {
            integers(s, c, dom, terms, &mut spans, &mut unknown);
            continue;
        }
        let Some(cut) = clause(s, &c.iter().collect::<Vec<_>>(), dom) else { continue };
        for (k, (&x, &t)) in cut.xs.iter().zip(&cut.at).enumerate() {
            match t {
                Truth::Yes => spans.push(Span::point(x)),
                Truth::Maybe => unknown.push((x, x)),
                Truth::No => {}
            }
            match cut.gaps.get(k) {
                Some(Truth::Yes) => spans.push(Span { lo: x, hi: cut.xs[k + 1], lo_open: true, hi_open: true }),
                Some(Truth::Maybe) => unknown.push((x, cut.xs[k + 1])),
                _ => {}
            }
        }
    }
    let mut set = LineSet::of(spans, &|x| s.tol(x));
    unknown.retain(|u| !set.spans.iter().any(|p| p.lo <= u.0 && u.1 <= p.hi && (u.0 < u.1 || p.contains(u.0))));
    set.complete = unknown.is_empty() && !s.sampled.get();
    (set, unknown)
}

/// x ∈ ℤ（`logic.rs` が sin(πx) = 0 に書き直したもの）で、x が変数そのものか
fn is_integer(l: &Lit, var: &str) -> bool {
    let Expr::Call(Func::Sin, args) = &l.l else { return false };
    let ([Expr::Bin(BinOp::Mul, a, b)], Op::Eq, Expr::Num(0.0)) = (args.as_slice(), l.op, &l.r) else { return false };
    let is = |a: &Expr, b: &Expr| *a == Expr::Const(Constant::Pi) && matches!(b, Expr::Var(v) if v == var);
    is(a, b) || is(b, a)
}

/// 原子「左 関係 右」の、符号を見る式
fn difference(l: &Lit) -> Expr {
    match (&l.l, &l.r) {
        (l, Expr::Num(0.0)) => l.clone(),
        (Expr::Num(0.0), r) => Expr::Neg(Box::new(r.clone())),
        (l, r) => Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone())),
    }
}

fn holds(op: Op, s: Sign) -> Truth {
    let yes = match s {
        Sign::Unknown => return Truth::Maybe,
        Sign::Undef => false,
        Sign::Neg => op != Op::Eq,
        Sign::Zero => matches!(op, Op::Eq | Op::Le),
        Sign::Pos => op == Op::Ne,
    };
    if yes { Truth::Yes } else { Truth::No }
}

/// 原子の成り立つ所
fn atom(s: &Solver, l: &Lit, lo: f64, hi: f64) -> Cut<Truth> {
    // ±∞ との比べは、左右の値があるかだけで決まる
    let side = |e: &Expr, sign: i32| {
        let sign = if sign > 0 { Sign::Pos } else { Sign::Neg };
        s.domain(e, lo, hi).map(|d| if d == Sign::Pos { sign } else { d })
    };
    let signs = match (l.l.infinity_sign(), l.r.infinity_sign()) {
        (Some(a), None) => side(&l.r, a),
        (None, Some(b)) => side(&l.l, -b),
        _ => s.signs(&difference(l), lo, hi),
    };
    signs.map(|v| holds(l.op, v))
}

/// 1 次の条件か（先に解いて、ほかの条件を調べる範囲をせばめる）
fn is_linear(s: &Solver, l: &Lit) -> bool {
    fn linear(e: &Expr, var: &str) -> bool {
        match e {
            Expr::Var(_) => true,
            Expr::Neg(a) => linear(a, var),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => linear(a, var) && linear(b, var),
            Expr::Bin(BinOp::Mul, a, b) => (!a.uses_var(var) && linear(b, var)) || (!b.uses_var(var) && linear(a, var)),
            Expr::Bin(BinOp::Div, a, b) => !b.uses_var(var) && linear(a, var),
            e => !e.uses_var(var),
        }
    }
    linear(&l.l, s.var) && linear(&l.r, s.var)
}

/// 「かつ」1 つの成り立つ所（成り立つ所を含むいちばん狭い範囲だけを返す）。どこでも成り立たなければ None
fn clause(s: &Solver, lits: &[&Lit], dom: (f64, f64)) -> Option<Cut<Truth>> {
    let mut acc = Cut::uniform(dom.0, dom.1, Truth::Yes);
    let mut order: Vec<&Lit> = lits.to_vec();
    // 速く解けるものから（1/x ≥ 1 を sin(π/x) = 0 の後にすると、時間を使い切って、分かるはずの範囲も決まらなくなる）
    order.sort_by_key(|l| if is_linear(s, l) { 0 } else if s.is_fraction(&difference(l)) { 1 } else { 2 });
    for l in order {
        let (lo, hi) = (acc.xs[0], acc.xs[acc.xs.len() - 1]);
        let and = |a: Truth, b: Truth| match (a, b) {
            (Truth::No, _) | (_, Truth::No) => Truth::No,
            (Truth::Yes, Truth::Yes) => Truth::Yes,
            _ => Truth::Maybe,
        };
        acc = acc.combine(&atom(s, l, lo, hi), |x| s.tol(x), and);
        let n = acc.xs.len();
        let from = (0..n).find(|&i| acc.at[i] != Truth::No || acc.gaps.get(i).is_some_and(|g| *g != Truth::No))?;
        let to = (0..n).rev().find(|&i| acc.at[i] != Truth::No || (i > 0 && acc.gaps[i - 1] != Truth::No))?;
        acc = Cut { xs: acc.xs[from..=to].to_vec(), at: acc.at[from..=to].to_vec(), gaps: acc.gaps[from..to].to_vec() };
    }
    Some(acc)
}

/// 整数の条件のある「かつ」1 つ: 1 次の条件の範囲の整数を、0 に近い順に全部調べる。数に上限は付けず、時間で区切る
/// （範囲の決まらない ±∞ の側は `terms` 個まで）
fn integers(s: &Solver, lits: &[Lit], dom: (f64, f64), terms: usize, spans: &mut Vec<Span>, unknown: &mut Vec<(f64, f64)>) {
    let rest: Vec<&Lit> = lits.iter().filter(|l| !is_integer(l, s.var)).collect();
    let linear: Vec<&Lit> = rest.iter().copied().filter(|l| is_linear(s, l)).collect();
    let Some(cut) = clause(s, &linear, dom) else { return };
    let (lo, hi) = (cut.xs[0], cut.xs[cut.xs.len() - 1]);
    let (first, last) = (lo.ceil(), hi.floor());
    if first > last {
        return;
    }
    // ∞ との比べは、上の範囲（[`clause`]）で済んでいる
    let finite = |l: &&&Lit| l.l.infinity_sign().is_none() && l.r.infinity_sign().is_none();
    let exprs: Vec<(Expr, Op)> = rest.iter().filter(finite).map(|l| (difference(l), l.op)).collect();
    let endless = lo <= -image::FAR || hi >= image::FAR;
    let start = 0.0_f64.clamp(first, last);
    // 0 に近い順に、両側へ
    let (mut up, mut down) = (start, start - 1.0);
    let mut count = 0usize;
    while up <= last || down >= first {
        if (endless && count >= terms) || (count % 16 == 0 && s.late()) {
            if up <= last {
                unknown.push((up, last));
            }
            if down >= first {
                unknown.push((first, down));
            }
            break;
        }
        for k in [&mut up, &mut down].into_iter().enumerate() {
            let (side, k) = k;
            if (side == 0 && *k > last) || (side == 1 && *k < first) {
                continue;
            }
            count += 1;
            s.out_of_time();
            if exprs.iter().all(|(e, op)| holds(*op, s.sign_at(e, *k)) == Truth::Yes) {
                spans.push(Span::point(*k + 0.0));
            }
            *k += if side == 0 { 1.0 } else { -1.0 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans() {
        let half = Span::new(0.0, 1.0, true, false);
        assert!(!half.contains(0.0) && half.contains(0.5) && half.contains(1.0) && !half.contains(1.5));
        assert!(Span::point(2.0).is_point() && Span::point(2.0).contains(2.0));
        assert!(Span::new(2.0, 2.0, true, false).is_empty() && Span::closed(1.0, 0.0).is_empty() && Span::closed(f64::NAN, 1.0).is_empty());
        let ray = Span::closed(0.0, f64::INFINITY);
        assert!(ray.hi_open && !ray.lo_open && !ray.is_empty() && ray.contains(1e300));
        let set = LineSet { spans: vec![half, Span::point(3.0)], complete: true };
        assert!(set.contains(3.0) && !set.contains(2.0) && !LineSet::empty().contains(0.0));
    }

    fn lits(src: &str) -> Vec<Vec<Lit>> {
        let f = crate::parser::parse_formula(src, &[]).unwrap_or_else(|_| panic!("{src}"));
        crate::logic::clauses(&f, &["x".into(), "y".into(), "z".into()], &|_| None).unwrap()
    }

    fn solved(src: &str) -> LineSet {
        solve(&lits(src), "x", &Params::default(), (-5.0, 5.0)).unwrap()
    }

    /// 零点は倍精度のまま（1e-12 まで）
    #[test]
    fn zeros_in_double_precision() {
        use std::f64::consts::{FRAC_PI_2, PI};
        let cases: [(&str, Vec<f64>); 8] = [
            ("cos(x)=0", vec![-1.5 * PI, -FRAC_PI_2, FRAC_PI_2, 1.5 * PI]),
            ("sin(x)=1", vec![-1.5 * PI, FRAC_PI_2]),
            ("abs(x-1)=2", vec![-1.0, 3.0]),
            ("2^x=8", vec![3.0]),
            ("(x+2)^2<=0", vec![-2.0]),
            ("x^2=2", vec![-(2f64.sqrt()), 2f64.sqrt()]),
            ("x^2-2*sqrt(2)*x+2=0", vec![2f64.sqrt()]),
            ("e^x=2", vec![2f64.ln()]),
        ];
        for (src, want) in cases {
            let got = solved(src);
            assert!(got.complete && got.spans.len() == want.len(), "{src}: {got:?}");
            for (s, w) in got.spans.iter().zip(want) {
                assert!(s.is_point() && (s.lo - w).abs() <= 1e-12, "{src}: {s:?} と {w}");
            }
        }
    }

    #[test]
    fn set_operations() {
        let whole = Span::new(f64::NEG_INFINITY, f64::INFINITY, true, true);
        let (a, b) = (LineSet::of(vec![Span::closed(0.0, 2.0)], &|_| 0.0), LineSet::of(vec![Span::closed(1.0, 3.0), Span::point(5.0)], &|_| 0.0));
        assert_eq!(a.union(&b).spans, [Span::closed(0.0, 3.0), Span::point(5.0)]);
        assert_eq!(a.inter(&b).spans, [Span::closed(1.0, 2.0)]);
        // A ∖ B = [0, 1)
        assert_eq!(a.inter(&b.complement(whole)).spans, [Span::new(0.0, 1.0, false, true)]);
        assert_eq!(b.complement(whole).complement(whole), b);
        let halves = LineSet::of(vec![Span::new(1.0, 2.0, true, false), Span::new(0.0, 1.0, false, true)], &|_| 0.0);
        assert_eq!(halves.spans.len(), 2);
        assert_eq!(halves.union(&LineSet::of(vec![Span::point(1.0)], &|_| 0.0)).spans, [Span::closed(0.0, 2.0)]);
        assert!(LineSet::empty().complement(Span::closed(0.0, 1.0)).contains(0.0));
    }

    #[test]
    fn images_know_which_ends_are_taken() {
        let f = |src: &str| crate::parser::parse(src).unwrap();
        let line = LineSet { spans: vec![Span::new(f64::NEG_INFINITY, f64::INFINITY, true, true)], complete: true };
        let map = |set: &LineSet, src: &str| set.map(&f(src), "x", &Params::default());
        assert_eq!(map(&line, "x/sqrt(1+x^2)").spans, [Span::new(-1.0, 1.0, true, true)]);
        assert_eq!(map(&line, "x/(1+x^2)").spans, [Span::closed(-0.5, 0.5)]);
        assert_eq!(map(&line, "x^2").spans, [Span::new(0.0, f64::INFINITY, false, true)]);
        let half = LineSet { spans: vec![Span::new(-1.0, 2.0, true, true)], complete: true };
        assert_eq!(map(&half, "x^2").spans, [Span::new(0.0, 4.0, false, true)]);
    }
}
