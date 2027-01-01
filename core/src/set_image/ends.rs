//! 曲線の像の端の ○（文書 26 の SN11）。
//!
//! 像 {f(t) ∣ 条件} を「かつ」ごとの片（[`Piece`]）に分け、1 次の等式で入力を消す。入力が 1 つ残った片は曲線で、
//! 条件を数直線の上で解いた区間（[`crate::line_set`]）の端ごとに、内側からの極限の点を求める。その点が像の全体のほかの所で
//! 取られていなければ ○。ほかの所にあるかは、どの端も [`taken`] 1 つで決める（SN6 の所属の判定は、ここに差し込む）。
//!
//! 閉じた端は、その点が自分で取るので ○ にならない。遠くへ延びる端・振動して 1 点に近づかない端・媒介変数が ±∞ に行く端には付けない。

use std::sync::Arc;

use super::{chain, linear_bounds, source_domain};
use crate::equation::{Plot, Space};
use crate::eval::{self, Params, Program};
use crate::interval::Interval;
use crate::line_set::image::{one_side, regions};
use crate::line_set::signs::{Sign, Solver};
use crate::line_set::{solve_in, LineSet, Span};
use crate::logic::{Lit, Op};
use crate::mesh::Domain;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::Ctx;
use num_complex::Complex64;

/// 同じ点とみなす大きさ（座標の大きさに対して）
const NEAR: f64 = 1e-9;
/// 1 行の ○ を調べる時間の上限（ms）
const BUDGET_MS: f64 = 500.0;

type Bound = (Option<f64>, Option<f64>);

/// 「かつ」1 つの像。式の名前は `vars` だけ（スライダーは数にしてある）
#[derive(Debug, Clone)]
pub(super) struct Piece {
    items: Vec<Expr>,
    lits: Vec<Lit>,
    vars: Vec<String>,
    /// 等式で消した入力の式（値が無ければ、その点は集合に入らない）
    solved: Vec<Expr>,
    /// 1 次の条件から決めた、入力の範囲
    bounds: Vec<Bound>,
    /// 要素の成分ごとの、値の範囲（見込みのある片だけを調べる）。分からなければ None
    hull: Option<Vec<(f64, f64)>>,
}

/// 和の 1 つの部分
#[derive(Debug, Clone)]
pub(super) enum Part {
    Piece(Piece),
    /// 数え上げた点
    Points(Vec<[f64; 3]>),
}

/// 像集合の端を調べるもの
#[derive(Debug, Clone, Default)]
pub(super) struct Ends {
    own: Arc<Vec<Part>>,
    /// 像の全体（和の行なら、和の全部の部分）。None は、全体が分からない
    whole: Option<Arc<Vec<Part>>>,
}

fn sub(a: &Expr, b: &Expr) -> Expr {
    Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()))
}

fn program(e: &Expr, vars: &[String]) -> Option<Program> {
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    Program::compile_with(e, &names, &Params::new()).ok()
}

/// 値（実数でない・無いときは NaN）
fn value(p: &Program, at: &[f64]) -> f64 {
    let columns: Vec<&[f64]> = at.iter().map(std::slice::from_ref).collect();
    let mut out = [Complex64::default()];
    p.eval_batch(&columns, &mut out);
    eval::as_real(out[0])
}

/// `e` が `k·v + 残り`（k は 0 でない数）なら (k, 残り)。残りは v を使わない
fn linear_in(e: &Expr, v: &str) -> Option<(f64, Expr)> {
    let bin = |op, a, b| Expr::Bin(op, Box::new(a), Box::new(b));
    let number = |e: &Expr| program(e, &[]).map(|p| value(&p, &[])).filter(|k| k.is_finite());
    fn has(e: &Expr, v: &str) -> bool {
        e.uses_var(v)
    }
    Some(match e {
        Expr::Var(n) if n == v => (1.0, Expr::Num(0.0)),
        Expr::Neg(a) => {
            let (k, r) = linear_in(a, v)?;
            (-k, Expr::Neg(Box::new(r)))
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let sign = if *op == BinOp::Add { 1.0 } else { -1.0 };
            match (has(a, v), has(b, v)) {
                (true, false) => {
                    let (k, r) = linear_in(a, v)?;
                    (k, bin(*op, r, (**b).clone()))
                }
                (false, true) => {
                    let (k, r) = linear_in(b, v)?;
                    (sign * k, bin(*op, (**a).clone(), r))
                }
                _ => {
                    let ((k, r), (l, s)) = (linear_in(a, v)?, linear_in(b, v)?);
                    (k + sign * l, bin(*op, r, s))
                }
            }
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (c, u, first) = if has(a, v) { (b, a, false) } else { (a, b, true) };
            let (c0, (k, r)) = (number(c)?, linear_in(u, v)?);
            (c0 * k, if first { bin(BinOp::Mul, (**c).clone(), r) } else { bin(BinOp::Mul, r, (**c).clone()) })
        }
        Expr::Bin(BinOp::Div, a, b) if !has(b, v) => {
            let (d, (k, r)) = (number(b)?, linear_in(a, v)?);
            (k / d, bin(BinOp::Div, r, (**b).clone()))
        }
        _ => return None,
    })
    .filter(|(k, _)| k.is_finite() && *k != 0.0)
}

/// 等式から v = 式 を求める
fn solve_equation(l: &Lit, v: &str) -> Option<Expr> {
    for (a, b) in [(&l.l, &l.r), (&l.r, &l.l)] {
        if matches!(a, Expr::Var(n) if n == v) && !b.uses_var(v) {
            return Some(b.clone());
        }
    }
    let (k, rest) = linear_in(&sub(&l.l, &l.r), v)?;
    Some(Expr::Bin(BinOp::Div, Box::new(rest), Box::new(Expr::Num(-k))))
}

/// 整数の条件 v ∈ ℤ（sin(πv) = 0）か
fn integer(l: &Lit) -> bool {
    matches!((&l.l, &l.r), (Expr::Call(crate::functions::Func::Sin, _), Expr::Num(z)) if *z == 0.0 && l.op == Op::Eq)
}

/// 積 = 0 の等式（$xy=0$）を、因子ごとの枝に分ける。片方の因子が 0 でも、もう一方に値は要る（戻り値の 2 つ目）
fn factors(lits: Vec<Lit>) -> Vec<(Vec<Lit>, Vec<Expr>)> {
    let zero = |e: &Expr| matches!(e, Expr::Num(z) if *z == 0.0);
    let mut out = vec![(Vec::new(), Vec::new())];
    let mut todo: Vec<Lit> = lits.into_iter().rev().collect();
    while let Some(l) = todo.pop() {
        let product = match (&l.l, &l.r) {
            (Expr::Bin(BinOp::Mul, a, b), z) | (z, Expr::Bin(BinOp::Mul, a, b)) if l.op == Op::Eq && zero(z) => Some((a, b)),
            _ => None,
        };
        let Some((a, b)) = product else {
            out.iter_mut().for_each(|c| c.0.push(l.clone()));
            continue;
        };
        let one = |e: &Expr| factors(vec![Lit { l: e.clone(), op: Op::Eq, r: Expr::Num(0.0) }]);
        let sides: Vec<(Vec<Lit>, Expr)> = [(a, b), (b, a)].into_iter().flat_map(|(e, other)| one(e).into_iter().map(|c| (c.0, (**other).clone()))).collect();
        out = out
            .into_iter()
            .flat_map(|(c, d)| {
                sides.iter().map(move |(e, other)| {
                    let (mut c, mut d) = (c.clone(), d.clone());
                    c.extend(e.iter().cloned());
                    d.push(other.clone());
                    (c, d)
                }).collect::<Vec<_>>()
            })
            .collect();
    }
    out
}

impl Piece {
    fn new(mut items: Vec<Expr>, mut lits: Vec<Lit>, mut solved: Vec<Expr>) -> Option<Piece> {
        let mut vars = Vec::new();
        items.iter().chain(&solved).chain(lits.iter().flat_map(|l| [&l.l, &l.r])).for_each(|e| e.collect_vars(&mut vars));
        vars.sort();
        vars.dedup();
        while let Some((k, v, e)) = lits.iter().enumerate().filter(|(_, l)| l.op == Op::Eq && !integer(l)).find_map(|(k, l)| {
            vars.iter().rev().find_map(|v| {
                let e = solve_equation(l, v)?;
                // 整数の入力は、数に決まるときだけ消す
                let whole = lits.iter().any(|m| integer(m) && m.l.uses_var(v)) && vars.iter().any(|n| e.uses_var(n));
                (!whole).then(|| (k, v.clone(), e))
            })
        }) {
            lits.remove(k);
            let put = |x: &Expr| x.substitute(&|n| (n == v).then(|| e.clone()));
            items = items.iter().map(put).collect();
            solved = solved.iter().map(put).collect();
            lits = lits.iter().map(|l| Lit { l: put(&l.l), op: l.op, r: put(&l.r) }).collect();
            vars.retain(|n| *n != v);
            solved.push(e);
        }
        if vars.len() > 3 || items.iter().any(|e| program(e, &vars).is_none()) {
            return None;
        }
        // 1 次の条件からの範囲は、座標の名前にして今の道で決める
        let coords = ["x", "y", "z"].map(String::from);
        let rename = |e: &Expr| e.substitute(&|n| vars.iter().position(|v| v == n).map(|i| Expr::Var(coords[i].clone())));
        let chains: Vec<_> = lits
            .iter()
            .filter_map(|l| {
                let rel = match l.op {
                    Op::Eq => Rel::Eq,
                    Op::Lt => Rel::Lt,
                    Op::Le => Rel::Le,
                    Op::Ne => return None,
                };
                Some(chain(rename(&l.l), rel, rename(&l.r)))
            })
            .collect();
        let bounds: Vec<Bound> = linear_bounds(&chains, &coords, &Params::new())[..vars.len()].to_vec();
        let boxes: Vec<Interval> = bounds.iter().map(|b| (b.0.unwrap_or(f64::NEG_INFINITY), b.1.unwrap_or(f64::INFINITY))).map(|(a, b)| Interval::new(a.min(b), b.max(a))).collect();
        let hull = items.iter().map(|e| program(e, &vars).filter(Program::supports_interval).map(|p| p.eval_interval_dec(&boxes)).map(|r| (r.lo, r.hi))).collect();
        Some(Piece { items, lits, vars, solved, bounds, hull })
    }

    fn domain(&self, view: Domain) -> Option<Domain> {
        let mut b = [(None, None); 3];
        b[..self.bounds.len()].copy_from_slice(&self.bounds);
        source_domain(&b, view)
    }

    fn component(&self, k: usize) -> Expr {
        self.items.get(k).cloned().unwrap_or(Expr::Num(0.0))
    }

    /// 等式 1 つで決まる平面の曲線（$x^2+y^2=1$）なら、その等式
    fn implicit(&self) -> Option<&Lit> {
        let mut eqs = self.lits.iter().filter(|l| l.op == Op::Eq);
        eqs.next().filter(|_| self.vars.len() == 2 && eqs.next().is_none())
    }
}

/// 像集合の片を作る。スライダーが複素数のときなど、作れなければ None
pub(super) fn parts(items: &[Expr], clauses: &[Vec<Lit>], params: &Params) -> Option<Vec<Part>> {
    let mut names = Vec::new();
    items.iter().chain(clauses.iter().flatten().flat_map(|l| [&l.l, &l.r])).for_each(|e| e.collect_vars(&mut names));
    if names.iter().any(|n| params.get(n).is_some_and(|v| v.im != 0.0)) {
        return None;
    }
    let number = |e: &Expr| e.substitute(&|n| params.get(n).map(|v| Expr::Num(v.re)));
    clauses
        .iter()
        .flat_map(|c| factors(c.iter().map(|l| Lit { l: number(&l.l), op: l.op, r: number(&l.r) }).collect()))
        .map(|(lits, solved)| Piece::new(items.iter().map(number).collect(), lits, solved).map(Part::Piece))
        .collect()
}

impl Ends {
    pub(super) fn new(parts: Option<Vec<Part>>) -> Ends {
        let own = Arc::new(parts.unwrap_or_default());
        Ends { whole: (!own.is_empty()).then(|| own.clone()), own }
    }

    fn own(&self) -> impl Iterator<Item = &Piece> {
        self.own.iter().filter_map(|p| if let Part::Piece(p) = p { Some(p) } else { None })
    }
}

// ---------------------------------------------------------------- 和の全体

/// 図のうち、像の片か点の並びだけでできているもの
fn plot_parts(plot: &Plot, out: &mut Vec<Part>) -> Option<()> {
    match plot {
        Plot::SetImage(image) => out.extend(image.ends.whole.as_ref()?.iter().cloned()),
        Plot::Points { points, line: false, .. } => out.push(Part::Points(points.clone())),
        Plot::ComplexPlane { inner, .. } => plot_parts(inner, out)?,
        Plot::Multi(v) => v.iter().try_for_each(|p| plot_parts(p, out))?,
        _ => return None,
    }
    Some(())
}

/// 集合・条件の式の片（像集合でない部分: 領域・点）
fn formula_parts(f: &Formula, params: &Params, space: &Space) -> Option<Vec<Part>> {
    let lookup = crate::expand::set_def;
    let shown = space.shown();
    let (point, cond) = match crate::logic::as_set(f) {
        Some(SetE::Builder { point, cond }) => (point, *cond),
        Some(set) => {
            let k = crate::logic::arity(&set, &lookup).ok().filter(|k| (1..=3).contains(k))?;
            let names: Vec<Expr> = (0..k).map(|i| Expr::Var(format!(" end {i}"))).collect();
            let point = if k == 1 { names[0].clone() } else { Expr::Tuple(names) };
            let cond = crate::logic::member(&point, &set, &lookup).ok()?;
            (point, cond)
        }
        None => (Expr::Tuple(shown.iter().map(|n| Expr::Var(n.clone())).collect()), f.clone()),
    };
    let items = match crate::expand::expand(&point, params).ok()? {
        Expr::Tuple(v) => v,
        e => vec![e],
    };
    let mut clauses = crate::logic::clauses(&crate::expand::expand_big(&cond, params).ok()?, &shown, &lookup).ok()?;
    for l in clauses.iter_mut().flatten() {
        l.l = crate::expand::expand(&l.l, params).ok()?;
        l.r = crate::expand::expand(&l.r, params).ok()?;
    }
    parts(&items, &clauses, params)
}

fn each_image(plot: &mut Plot, f: &mut dyn FnMut(&mut super::Image)) {
    match plot {
        Plot::SetImage(image) => f(image),
        Plot::Multi(v) => v.iter_mut().for_each(|p| each_image(p, f)),
        _ => {}
    }
}

/// 和の行の部分の図（`formulas` は、そのもとの式。無ければ図だけから）に、和の全体を持たせる
pub(crate) fn join(plots: &mut [Plot], formulas: &[Formula], params: &Params, space: &Space) {
    let mut any = false;
    plots.iter_mut().for_each(|p| each_image(p, &mut |_| any = true));
    if !any {
        return;
    }
    let mut all = Vec::new();
    let mut known = true;
    for (k, plot) in plots.iter().enumerate() {
        let mut own = Vec::new();
        match plot_parts(plot, &mut own).map(|()| own).or_else(|| formula_parts(formulas.get(k)?, params, space)) {
            Some(p) => all.extend(p),
            None => known = false,
        }
    }
    let whole = known.then(|| Arc::new(all));
    plots.iter_mut().for_each(|p| each_image(p, &mut |image| image.ends.whole = whole.clone()));
}

// ---------------------------------------------------------------- 曲線の端

/// 曲線の端: 媒介変数の値、近づく点、点の見積もりの誤差（座標の大きさに対して）
struct End {
    t: f64,
    p: Vec<f64>,
    err: f64,
}

/// 入力が 1 つの片の、条件と値のある範囲と、取られない端の並び
fn curve_ends(piece: &Piece, dims: usize, view: Domain, solver: &Solver, size: f64, terms: usize) -> Vec<End> {
    let Some(dom) = piece.domain(view) else { return Vec::new() };
    let (lo, hi) = (dom.lo[0], dom.hi[0]);
    let (set, mut unsure) = solve_in(solver, std::slice::from_ref(&piece.lits), (lo, hi), terms);
    let items: Vec<Expr> = (0..dims).map(|k| piece.component(k)).collect();
    let mut out: Vec<End> = Vec::new();
    for span in set.spans.iter().filter(|s| !s.is_point()) {
        // 折れ目・値の無い所で分けた区間と、そこでの折れ目の無い式（組の 3 つ目は、端の点でも値があるか）
        type Cell = (f64, f64, Vec<(Expr, bool, bool)>);
        let mut cells: Vec<Cell> = vec![(span.lo, span.hi, Vec::new())];
        for e in items.iter().chain(&piece.solved) {
            let mut next = Vec::new();
            for (a, b, exprs) in cells {
                let (parts, pending) = regions(solver, e, a, b);
                unsure.extend(pending);
                for (a, b, e) in parts {
                    let d = solver.domain(&e, a, b);
                    for (k, &g) in d.gaps.iter().enumerate() {
                        let (p, q) = (d.xs[k], d.xs[k + 1]);
                        // 値があると区間演算で言えない所（1/(1 + 2^(1/t)) の 0 の近く）は、標本に値があればあるとみなす
                        let g = if g == Sign::Unknown && has_values(solver, &e, p, q) { Sign::Pos } else { g };
                        match g {
                            Sign::Undef => {}
                            Sign::Pos => {
                                let mut exprs: Vec<(Expr, bool, bool)> = exprs.iter().map(|(e, l, r)| (e.clone(), *l || p > a, *r || q < b)).collect();
                                exprs.push((e.clone(), d.at[k] == Sign::Pos, d.at[k + 1] == Sign::Pos));
                                next.push((p, q, exprs));
                            }
                            _ => unsure.push((p, q)),
                        }
                    }
                }
            }
            cells = next;
            if solver.late() && cells.len() > 1000 {
                return out;
            }
        }
        for (a, b, exprs) in &cells {
            for (x, dir) in [(*a, 1.0), (*b, -1.0)] {
                // 調べる範囲の端・決められなかった所の隣は、集合の端と言えない
                if x <= lo || x >= hi || unsure.iter().any(|u| u.0 <= x && x <= u.1) {
                    continue;
                }
                let defined = |e: &(Expr, bool, bool)| if dir > 0.0 { e.1 } else { e.2 };
                let limits: Option<Vec<f64>> = exprs[..dims].iter().map(|e| one_side(solver, &e.0, x, dir, defined(e)).filter(|v| v.is_finite())).collect();
                let Some(p) = limits else { continue };
                // その点を、そこで自分で取る（閉じた端・折れ目）
                let here = set.contains(x) && piece.solved.iter().all(|e| solver.value(e, x).v.is_finite());
                if here && items.iter().zip(&p).all(|(e, p)| (solver.value(e, x).v - p).abs() <= tolerance(&[*p], size)) {
                    continue;
                }
                let err = if exprs[..dims].iter().all(defined) { 1e-13 } else { 3e-10 };
                out.push(End { t: x, p, err });
            }
        }
    }
    out
}

/// 1 次の等式で入力を消せない曲線（$x^2+y^2=1,\ x>0$）の開いた端: 等式と、厳密な条件・≠ の境目との交点のうち、
/// まわりの小さい円の上に、条件の全部を満たす曲線の点があるもの（曲線がそこまで来ている）
fn implicit_ends(piece: &Piece, eq: &Lit, dims: usize, ctx: &Ctx) -> Vec<Vec<f64>> {
    let Some(dom) = piece.domain(ctx.dom) else { return Vec::new() };
    // 2 本の式の交点を求める道は、座標 3 つの式を使う
    let vars: Vec<String> = piece.vars.iter().cloned().chain([" end depth".to_string()]).collect();
    let compile = |l: &Lit| program(&sub(&l.l, &l.r), &vars);
    let Some(curve) = compile(eq) else { return Vec::new() };
    if has_area(&curve) {
        return Vec::new();
    }
    let conds: Vec<(Program, Op)> = piece.lits.iter().filter(|l| l.op != Op::Eq).filter_map(|l| Some((compile(l)?, l.op))).collect();
    let Some(items) = (0..dims).map(|k| program(&piece.component(k), &vars)).collect::<Option<Vec<_>>>() else { return Vec::new() };
    let radius = 1e-5 * (0..2).map(|a| dom.hi[a] - dom.lo[a]).fold(f64::INFINITY, f64::min);
    let holds = |u: &[f64; 3]| {
        conds.iter().all(|(g, op)| {
            let v = value(g, u);
            match op {
                Op::Ne => v.abs() > 1e-14,
                Op::Lt => v < -1e-14,
                _ => v <= 0.0,
            }
        })
    };
    let arrives = |c: &[f64; 3]| {
        const N: usize = 72;
        let at = |a: f64| [c[0] + radius * a.cos(), c[1] + radius * a.sin(), 0.0];
        let angle = |k: usize| std::f64::consts::TAU * (k as f64 + 0.123) / N as f64;
        let v: Vec<f64> = (0..=N).map(|k| value(&curve, &at(angle(k)))).collect();
        (0..N).any(|k| {
            if !(v[k] * v[k + 1] <= 0.0) {
                return false;
            }
            let (mut a, mut b) = (angle(k), angle(k + 1));
            for _ in 0..50 {
                let m = 0.5 * (a + b);
                if value(&curve, &at(m)) * v[k] > 0.0 { a = m } else { b = m }
            }
            holds(&at(b))
        })
    };
    let res = (ctx.implicit_resolution * 2).clamp(8, 1200);
    conds
        .iter()
        .filter(|c| matches!(c.1, Op::Lt | Op::Ne))
        // 境目の線をたどるほうが先: 2 本の線が交わる点（$x^2=y^2$ の原点）でも、位置が正確に決まる
        .flat_map(|(g, _)| [(g, &curve), (&curve, g)].into_iter().flat_map(|(f, g)| crate::system::flat_points(f, g, dom, res)))
        .filter(arrives)
        .map(|u| items.iter().map(|f| value(f, &u)).collect::<Vec<f64>>())
        .filter(|p| p.iter().all(|v| v.is_finite()))
        .collect()
}

/// (a, b) の両端へ近づく標本の全部に値があるか
fn has_values(s: &Solver, e: &Expr, a: f64, b: f64) -> bool {
    (1..100).map(|k| 0.8_f64.powi(k)).flat_map(|w| [a + (b - a) * w, b - (b - a) * w]).filter(|t| *t > a && *t < b).all(|t| s.value(e, t).v.is_finite())
}

/// 点 p のまわりで、同じ点とみなす幅。`size` は表示範囲の対角線
fn tolerance(p: &[f64], size: f64) -> f64 {
    NEAR * scale(p, size)
}

fn scale(p: &[f64], size: f64) -> f64 {
    p.iter().fold(0.1 * size, |m, v| m.max(v.abs()))
}

fn distance(p: &[f64], q: impl Iterator<Item = f64>) -> f64 {
    p.iter().zip(q).map(|(p, q)| if q.is_finite() { (p - q).abs() } else { f64::INFINITY }).fold(0.0, f64::max)
}

// ---------------------------------------------------------------- 所属（SN6 の判定を差し込む所）

/// 点 p が像の全体 `whole` に入るか（`tol` の幅で）。None は、時間で区切った。
/// SN6 の所属の判定（`logic::member`）が像を開けるようになったら、この関数の中身を差し替える
fn taken(p: &[f64], whole: &[Part], tol: f64, view: Domain, size: f64, terms: usize, late: &dyn Fn() -> bool) -> Option<bool> {
    let at = |k: usize| p.get(k).copied().unwrap_or(0.0);
    for part in whole {
        let hit = match part {
            Part::Points(v) => v.iter().any(|q| (0..3).all(|k| (q[k] - at(k)).abs() <= tol)),
            Part::Piece(q) => {
                if late() {
                    return None;
                }
                let outside = |(k, r): (usize, &(f64, f64))| !(r.0 - tol <= at(k) && at(k) <= r.1 + tol);
                let far = (q.items.len()..p.len()).any(|k| at(k).abs() > tol) || q.hull.as_ref().is_some_and(|h| h.iter().enumerate().any(outside));
                !far && match q.vars.len() {
                    0 => fixed_point(p, q, tol),
                    1 => on_curve(p, q, tol, view, size, terms),
                    _ => on_surface(p, q, tol, view),
                }
            }
        };
        if hit {
            return Some(true);
        }
    }
    Some(false)
}

/// 入力の無い片（点 1 つ）が p か
fn fixed_point(p: &[f64], q: &Piece, tol: f64) -> bool {
    let params = Params::new();
    let s = Solver::new("", &params, 1.0);
    let value = |e: &Expr| s.value(e, 0.0).v;
    distance(p, (0..p.len()).map(|k| value(&q.component(k)))) <= tol
        && q.solved.iter().all(|e| value(e).is_finite())
        && !solve_in(&s, std::slice::from_ref(&q.lits), (0.0, 1.0), 1).0.spans.is_empty()
}

/// 曲線の片が p を通るか。p へ近づくだけの開いた端は数えない
fn on_curve(p: &[f64], q: &Piece, tol: f64, view: Domain, size: f64, terms: usize) -> bool {
    let params = Params::new();
    let Some(dom) = q.domain(view) else { return false };
    let items: Vec<Expr> = (0..p.len()).map(|k| q.component(k)).collect();
    let Some(programs) = items.iter().map(|e| program(e, &q.vars)).collect::<Option<Vec<_>>>() else { return false };
    let d = |t: f64| distance(p, programs.iter().map(|f| value(f, &[t])));
    let mut lits = q.lits.clone();
    for (e, &v) in items.iter().zip(p) {
        lits.push(Lit { l: e.clone(), op: Op::Le, r: Expr::Num(v + tol) });
        lits.push(Lit { l: Expr::Num(v - tol), op: Op::Le, r: e.clone() });
    }
    // 描く範囲と、範囲に端の無い曲線は、その先（同じ点に戻る閉じた曲線など）も
    let near = (dom.lo[0], dom.hi[0]);
    let reach = 8.0 * near.0.abs().max(near.1.abs());
    let wide = (q.bounds[0].0.map_or(-reach, |_| near.0), q.bounds[0].1.map_or(reach, |_| near.1));
    let mut own: Option<Vec<End>> = None;
    for range in [Some(near), (wide != near).then_some(wide)].into_iter().flatten() {
        let solver = Solver::brief(&q.vars[0], &params, near.1 - near.0);
        let (set, unknown) = solve_in(&solver, std::slice::from_ref(&lits), range, terms);
        let set = set.inter(&values_exist(&solver, q, range));
        if set.spans.is_empty() && unknown.is_empty() {
            continue;
        }
        let ends = own.get_or_insert_with(|| {
            let solver = Solver::brief(&q.vars[0], &params, near.1 - near.0);
            curve_ends(q, p.len(), view, &solver, size, terms).into_iter().filter(|e| distance(p, e.p.iter().copied()) <= 2.0 * tol).collect()
        });
        let touches = |a: f64, b: f64| -> Vec<&End> {
            ends.iter().filter(|e| (a - e.t).max(e.t - b) <= 1e-10 * e.t.abs().max(1e-3 * (near.1 - near.0))).collect()
        };
        let floor = |e: &End| e.err.max(1e-14) * scale(p, size);
        for s in &set.spans {
            let at = touches(s.lo, s.hi);
            let on_end = |e: &End| (s.lo < e.t && passes(&d, e.t, s.lo, floor(e))) || (s.hi > e.t && passes(&d, e.t, s.hi, floor(e)));
            if at.is_empty() || at.iter().any(|e| on_end(e)) {
                return true;
            }
        }
        // 決められなかった所は、標本と、距離の谷で見る（端の無い先のほうは見ない）
        let holds = |t: f64| solve_in(&solver, std::slice::from_ref(&q.lits), (t, t), 1).0.contains(t);
        for (a, b) in unknown.into_iter().map(|(a, b)| (a.max(near.0), b.min(near.1))).filter(|(a, b)| a < b) {
            let at = touches(a, b);
            if at.iter().any(|e| (a < e.t && passes(&d, e.t, a, floor(e))) || (b > e.t && passes(&d, e.t, b, floor(e)))) {
                return true;
            }
            if at.is_empty() {
                let xs: Vec<f64> = (0..=512).map(|k| a + (b - a) * f64::from(k) / 512.0).collect();
                if valleys(&d, &xs).into_iter().any(|(t, low, _)| low <= tol && holds(t)) {
                    return true;
                }
            }
        }
    }
    false
}

/// 要素と、等式で消した入力に、値のある所
fn values_exist(s: &Solver, q: &Piece, range: (f64, f64)) -> LineSet {
    let mut set = LineSet { spans: vec![Span::closed(range.0, range.1)], complete: true };
    for e in &q.solved {
        let d = s.domain(e, range.0, range.1);
        let mut spans: Vec<Span> = d.xs.iter().zip(&d.at).filter(|(_, s)| **s != Sign::Undef).map(|(x, _)| Span::point(*x)).collect();
        spans.extend(d.gaps.iter().enumerate().filter(|(_, s)| **s != Sign::Undef).map(|(k, _)| Span::new(d.xs[k], d.xs[k + 1], true, true)));
        set = set.inter(&LineSet::of(spans, &|x| s.tol(x)));
    }
    set
}

/// 開いた端 `end` から `to` までの間に、距離 d が 0 になる所があるか: ずっと 0 か、近づく途中の谷で 0 になるか。
/// `floor` は、距離の丸めの大きさ
fn passes(d: &dyn Fn(f64) -> f64, end: f64, to: f64, floor: f64) -> bool {
    let w = to - end;
    if w.abs() <= 1e-10 * end.abs().max(1e-6) {
        return false;
    }
    let xs: Vec<f64> = (0..100).map(|k| end + w * 0.8_f64.powi(k)).filter(|x| *x != end).collect();
    if xs.iter().all(|x| d(*x) <= floor) {
        return true;
    }
    valleys(d, &xs).into_iter().any(|(_, low, side)| side > 10.0 * floor && low <= 1e-3 * side)
}

/// 距離の谷: (位置, 谷の底の値, 両隣の標本の小さいほうの値)
fn valleys(d: &dyn Fn(f64) -> f64, xs: &[f64]) -> Vec<(f64, f64, f64)> {
    let v: Vec<f64> = xs.iter().map(|x| d(*x)).collect();
    let mut out = Vec::new();
    for k in 1..xs.len().saturating_sub(1) {
        if !(v[k] <= v[k - 1] && v[k] <= v[k + 1]) {
            continue;
        }
        let (mut a, mut b) = (xs[k - 1], xs[k + 1]);
        let mut best = (xs[k], v[k]);
        for _ in 0..80 {
            let (p, q) = (a + 0.381_966 * (b - a), a + 0.618_034 * (b - a));
            let (dp, dq) = (d(p), d(q));
            if dp < best.1 {
                best = (p, dp);
            }
            if dq < best.1 {
                best = (q, dq);
            }
            if dp <= dq { b = q } else { a = p }
        }
        out.push((best.0, best.1, v[k - 1].min(v[k + 1])));
    }
    out
}

/// 入力が 2 つ以上の片（領域・曲面・1 次で解けない曲線）が p を通るか: 標本から近い点を選び、減衰つきのガウス・ニュートン法で p に合わせる
fn on_surface(p: &[f64], q: &Piece, tol: f64, view: Domain) -> bool {
    let n = q.vars.len();
    let Some(dom) = q.domain(view) else { return false };
    let compile = |e: &Expr| program(e, &q.vars);
    // 条件は (左 − 右, 関係)
    let Some(conds) = q.lits.iter().map(|l| compile(&sub(&l.l, &l.r)).map(|f| (f, l.op))).collect::<Option<Vec<_>>>() else { return false };
    let Some(items) = (0..p.len()).map(|k| compile(&q.component(k))).collect::<Option<Vec<_>>>() else { return false };
    let Some(solved) = q.solved.iter().map(compile).collect::<Option<Vec<_>>>() else { return false };
    // 入力を少し（tol だけ）動かしたときの値の動きを、条件の際の許しにする
    let holds = |u: &[f64]| {
        solved.iter().all(|f| value(f, u).is_finite())
            && conds.iter().all(|(f, op)| {
                let g = value(f, u);
                let slack: f64 = (0..n)
                    .map(|k| {
                        let mut w = u.to_vec();
                        w[k] += tol;
                        let a = value(f, &w);
                        w[k] = u[k] - tol;
                        let b = value(f, &w);
                        [a, b].into_iter().filter(|v| v.is_finite()).map(|v| (v - g).abs()).fold(0.0, f64::max)
                    })
                    .sum::<f64>()
                    + 1e-14;
                match op {
                    Op::Eq => g.abs() <= slack,
                    Op::Le => g <= slack,
                    Op::Lt => g < -slack,
                    Op::Ne => g.abs() > slack,
                }
            })
    };
    // 要素が入力そのものの組なら、入力は p から決まる
    let place = |v: &String| q.items.iter().position(|e| matches!(e, Expr::Var(n) if n == v));
    if let Some(at) = q.vars.iter().map(place).collect::<Option<Vec<_>>>() {
        // 成分の数が違う集合（⦃x∣…⦄ と平面の帯の和）の点は、この集合の点ではない
        let Some(u) = at.iter().map(|&k| p.get(k).copied()).collect::<Option<Vec<f64>>>() else { return false };
        return distance(p, items.iter().map(|f| value(f, &u))) <= tol && holds(&u);
    }
    let equations: Vec<&Program> = conds.iter().filter(|c| c.1 == Op::Eq).map(|c| &c.0).collect();
    let residual = |u: &[f64]| -> Vec<f64> { items.iter().zip(p).map(|(f, p)| value(f, u) - p).chain(equations.iter().map(|f| value(f, u))).collect() };
    let norm = |r: &[f64]| r.iter().map(|v| v * v).sum::<f64>();
    let per = if n == 2 { 24usize } else { 12 };
    let mut starts: Vec<(f64, Vec<f64>)> = (0..per.pow(n as u32))
        .map(|k| {
            let u: Vec<f64> = (0..n).map(|a| dom.lo[a] + (dom.hi[a] - dom.lo[a]) * ((k / per.pow(a as u32) % per) as f64 + 0.5) / per as f64).collect();
            (norm(&residual(&u)), u)
        })
        .filter(|s| s.0.is_finite())
        .collect();
    starts.sort_by(|a, b| a.0.total_cmp(&b.0));
    starts.into_iter().take(24).any(|(mut cost, mut u)| {
        let mut damp = 1e-3;
        for _ in 0..60 {
            let r = residual(&u);
            let columns: Vec<Vec<f64>> = (0..n)
                .map(|a| {
                    let h = 1e-6 * (dom.hi[a] - dom.lo[a]);
                    let (mut v, mut w) = (u.clone(), u.clone());
                    v[a] += h;
                    w[a] -= h;
                    residual(&v).iter().zip(residual(&w)).map(|(x, y)| (x - y) / (2.0 * h)).collect()
                })
                .collect();
            let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(a, b)| a * b).sum::<f64>();
            let mut m = [[0.0; 4]; 3];
            for a in 0..n {
                for b in 0..n {
                    m[a][b] = dot(&columns[a], &columns[b]);
                }
                m[a][a] += damp * (m[a][a] + 1e-12);
                m[a][3] = -dot(&columns[a], &r);
            }
            let Some(step) = solve_small(m, n) else { break };
            let v: Vec<f64> = u.iter().zip(step).map(|(a, b)| a + b).collect();
            let c = norm(&residual(&v));
            if c < cost {
                (u, cost, damp) = (v, c, damp * 0.1);
            } else {
                damp *= 10.0;
            }
            // 重なった根（s² = 0）は、残差が小さくても入力がまだ遠い: 進まなくなるまで続ける
            if cost == 0.0 || damp > 1e9 {
                break;
            }
        }
        cost.sqrt() <= tol && holds(&u)
    })
}

/// 3 つまでの連立 1 次方程式（右辺は 4 列目）
fn solve_small(mut m: [[f64; 4]; 3], n: usize) -> Option<[f64; 3]> {
    for k in 0..n {
        let best = (k..n).max_by(|&a, &b| m[a][k].abs().total_cmp(&m[b][k].abs()))?;
        m.swap(k, best);
        if !(m[k][k].abs() > 0.0) {
            return None;
        }
        let row = m[k];
        for (_, other) in m.iter_mut().enumerate().filter(|(i, _)| *i != k && *i < n) {
            let f = other[k] / row[k];
            other.iter_mut().zip(row).for_each(|(a, b)| *a -= f * b);
        }
    }
    let mut out = [0.0; 3];
    (0..n).for_each(|k| out[k] = m[k][3] / m[k][k]);
    out.iter().all(|v| v.is_finite()).then_some(out)
}

// ---------------------------------------------------------------- 図の ○

/// 曲線の像の ○ の位置（成分は `arity` 個ずつ）。`corners` は、領域と曲線の和の縁から来た候補（32 ビットに丸まっている）
pub(super) fn holes(ends: &Ends, arity: usize, corners: &[f64], ctx: &Ctx) -> Vec<f64> {
    let start = crate::timing::now_ms();
    let late = || !crate::mesh::fixed_timing() && crate::timing::now_ms() - start > BUDGET_MS;
    let terms = ctx.set_terms.clamp(10, 100_000);
    let size = super::diagonal(arity, ctx);
    // (点, 同じ点とみなす幅)
    let mut found: Vec<(Vec<f64>, f64)> = Vec::new();
    let mut cut = false;
    for piece in ends.own() {
        if late() {
            cut = true;
            break;
        }
        if let Some(eq) = piece.implicit() {
            found.extend(implicit_ends(piece, eq, arity, ctx).into_iter().map(|p| {
                let tol = tolerance(&p, size);
                (p, tol)
            }));
        }
        if piece.vars.len() != 1 {
            continue;
        }
        let params = Params::new();
        let width = piece.domain(ctx.dom).map_or(1.0, |d| d.hi[0] - d.lo[0]);
        let solver = Solver::brief(&piece.vars[0], &params, width);
        found.extend(curve_ends(piece, arity, ctx.dom, &solver, size, terms).into_iter().map(|e| {
            let tol = tolerance(&e.p, size);
            (e.p, tol)
        }));
    }
    found.extend(corners.chunks_exact(arity).filter(|p| p.iter().all(|v| v.is_finite())).map(|p| (p.to_vec(), 1e-6 * scale(p, size))));
    let mut out: Vec<f64> = Vec::new();
    let Some(whole) = &ends.whole else {
        if !found.is_empty() {
            crate::expand::add_note("曲線の端がほかの部分に入るか決められないので、端の ○ は付けていません");
        }
        return out;
    };
    for (p, tol) in found {
        // 重なる ○ は 1 つ（交点は 1e-9 の幅より少しずれて、式ごとに 1 つずつ出ることがある）
        if out.chunks_exact(arity).any(|q| distance(&p, q.iter().copied()) <= tol.max(1e-7 * size)) {
            continue;
        }
        match taken(&p, whole, tol, ctx.dom, size, terms, &late) {
            Some(true) => {}
            Some(false) => out.extend(p),
            None => {
                cut = true;
                break;
            }
        }
    }
    if cut {
        crate::expand::add_note("曲線の端の ○ は、時間の上限までに調べた分だけ");
    }
    out
}

/// 数直線の像（入力が 2 つ以上でも、有限の入力を入れれば 1 つになる。{m + t ∣ m ∈ {0, 1}, 0 ≤ t < 1}）の、取られない端。
/// 1 つにならない・調べきれないなら空
pub(super) fn line_holes(ends: &Ends, view: (f64, f64), terms: usize) -> Vec<f64> {
    use crate::line_set::image::{image, FAR};
    let params = Params::new();
    let pad = 0.01 * (view.1 - view.0);
    let (lo, hi) = (view.0 - pad, view.1 + pad);
    let Some(whole) = &ends.whole else { return Vec::new() };
    let mut set = LineSet::empty();
    for part in whole.iter() {
        let next = match part {
            Part::Points(v) => LineSet::of(v.iter().map(|p| Span::point(p[0])).collect(), &|_| 0.0),
            Part::Piece(q) if q.vars.len() <= 1 && q.solved.iter().all(|e| program(e, &[]).is_some()) => {
                let mut s = Solver::new(q.vars.first().map_or("", String::as_str), &params, hi - lo);
                s.near = 32.0_f64.max(2.0 * view.0.abs().max(view.1.abs()));
                let b = q.bounds.first().copied().unwrap_or((Some(0.0), Some(1.0)));
                let wide = |v: f64| 1e-3 * v.abs().max(1.0);
                let dom = (b.0.map_or(-FAR, |v| v - wide(v)).max(-FAR), b.1.map_or(FAR, |v| v + wide(v)).min(FAR));
                if dom.0 > dom.1 {
                    continue;
                }
                let (t, unknown) = solve_in(&s, std::slice::from_ref(&q.lits), dom, terms);
                image(&s, &q.component(0), &t, &unknown, (lo, hi))
            }
            Part::Piece(_) => return Vec::new(),
        };
        let complete = set.complete && next.complete;
        let spans = set.spans.into_iter().chain(next.spans).collect();
        set = LineSet { complete, ..LineSet::of(spans, &|x| NEAR * x.abs().max(1e-3 * (hi - lo))) };
    }
    if !set.complete {
        return Vec::new();
    }
    let mut out: Vec<f64> = set.spans.iter().flat_map(|s| [(s.lo, s.lo_open), (s.hi, s.hi_open)]).filter(|e| e.1 && e.0 > lo && e.0 < hi).map(|e| e.0).collect();
    out.dedup();
    out
}

/// 数直線の区間の開いた端 `xs` のうち、和の全体のどこにも無いもの
pub(super) fn free(ends: &Ends, xs: Vec<f64>, ctx: &Ctx) -> Vec<f64> {
    let Some(whole) = ends.whole.as_ref().filter(|w| !Arc::ptr_eq(w, &ends.own)) else { return xs };
    let (size, terms) = (super::diagonal(1, ctx), ctx.set_terms.clamp(10, 100_000));
    xs.into_iter().filter(|x| taken(&[*x], whole, tolerance(&[*x], size), ctx.dom, size, terms, &|| false) != Some(true)).collect()
}

/// 面積のある等式（$\lfloor x\rfloor+\lfloor y\rfloor=0$）か: 格子の線に乗らない ±10 の点のうち 3 個以上で 0
pub(super) fn has_area(f: &Program) -> bool {
    let point = |i: usize, j: usize| {
        let u = (i as f64 + (0.618_033_988_7 * (j as f64 + 1.0)).fract()) / 40.0;
        let v = (j as f64 + (0.414_213_562_4 * (i as f64 + 1.0)).fract()) / 40.0;
        [20.0 * u - 10.0, 20.0 * v - 10.0, 0.0]
    };
    (0..1600).filter(|k| value(f, &point(k % 40, k / 40)) == 0.0).take(3).count() == 3
}

/// 整数の条件か（[`super::boundary_of`]）
pub(super) fn is_integer(l: &Lit) -> bool {
    integer(l)
}

/// 組ごとの像の並び（[`super::discrete`]）に、和の全体を持たせる
pub(super) fn join_images(plot: &mut Plot, params: &Params, space: &Space) {
    if let Plot::Multi(v) = plot {
        join(v, &[], params, space);
    }
}
