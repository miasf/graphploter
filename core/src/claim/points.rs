//! 包含の主張（[`super::sets`]）で、格子の点のほかに調べる点（#387）: 集合を作っている条件の境目・角・孤立した点。
//!
//! 格子（1 次元 1001 点・2 次元 101 × 101・3 次元 41³）だけでは、孤立した点 `(x − 2.03)² + y² = 0`・曲線や線分だけの部分・
//! 閉じた端（$x^2 \le 2$ と $x^2 < 2$ の違い）・除いた 1 点を見落とす。両側の集合の条件（選言標準形の原子 `左 関係 右`）の
//! $g = 左 - 右$ から、次の点を作る:
//!
//! - 境目と角: 原子 1〜次元の数の組ごとに、格子のマスで全部の $g$ の符号が変わる所から、$g_1 = g_2 = \dots = 0$ へニュートン法で寄せた点
//! - 孤立した点・格子より小さい部分: 符号が変わらずに $\lvert g\rvert$ が谷になる所を細かく降りた点と、途中で符号が変わればその境目
//! - 角どうしの真ん中（端を含まない線分・区間の中の点）と、それを等式の曲線に寄せた点
//!
//! 反例にするのは、左の条件を丸めの程度で満たし、右の条件を満たさないと言い切れる点だけ（[`Members::refutes`]）。
//! 見つからないことは証明ではない

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::logic::Op;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};
use num_complex::Complex64 as C;

/// 調べる原子の数・原子の組の数・組ごとのマスの数・谷の数・真ん中を取る角の数の上限（主張の行は打つたびに計算するので、短い時間で終える）
const MAX_ATOMS: usize = 24;
const MAX_GROUPS: usize = 200;
const MAX_SEEDS: usize = 300;
const MAX_VALLEYS: usize = 60;
const MAX_CORNERS: usize = 30;

/// 点の列（成分ごと）
pub(super) type Cols = Vec<Vec<f64>>;

struct Atom {
    l: Program,
    r: Program,
    op: Op,
    source: crate::logic::Lit,
}

impl Atom {
    /// 値の無い点（$1/x$ の $x=0$・$\ln 0$）を無限大と計算したものは、条件に入れない。辺が ∞ そのものなら別
    fn holds(&self, l: f64, r: f64) -> bool {
        let missing = |v: f64, e: &Expr| !v.is_finite() && e.infinity_sign().is_none();
        !missing(l, &self.source.l) && !missing(r, &self.source.r) && holds(self.op, l, r)
    }
}

/// 文字がどんな実数でも、式の値が入る範囲 [下, 上]（丸めの分は外へ広げる。分からなければ全部の実数）
fn reach(e: &Expr, params: &Params) -> [f64; 2] {
    const ALL: [f64; 2] = [f64::NEG_INFINITY, f64::INFINITY];
    let go = |e: &Expr| reach(e, params);
    // 0 はちょうどのまま（平方の下の端）
    let wide = |[a, b]: [f64; 2]| if a.is_nan() || b.is_nan() { ALL } else { [a - 1e-14 * a.abs().min(f64::MAX), b + 1e-14 * b.abs().min(f64::MAX)] };
    let times = |a: f64, b: f64| if a == 0.0 || b == 0.0 { 0.0 } else { a * b };
    let ends = |v: [f64; 4]| [v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max)];
    let size = |[a, b]: [f64; 2]| [if a <= 0.0 && b >= 0.0 { 0.0 } else { a.abs().min(b.abs()) }, a.abs().max(b.abs())];
    wide(match e {
        Expr::Num(v) if v.is_finite() => [*v, *v],
        Expr::Var(n) => match params.get(n) {
            Some(v) if v.im == 0.0 && v.re.is_finite() && !n.starts_with('#') => [v.re, v.re],
            _ => ALL,
        },
        Expr::Neg(a) => {
            let [a, b] = go(a);
            [-b, -a]
        }
        Expr::Bin(BinOp::Add, a, b) => {
            let ([a, b], [c, d]) = (go(a), go(b));
            [a + c, b + d]
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let ([a, b], [c, d]) = (go(a), go(b));
            [a - d, b - c]
        }
        Expr::Bin(BinOp::Mul, a, b) if a == b => size(go(a)).map(|v| v * v),
        Expr::Bin(BinOp::Mul, a, b) => {
            let ([a, b], [c, d]) = (go(a), go(b));
            ends([times(a, c), times(a, d), times(b, c), times(b, d)])
        }
        Expr::Bin(BinOp::Pow, a, n) => match **n {
            Expr::Num(n) if n > 0.0 && n <= 64.0 && n % 2.0 == 0.0 => size(go(a)).map(|v| v.powi(n as i32)),
            _ => ALL,
        },
        Expr::Call(Func::Abs, v) if v.len() == 1 => size(go(&v[0])),
        Expr::Call(Func::Sin | Func::Cos, v) if v.len() == 1 => [-1.0, 1.0],
        Expr::Call(Func::Sqrt, v) if v.len() == 1 => [go(&v[0])[0].max(0.0).sqrt(), f64::INFINITY],
        Expr::Call(Func::Exp, v) if v.len() == 1 => {
            let [a, b] = go(&v[0]);
            [a.exp(), b.exp()]
        }
        _ => ALL,
    })
}

/// 点が集合に属するかの条件（原子と、「かつ」のかたまりの並び）
pub(super) struct Members {
    atoms: Vec<Atom>,
    clauses: Vec<Vec<usize>>,
}

/// 原子が成り立つか（[`super::sets`] の格子・有限集合の判定と、境目の点の判定）。
/// = と ≤ は、丸めの程度（10⁻¹¹）の差を許す。< と ≠ は、値が等しいとみなせる（10⁻¹³）ときだけ成り立たない。
/// 許す差を広く取ると、$\lvert x-y\rvert<10^{-12}$ の中の点 (0, 0) を「入らない」と言う
fn holds(op: Op, a: f64, b: f64) -> bool {
    let size = 1.0 + a.abs().max(b.abs());
    match op {
        Op::Lt => a < b - 1e-13 * size,
        Op::Le => a <= b + 1e-11 * size,
        Op::Eq => (a - b).abs() <= 1e-11 * size,
        Op::Ne => (a - b).abs() > 1e-13 * size,
    }
}

impl Members {
    pub(super) fn new(s: &SetE, dim: usize, params: &Params) -> Result<Members, String> {
        let lookup = crate::expand::set_def;
        if super::line::broken_image(s) {
            return Err("集合の条件を正確に解けません（とびのある関数の像）".into());
        }
        let vars: Vec<String> = (0..dim).map(|i| format!("#pt{i}")).collect();
        let point = if dim == 1 { Expr::Var(vars[0].clone()) } else { Expr::Tuple(vars.iter().map(|v| Expr::Var(v.clone())).collect()) };
        let cond = crate::logic::member(&point, s, &lookup)?;
        let names: Vec<&str> = vars.iter().map(String::as_str).collect();
        let mut out = Members { atoms: Vec::new(), clauses: Vec::new() };
        // 像（t について解けるもの）は、∃ を正確に消してから（文書 26 の SN12）
        let cond = if crate::logic::has_quantifier(&cond, &lookup) {
            let [x0, x1, ..] = crate::expand::view_box();
            let opts = crate::logic::QuantOptions { samples: 16, view: (x0, x1), coords: vars.clone(), ranges: Vec::new() };
            let (f, notes) = crate::logic::eliminate(&cond, params, &opts, &lookup)?;
            if let Some(n) = notes.first() {
                return Err(format!("集合の条件を正確に解けません（{n}）"));
            }
            f
        } else {
            cond
        };
        for clause in crate::logic::clauses(&cond, &[], &lookup)? {
            let mut ids = Vec::new();
            for lit in clause {
                if let Some(k) = out.atoms.iter().position(|a| a.source == lit) {
                    ids.push(k);
                    continue;
                }
                let side = |e: &Expr| -> Result<Program, String> {
                    let e = super::sets::expanded(e, params)?;
                    Program::compile_with(&e, &names, params).map_err(|err| crate::eval::param_error(err.clone(), || err))
                };
                out.atoms.push(Atom { l: side(&lit.l)?, r: side(&lit.r)?, op: lit.op, source: lit });
                ids.push(out.atoms.len() - 1);
            }
            out.clauses.push(ids);
        }
        Ok(out)
    }

    /// 条件を式のまま組み直した論理式（点の成分は `#pt0`・`#pt1`・…）
    fn formula(&self) -> Formula {
        let atom = |&k: &usize| {
            let lit = &self.atoms[k].source;
            let chain = |rel| Formula::Chain(Chain { exprs: vec![lit.l.clone(), lit.r.clone()], rels: vec![rel], pos: vec![0, 0] });
            match lit.op {
                Op::Lt => chain(Rel::Lt),
                Op::Le => chain(Rel::Le),
                Op::Eq => chain(Rel::Eq),
                Op::Ne => Formula::Ne(lit.l.clone(), lit.r.clone()),
            }
        };
        Formula::Or(self.clauses.iter().map(|c| Formula::And(c.iter().map(atom).collect())).collect())
    }

    /// 「左に入る点は、どれも右に入る」の真偽が、文の判定（`judge`）で決まるなら、それ
    pub(super) fn decided(&self, right: &Members, dim: usize, params: &Params) -> Option<bool> {
        if self.impossible(params) {
            return Some(true);
        }
        let inside = Formula::Implies(Box::new(self.formula()), Box::new(right.formula()));
        let all = (0..dim).rev().fold(inside, |f, i| Formula::Quant { exists: false, var: format!("#pt{i}"), range: None, body: Box::new(f) });
        crate::judge::holds(&all, params)
    }

    /// 値の範囲だけで、どのかたまりにも入る点が無いと決まるか（$(x^2+y^2-1)^2=-0.1$ の左は、どこでも 0 以上）
    fn impossible(&self, params: &Params) -> bool {
        let never = |a: &Atom| {
            let ([l, top], [r, end]) = (reach(&a.source.l, params), reach(&a.source.r, params));
            match a.op {
                Op::Lt => l >= end,
                Op::Le => l > end,
                Op::Eq => l > end || r > top,
                Op::Ne => false,
            }
        };
        self.clauses.iter().all(|c| c.iter().any(|&k| never(&self.atoms[k])))
    }

    /// 値の範囲だけで空と決まる集合か
    pub(super) fn vacant(s: &SetE, dim: usize, params: &Params) -> bool {
        Members::new(s, dim, params).is_ok_and(|m| m.impossible(params))
    }

    /// 書いたとおりの数の点 p（格子の点）が属するか。小数の比べで差が小さすぎる原子は、式のまま比べる
    /// （$(x^2+y^2-4)^6=0$ の左は、円から $0.01$ 離れた所でも $10^{-12}$）。決められなければ None
    pub(super) fn settled(&self, p: &[f64], params: &Params) -> Option<bool> {
        let cols: Cols = p.iter().map(|&v| vec![v]).collect();
        let put = |e: &Expr| e.substitute(&|v| v.strip_prefix("#pt").and_then(|i| i.parse::<usize>().ok()).and_then(|i| p.get(i)).map(|&x| if x < 0.0 { Expr::Neg(Box::new(Expr::Num(-x))) } else { Expr::Num(x) }));
        let atom = |a: &Atom| -> Option<bool> {
            let (l, r) = (values(&a.l, &cols)[0], values(&a.r, &cols)[0]);
            if l.is_infinite() || r.is_infinite() {
                // すぐ隣でも無限大なら、桁あふれ（値はある）。そうでなければ、値の無い点
                let near: Cols = p.iter().enumerate().map(|(i, &v)| vec![v + 1e-7 * (1.0 + i as f64 / 3.0)]).collect();
                let spills = |f: &Program, e: &Expr| e.infinity_sign().is_none() && values(f, &near)[0].is_infinite();
                return if spills(&a.l, &a.source.l) || spills(&a.r, &a.source.r) { None } else { Some(a.holds(l, r)) };
            }
            if l.is_nan() || r.is_nan() || (l - r).abs() > 1e-6 * (1.0 + l.abs().max(r.abs())) {
                return Some(a.holds(l, r));
            }
            let sign = crate::belongs::order(&put(&a.source.l), &put(&a.source.r), params)?;
            Some(match a.op {
                Op::Lt => sign < 0,
                Op::Le => sign <= 0,
                Op::Eq => sign == 0,
                Op::Ne => sign != 0,
            })
        };
        let mut open = false;
        for clause in &self.clauses {
            let found: Vec<Option<bool>> = clause.iter().map(|&k| atom(&self.atoms[k])).collect();
            if found.iter().all(|t| *t == Some(true)) {
                return Some(true);
            }
            open |= !found.contains(&Some(false));
        }
        (!open).then_some(false)
    }

    /// 点の列が属するか
    pub(super) fn contains(&self, cols: &[Vec<f64>]) -> Vec<bool> {
        let count = cols[0].len();
        let atoms: Vec<Vec<bool>> = self
            .atoms
            .iter()
            .map(|a| values(&a.l, cols).iter().zip(values(&a.r, cols)).map(|(&l, r)| a.holds(l, r)).collect())
            .collect();
        (0..count).map(|i| self.clauses.iter().any(|c| c.iter().all(|&k| atoms[k][i]))).collect()
    }

    /// 点 p が属さないと言い切れるか: どのかたまりにも、点の座標の丸めでは変わらない破れがある。
    /// 丸めた座標の点（$\arctan$ の値の行き先 1.5707…）が、< や ≠ の境目の上に見えるだけのときは、言い切らない
    fn excludes(&self, p: &[f64]) -> bool {
        let one = |q: &[f64]| -> Cols { q.iter().map(|&v| vec![v]).collect() };
        let rounded = p.len() == 1 && crate::belongs::is_rounded(p[0]);
        let gap = |a: &Atom, q: &[f64]| (values(&a.l, &one(q))[0], values(&a.r, &one(q))[0]);
        self.clauses.iter().all(|clause| {
            clause.iter().any(|&k| {
                let a = &self.atoms[k];
                let (l, r) = gap(a, p);
                if a.holds(l, r) {
                    return false;
                }
                let noise = (0..p.len())
                    .flat_map(|k| [1.0, -1.0].map(|s| p.iter().enumerate().map(|(j, &v)| if j == k { v + s * 4e-16 * v.abs() } else { v }).collect::<Vec<f64>>()))
                    .map(|q| gap(a, &q))
                    .map(|(x, y)| ((x - y) - (l - r)).abs())
                    .fold(0.0f64, f64::max);
                match a.op {
                    Op::Lt | Op::Ne => !rounded || a.op == Op::Lt && l - r > 8.0 * noise + 1e-10 * (1.0 + l.abs().max(r.abs())),
                    Op::Le | Op::Eq => !((l - r).abs() <= 8.0 * noise),
                }
            })
        })
    }

    /// 点 p が「左にあって右に無い」と言い切れるか。
    /// 左の境目の上の点は、条件の値が 0 から動かない幅 δ の分だけ場所が決まらない（$(x^2+y^2-1)^2 \le 0$ は、値 10⁻¹¹ でも円から 10⁻⁶ ずれる）ので、
    /// δ が丸めより大きければ、右の条件の破れが、δ の何倍か動かしたときの値の変わりより大きいことを確かめる
    fn refutes(&self, right: &Members, p: &[f64]) -> bool {
        let one = |q: &[f64]| -> Cols { q.iter().map(|&v| vec![v]).collect() };
        if !right.excludes(p) {
            return false;
        }
        let at = |a: &Atom, q: &[f64]| (values(&a.l, &one(q))[0], values(&a.r, &one(q))[0]);
        let moved = |d: f64| -> Vec<Vec<f64>> {
            (0..p.len()).flat_map(|k| [d, -d].map(|s| p.iter().enumerate().map(|(j, &v)| if j == k { v + s } else { v }).collect())).collect()
        };
        // 左の < と ≠ が、点の座標の丸めだけで成り立って見える所（$\sin x>0$ の $x=285\pi$、$x\ne\pi n$ の $x=-300\pi$）は、左の境目の上の点。
        // 境目の点は 10⁻⁹ の位に丸めたものも調べるので（[`search`]）、その分だけ動かしても変わらないことを見る。短い小数の点は、書いたとおりの点
        let short = |v: f64| (v * 1e6).round() / 1e6 == v;
        let shifts: Vec<Vec<f64>> = (0..p.len())
            .filter(|&k| !short(p[k]))
            .flat_map(|k| [1.0, -1.0].map(|s| p.iter().enumerate().map(|(j, &v)| if j == k { v + s * (2e-9 + 4e-16 * v.abs()) } else { v }).collect::<Vec<f64>>()))
            .collect();
        let firm = |a: &Atom, l: f64, r: f64| {
            !matches!(a.op, Op::Lt | Op::Ne) || shifts.iter().all(|q| (l - r).abs() > 2.0 * (at(a, q).0 - at(a, q).1 - (l - r)).abs())
        };
        // かたまりのうち、場所がいちばんよく決まるもの
        let mut best = f64::INFINITY;
        for clause in &self.clauses {
            let sides: Vec<(f64, f64)> = clause.iter().map(|&k| at(&self.atoms[k], p)).collect();
            if !clause.iter().zip(&sides).all(|(&k, &(l, r))| self.atoms[k].holds(l, r) && firm(&self.atoms[k], l, r)) {
                continue;
            }
            let mut slack = 0.0f64;
            for (&k, &(l, r)) in clause.iter().zip(&sides) {
                let a = &self.atoms[k];
                let tol = 1e-10 * (1.0 + l.abs().max(r.abs()));
                if matches!(a.op, Op::Lt | Op::Ne) || (l - r).abs() > tol {
                    continue;
                }
                let steady = |d: f64| moved(d).iter().all(|q| (at(a, q).0 - at(a, q).1 - (l - r)).abs() <= tol);
                let mut d = 1e-10 * (1.0 + p.iter().fold(0.0f64, |m, v| m.max(v.abs())));
                while d < 1e-1 && steady(d) {
                    d *= 4.0;
                }
                slack = slack.max(d);
            }
            best = best.min(slack);
        }
        if best > 1e-1 {
            return false;
        }
        if best <= 1e-8 {
            return true;
        }
        let around = moved(4.0 * best);
        right.clauses.iter().all(|clause| {
            clause.iter().any(|&k| {
                let a = &right.atoms[k];
                let (l, r) = at(a, p);
                let change = around.iter().map(|q| (at(a, q).0 - at(a, q).1 - (l - r)).abs()).fold(0.0f64, f64::max);
                !a.holds(l, r) && (l - r).abs() > 2.0 * change
            })
        })
    }
}

/// 式の値（実数でなければ NaN）
fn values(p: &Program, cols: &[Vec<f64>]) -> Vec<f64> {
    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut v = vec![C::new(0.0, 0.0); cols[0].len()];
    p.eval_batch(&refs, &mut v);
    v.into_iter().map(|z| if z.im.abs() <= 1e-12 * z.re.abs().max(1.0) { z.re } else { f64::NAN }).collect()
}

/// 点の並び（点ごと）→ 成分ごとの列
fn columns(points: &[Vec<f64>], dim: usize) -> Cols {
    (0..dim).map(|k| points.iter().map(|p| p[k]).collect()).collect()
}

/// 点の並びのうち、左にあって（`left` が None なら、左の点と分かっているもの）右に無い、原点に最も近いもの
pub(super) fn first_missing(left: Option<&Members>, right: &Members, mut points: Vec<Vec<f64>>) -> Option<Vec<f64>> {
    points.retain(|p| p.iter().all(|v| v.is_finite()));
    let dim = points.first()?.len();
    let cols = columns(&points, dim);
    let covered = right.contains(&cols);
    let inside = left.map(|l| l.contains(&cols));
    let norm = |p: &[f64]| p.iter().map(|v| v * v).sum::<f64>();
    let mut missing: Vec<usize> = (0..points.len()).filter(|&i| !covered[i] && inside.as_ref().is_none_or(|v| v[i])).collect();
    missing.sort_by(|&i, &j| norm(&points[i]).total_cmp(&norm(&points[j])));
    missing.into_iter().take(200).find(|&i| right.excludes(&points[i])).map(|i| points[i].clone())
}

/// 境目・角・孤立した点のうち、左にあって右に無いもの（原点に最も近いもの）と、左にある点が 1 つでもあったか
pub(super) fn search(left: &Members, right: &Members, grid: &Cols, n: usize) -> (Option<Vec<f64>>, bool) {
    let dim = grid.len();
    let mut points = candidates(left, right, grid, n);
    points.retain(|p| p.iter().all(|v| v.is_finite()));
    // 読みやすい数（丸めたもの）を先に
    let rounded: Vec<Vec<f64>> = points.iter().map(|p| p.iter().map(|v| (v * 1e9).round() / 1e9 + 0.0).collect()).collect();
    let points: Vec<Vec<f64>> = rounded.into_iter().chain(points).collect();
    if points.is_empty() {
        return (None, false);
    }
    let cols = columns(&points, dim);
    let inside = left.contains(&cols);
    let covered = right.contains(&cols);
    let norm = |p: &[f64]| p.iter().map(|v| v * v).sum::<f64>();
    let mut open: Vec<&Vec<f64>> = points.iter().zip(inside.iter().zip(&covered)).filter(|(_, (&i, &c))| i && !c).map(|(p, _)| p).collect();
    open.sort_by(|a, b| norm(a).total_cmp(&norm(b)));
    let found = open.into_iter().take(200).find(|p| left.refutes(right, p)).cloned();
    (found, inside.iter().any(|&i| i))
}

fn candidates(left: &Members, right: &Members, grid: &Cols, n: usize) -> Vec<Vec<f64>> {
    let dim = grid.len();
    let mut atoms: Vec<&Atom> = Vec::new();
    for a in left.atoms.iter().chain(&right.atoms) {
        let same = |b: &&Atom| (b.source.l == a.source.l && b.source.r == a.source.r) || (b.source.l == a.source.r && b.source.r == a.source.l);
        if atoms.len() < MAX_ATOMS && !atoms.iter().any(same) {
            atoms.push(a);
        }
    }
    let g = |a: &Atom, cols: &[Vec<f64>]| -> Vec<f64> { values(&a.l, cols).iter().zip(values(&a.r, cols)).map(|(l, r)| l - r).collect() };
    let cell = (0..dim).map(|k| grid[k].last().unwrap() - grid[k][0]).fold(0.0f64, f64::max) / (n - 1) as f64;
    let stride: Vec<usize> = (0..dim).map(|k| n.pow((dim - 1 - k) as u32)).collect();
    let place = |i: usize, k: usize| (i / stride[k]) % n;
    let on_grid: Vec<Vec<f64>> = atoms.iter().map(|a| g(a, grid)).collect();
    // マス（番号のいちばん小さい角の点）ごとに、原子の g が符号を変えるか
    let cells: Vec<usize> = (0..grid[0].len()).filter(|&i| (0..dim).all(|k| place(i, k) + 1 < n)).collect();
    let changes: Vec<Vec<bool>> = on_grid
        .iter()
        .map(|v| {
            cells
                .iter()
                .map(|&i| {
                    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                    for corner in 0..1usize << dim {
                        let x = v[i + (0..dim).filter(|k| corner >> k & 1 == 1).map(|k| stride[k]).sum::<usize>()];
                        if !x.is_finite() {
                            return false;
                        }
                        lo = lo.min(x);
                        hi = hi.max(x);
                    }
                    lo <= 0.0 && hi >= 0.0
                })
                .collect()
        })
        .collect();
    let mut out: Vec<Vec<f64>> = Vec::new();
    let mut corners: Vec<Vec<f64>> = Vec::new();
    for group in groups(atoms.len(), dim) {
        let mut seeds: Vec<usize> = (0..cells.len()).filter(|&c| group.iter().all(|&k| changes[k][c])).map(|c| cells[c]).collect();
        let step = seeds.len().div_ceil(MAX_SEEDS).max(1);
        seeds = seeds.into_iter().step_by(step).collect();
        let start: Vec<Vec<f64>> = seeds.iter().map(|&i| (0..dim).map(|k| grid[k][i] + 0.5 * (grid[k][i + stride[k]] - grid[k][i])).collect()).collect();
        let members: Vec<&Atom> = group.iter().map(|&k| atoms[k]).collect();
        let found = onto(&members, &start, 3.0 * cell, &g);
        if group.len() == dim {
            for p in &found {
                if corners.len() < MAX_CORNERS && !corners.iter().any(|q| q.iter().zip(p).all(|(a, b)| (a - b).abs() < 1e-7)) {
                    corners.push(p.clone());
                }
            }
        }
        out.extend(found);
    }
    for (k, a) in atoms.iter().enumerate() {
        out.extend(valleys(a, &on_grid[k], grid, n, &stride, 0.5 * cell, &g));
    }
    let middles: Vec<Vec<f64>> = (0..corners.len())
        .flat_map(|i| (0..i).map(move |j| (i, j)))
        .map(|(i, j)| corners[i].iter().zip(&corners[j]).map(|(a, b)| 0.5 * (a + b)).collect())
        .collect();
    if !middles.is_empty() {
        let equalities: Vec<&Atom> = left.atoms.iter().filter(|a| a.op == Op::Eq).take(6).collect();
        for a in &equalities {
            out.extend(onto(&[a], &middles, f64::INFINITY, &g));
        }
        if dim == 3 {
            for i in 0..equalities.len() {
                for j in 0..i {
                    out.extend(onto(&[equalities[i], equalities[j]], &middles, f64::INFINITY, &g));
                }
            }
        }
        out.extend(middles);
    }
    out
}

/// 原子の番号の組（1 個から次元の数まで。少ない組から）
fn groups(atoms: usize, dim: usize) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = (0..atoms).map(|k| vec![k]).collect();
    let mut from = 0;
    for _ in 1..dim {
        let to = out.len();
        for i in from..to {
            for k in out[i][out[i].len() - 1] + 1..atoms {
                if out.len() >= MAX_GROUPS {
                    return out;
                }
                let mut next = out[i].clone();
                next.push(k);
                out.push(next);
            }
        }
        from = to;
    }
    out
}

/// 全部の原子の g = 0 へ、いちばん短い動きのニュートン法で寄せる（出た点から `reach` より遠くへ行ったものは捨てる）
fn onto(atoms: &[&Atom], start: &[Vec<f64>], reach: f64, g: &dyn Fn(&Atom, &[Vec<f64>]) -> Vec<f64>) -> Vec<Vec<f64>> {
    if start.is_empty() {
        return Vec::new();
    }
    let (m, dim, count) = (atoms.len(), start[0].len(), start.len());
    let mut points = start.to_vec();
    let mut live = vec![true; count];
    for _ in 0..40 {
        let h = |v: f64| 1e-6 * (1.0 + v.abs());
        // 真ん中・軸ごとの前後をまとめて計算する
        let mut all = points.clone();
        for k in 0..dim {
            for s in [1.0, -1.0] {
                all.extend(points.iter().map(|p| p.iter().enumerate().map(|(j, &v)| if j == k { v + s * h(v) } else { v }).collect::<Vec<f64>>()));
            }
        }
        let cols = columns(&all, dim);
        let vals: Vec<Vec<f64>> = atoms.iter().map(|a| g(a, &cols)).collect();
        let mut moved = false;
        for i in 0..count {
            if !live[i] {
                continue;
            }
            let jac: Vec<Vec<f64>> = (0..m)
                .map(|a| (0..dim).map(|k| (vals[a][(1 + 2 * k) * count + i] - vals[a][(2 + 2 * k) * count + i]) / (2.0 * h(points[i][k]))).collect())
                .collect();
            let mut rows: Vec<Vec<f64>> = (0..m)
                .map(|a| (0..m).map(|b| (0..dim).map(|k| jac[a][k] * jac[b][k]).sum()).chain([vals[a][i]]).collect())
                .collect();
            let Some(lambda) = solve(&mut rows) else {
                // 傾きが 0 の所に来た: 値が 0 なら着いている
                live[i] = false;
                if !(0..m).all(|a| vals[a][i].abs() <= 1e-11) {
                    points[i][0] = f64::NAN;
                }
                continue;
            };
            let mut size = 0.0f64;
            for k in 0..dim {
                let d: f64 = (0..m).map(|a| lambda[a] * jac[a][k]).sum();
                points[i][k] -= d;
                size = size.max(d.abs());
            }
            let far = points[i].iter().zip(&start[i]).any(|(a, b)| !((a - b).abs() <= reach));
            if far || !size.is_finite() {
                points[i][0] = f64::NAN;
                live[i] = false;
            } else if size <= 1e-15 * (1.0 + points[i].iter().fold(0.0f64, |m, v| m.max(v.abs()))) {
                live[i] = false;
            } else {
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    points.retain(|p| p.iter().all(|v| v.is_finite()));
    points
}

/// 小さい連立 1 次方程式（拡大行列）。解けなければ None
fn solve(rows: &mut [Vec<f64>]) -> Option<Vec<f64>> {
    let m = rows.len();
    let scale = rows.iter().flat_map(|r| &r[..m]).fold(0.0f64, |s, v| s.max(v.abs()));
    for c in 0..m {
        let p = (c..m).max_by(|&i, &j| rows[i][c].abs().total_cmp(&rows[j][c].abs()))?;
        // 割れないほど小さい（傾き 0・同じ向きの境目）
        if rows[p][c].is_nan() || rows[p][c].abs() <= 1e-14 * scale || rows[p][c].abs() < 1e-200 {
            return None;
        }
        rows.swap(c, p);
        for i in 0..m {
            if i != c {
                let f = rows[i][c] / rows[c][c];
                for k in c..=m {
                    rows[i][k] -= f * rows[c][k];
                }
            }
        }
    }
    Some((0..m).map(|i| rows[i][m] / rows[i][i]).collect())
}

/// 符号が変わらずに |g| が谷になる格子の点から細かく降りた点と、降りる途中で符号が変わった境目
fn valleys(a: &Atom, v: &[f64], grid: &Cols, n: usize, stride: &[usize], step: f64, g: &dyn Fn(&Atom, &[Vec<f64>]) -> Vec<f64>) -> Vec<Vec<f64>> {
    let dim = grid.len();
    let near = |i: usize| (0..dim).flat_map(move |k| {
        let at = (i / stride[k]) % n;
        [(at > 0).then(|| i - stride[k]), (at + 1 < n).then(|| i + stride[k])].into_iter().flatten()
    });
    let mut low: Vec<usize> = (0..v.len())
        .filter(|&i| {
            v[i].is_finite()
                && v[i] != 0.0
                && near(i).all(|j| v[j].is_finite() && v[j] * v[i] > 0.0 && v[j].abs() >= v[i].abs())
                && near(i).any(|j| v[j].abs() > v[i].abs())
        })
        .collect();
    low.sort_by(|&i, &j| v[i].abs().total_cmp(&v[j].abs()));
    low.truncate(MAX_VALLEYS);
    if low.is_empty() {
        return Vec::new();
    }
    let start: Vec<Vec<f64>> = low.iter().map(|&i| grid.iter().map(|c| c[i]).collect()).collect();
    let sign: Vec<f64> = low.iter().map(|&i| v[i].signum()).collect();
    let (mut points, mut best) = (start.clone(), low.iter().map(|&i| v[i].abs()).collect::<Vec<f64>>());
    let mut steps = vec![step; low.len()];
    for _ in 0..150 {
        if steps.iter().all(|&s| s < 1e-10) {
            break;
        }
        let tries: Vec<Vec<f64>> = (0..2 * dim)
            .flat_map(|t| points.iter().zip(&steps).map(move |(p, s)| {
                p.iter().enumerate().map(|(j, &x)| if j == t / 2 { x + if t % 2 == 0 { *s } else { -s } } else { x }).collect::<Vec<f64>>()
            }))
            .collect();
        let vals = g(a, &columns(&tries, dim));
        for i in 0..points.len() {
            let t = (0..2 * dim).map(|t| t * low.len() + i).filter(|&t| vals[t].is_finite()).min_by(|&s, &t| (sign[i] * vals[s]).total_cmp(&(sign[i] * vals[t])));
            match t {
                Some(t) if sign[i] * vals[t] < best[i] => {
                    best[i] = sign[i] * vals[t];
                    points[i] = tries[t].clone();
                }
                _ => steps[i] *= 0.5,
            }
        }
    }
    // 符号が変わった谷は、出た所との間の境目も
    let crossed: Vec<usize> = (0..points.len()).filter(|&i| best[i] < 0.0).collect();
    let mut out = points.clone();
    if !crossed.is_empty() {
        let (mut p, mut q): (Vec<Vec<f64>>, Vec<Vec<f64>>) = crossed.iter().map(|&i| (start[i].clone(), points[i].clone())).unzip();
        for _ in 0..60 {
            let mid: Vec<Vec<f64>> = p.iter().zip(&q).map(|(a, b)| a.iter().zip(b).map(|(x, y)| 0.5 * (x + y)).collect()).collect();
            let vals = g(a, &columns(&mid, dim));
            for (k, &i) in crossed.iter().enumerate() {
                if sign[i] * vals[k] > 0.0 { p[k] = mid[k].clone() } else { q[k] = mid[k].clone() }
            }
        }
        out.extend(q);
    }
    out
}
