//! 多面体の上の最大・最小 $\max_{x\in D}c\cdot x$（線形計画）。次元に上限は無い。
//!
//! - 集合は、1 次の不等式・等式の「かつ」に読めるもの: $\sum|x_i|\le1$（$|\cdot|$ と max は、それぞれの向きの 1 次式に分ける）・区間の直積・
//!   名前の集合・$\forall y\in K$ の付いた条件（$K$ が多面体で、中身が $y$ の 1 次式なら、$K$ の頂点だけで決まる）。「または」・有限集合は、その並び
//! - 頂点と、限りなく伸びる向きは、二重記述法（条件を 1 つずつ足して、錐の生成元を直す）で求める。係数が有理数なら、丸めずに
//! - 1 次式の最大は、どれかの頂点の値。$m(b)=\max_{x\in D}(2,b)\cdot x$ のように文字が残れば、頂点の値の max の式になる
//! - どこで最大になるか（1 点か、辺・面の全部か）を注に書く。文字が 1 つ残る式では、文字の範囲ごとに
//!
//! 読めない集合・式は None を返し、今までの道（標本で確かめる）に任せる

use std::cmp::Ordering;

use crate::diff::sub;
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use super::balls::Kind;
use crate::views::setmath::convex::Num;
use crate::views::setmath::number;

/// 1 次式の係数 [定数, x₁, x₂, …]
pub(super) type Row = Vec<Num>;
/// 点・向き（同次座標 [t, x₁, …]。点は t = 1、向きは t = 0）
type Ray = Vec<Num>;

/// 1 次の条件 `row·(1, x) ≤ 0`（`strict` なら <）の「かつ」
#[derive(Debug, Clone, Default)]
pub(super) struct Poly {
    dims: usize,
    pub(super) rows: Vec<(Row, bool)>,
}

/// 途中の生成元の数・場合の数の限り（超えたら、今までの道に任せる）
const MOST: usize = 4096;
pub(super) const DEEP: usize = 32;
/// 頂点を数える時間の限り [ms]
const PATIENCE: f64 = 5000.0;

fn zero() -> Num {
    Num::whole(0)
}

fn uses(e: &Expr, vars: &[String]) -> bool {
    vars.iter().any(|v| e.uses_var(v))
}

fn scaled(r: &Row, c: &Num) -> Row {
    r.iter().map(|a| a.mul(c)).collect()
}

fn plus(a: &Row, b: &Row) -> Row {
    a.iter().zip(b).map(|(a, b)| a.add(b)).collect()
}

/// 1 次式の最大 $\max_k\ell_k$ として読んだ、それぞれの係数
pub(super) fn largest(e: &Expr, vars: &[String]) -> Option<Vec<Row>> {
    if !uses(e, vars) {
        let mut r = vec![zero(); vars.len() + 1];
        r[0] = number(e)?;
        return Some(vec![r]);
    }
    let scale = |v: Vec<Row>, c: &Num| (c.sign_at(1.0) != Ordering::Less || v.len() == 1).then(|| v.iter().map(|r| scaled(r, c)).collect::<Vec<Row>>());
    let sums = |a: Vec<Row>, b: Vec<Row>| (a.len() * b.len() <= MOST).then(|| a.iter().flat_map(|p| b.iter().map(move |q| plus(p, q))).collect::<Vec<Row>>());
    match e {
        Expr::Var(v) => {
            let mut r = vec![zero(); vars.len() + 1];
            r[1 + vars.iter().position(|w| w == v)?] = Num::whole(1);
            Some(vec![r])
        }
        Expr::Neg(a) => scale(largest(a, vars)?, &Num::whole(-1)),
        Expr::Bin(BinOp::Add, a, b) => sums(largest(a, vars)?, largest(b, vars)?),
        Expr::Bin(BinOp::Sub, a, b) => sums(largest(a, vars)?, scale(largest(b, vars)?, &Num::whole(-1))?),
        Expr::Bin(BinOp::Mul, a, b) if !uses(a, vars) => scale(largest(b, vars)?, &number(a)?),
        Expr::Bin(BinOp::Mul, a, b) if !uses(b, vars) => scale(largest(a, vars)?, &number(b)?),
        Expr::Bin(BinOp::Div, a, b) if !uses(b, vars) => scale(largest(a, vars)?, &Num::whole(1).div(&number(b).filter(|c| !c.is_zero())?)),
        Expr::Bin(BinOp::Pow, a, b) if number(b).is_some_and(|k| k.v == 1.0) => largest(a, vars),
        Expr::Call(Func::Abs, a) => {
            let [r] = <[Row; 1]>::try_from(largest(a.first()?, vars)?).ok()?;
            Some(vec![scaled(&r, &Num::whole(-1)), r])
        }
        Expr::Call(Func::Max, a) => a.iter().map(|a| largest(a, vars)).collect::<Option<Vec<_>>>().map(|v| v.concat()),
        _ => None,
    }
}

/// `vars` の 1 次式か（係数に、ほかの文字があってよい）
pub(super) fn affine(e: &Expr, vars: &[String]) -> bool {
    match e {
        e if !uses(e, vars) => true,
        Expr::Var(_) => true,
        Expr::Neg(a) => affine(a, vars),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => affine(a, vars) && affine(b, vars),
        Expr::Bin(BinOp::Mul, a, b) => !uses(a, vars) && affine(b, vars) || !uses(b, vars) && affine(a, vars),
        Expr::Bin(BinOp::Div, a, b) => !uses(b, vars) && affine(a, vars),
        Expr::Bin(BinOp::Pow, a, b) => matches!(&**b, Expr::Num(k) if *k == 1.0) && affine(a, vars),
        _ => false,
    }
}

/// `sign` を掛けると `vars` について凸な、折れ線の式か（凸な式の最大は頂点で決まる）
fn bends_up(e: &Expr, vars: &[String], up: bool) -> bool {
    if affine(e, vars) {
        return true;
    }
    match e {
        Expr::Neg(a) => bends_up(a, vars, !up),
        Expr::Bin(BinOp::Add, a, b) => bends_up(a, vars, up) && bends_up(b, vars, up),
        Expr::Bin(BinOp::Sub, a, b) => bends_up(a, vars, up) && bends_up(b, vars, !up),
        Expr::Bin(BinOp::Mul, a, b) => {
            let by = |c: &Expr, a: &Expr| number(c).is_some_and(|c| bends_up(a, vars, up == (c.v >= 0.0)));
            !uses(a, vars) && by(a, b) || !uses(b, vars) && by(b, a)
        }
        Expr::Bin(BinOp::Div, a, b) => !uses(b, vars) && number(b).is_some_and(|c| !c.is_zero() && bends_up(a, vars, up == (c.v > 0.0))),
        Expr::Call(Func::Abs, a) => up && a.len() == 1 && affine(&a[0], vars),
        Expr::Call(Func::Max, a) => up && a.iter().all(|a| bends_up(a, vars, true)),
        Expr::Call(Func::Min, a) => !up && a.iter().all(|a| bends_up(a, vars, false)),
        _ => false,
    }
}

/// `up` なら下に凸、でなければ上に凸な折れ線の式か（箱の角で最大・最小が決まる）
pub(crate) fn bends(e: &Expr, vars: &[String], up: bool) -> bool {
    bends_up(e, vars, up)
}

pub(super) fn expanded(e: &Expr) -> Option<Expr> {
    crate::expand::expand(e, &crate::expand::sliders()).ok()
}

// ---------------------------------------------------------------------------
// 集合を読む
// ---------------------------------------------------------------------------

/// 「かつ」: 2 つの並びの、どの組の共通部分も
fn meet(a: Vec<Poly>, b: &[Poly]) -> Option<Vec<Poly>> {
    (a.len() * b.len() <= MOST).then(|| {
        a.iter().flat_map(|p| b.iter().map(move |q| Poly { dims: p.dims, rows: p.rows.iter().chain(&q.rows).cloned().collect() })).collect()
    })
}

/// 点の成分の仮の名前（利用者の書けない名前）
fn fresh(depth: usize, k: usize) -> Vec<String> {
    (1..=k).map(|j| format!("?poly{depth}.{j}")).collect()
}

/// 条件で書いた集合の、成分の仮の名前と、その名前にした条件
pub(super) fn opened(s: &SetE, point: &Expr, cond: &Formula, depth: usize) -> Option<(Vec<String>, Formula)> {
    let k = crate::logic::arity(s, &crate::expand::set_def).ok()?;
    match point {
        Expr::Var(n) => {
            let v = fresh(depth, k);
            let items: Vec<Expr> = v.iter().cloned().map(Expr::Var).collect();
            let to = if k == 1 { crate::logic::substitute(cond, &|w| (w == n).then(|| items[0].clone())) } else { crate::views::point_letters::put_formula(cond, n, items) };
            Some((v, to))
        }
        Expr::Tuple(_) => {
            let names: Vec<String> = crate::bound::distinct_names(point)?.into_iter().map(String::from).collect();
            // 中に、点の文字 1 つで書いた成分があれば、読まない
            if k != names.len() {
                return None;
            }
            let v = fresh(depth, names.len());
            let to = crate::logic::substitute(cond, &|w| names.iter().position(|n| n == w).map(|k| Expr::Var(v[k].clone())));
            Some((v, to))
        }
        _ => None,
    }
}

/// 集合を、多面体の並び（合併）に
fn polyhedra(s: &SetE, depth: usize) -> Option<Vec<Poly>> {
    if depth > DEEP {
        return None;
    }
    let whole = |n: usize| vec![Poly { dims: n, rows: Vec::new() }];
    match s {
        SetE::Named(n) => {
            let set = crate::expand::set_def(n)?;
            crate::expand::note_used(n);
            polyhedra(&set, depth + 1)
        }
        SetE::Numbers('ℝ') => Some(whole(1)),
        SetE::Empty => Some(Vec::new()),
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            let mut p = Poly { dims: 1, rows: Vec::new() };
            for (end, open, up) in [(lo, lo_open, 1), (hi, hi_open, -1)] {
                if let Some(sign) = end.infinity_sign() {
                    if (sign > 0) == (up == 1) {
                        return Some(Vec::new());
                    }
                    continue;
                }
                let e = number(end).filter(|e| e.v.is_finite())?;
                // lo − x ≤ 0・x − hi ≤ 0
                let up = Num::whole(up);
                p.rows.push((vec![e.mul(&up), up.neg()], *open));
            }
            Some(vec![p])
        }
        SetE::Finite(items) => items
            .iter()
            .map(|e| {
                let at: Vec<Num> = crate::logic::components(&expanded(e)?).iter().map(number).collect::<Option<_>>()?;
                let n = at.len();
                let rows = at.iter().enumerate().flat_map(|(k, v)| {
                    [1, -1].map(|c| {
                        let mut r = vec![zero(); n + 1];
                        (r[0], r[k + 1]) = (v.mul(&Num::whole(-c)), Num::whole(c));
                        (r, false)
                    })
                });
                Some(Poly { dims: n, rows: rows.collect() })
            })
            .collect(),
        SetE::Product(v) => {
            let mut out = whole(0);
            for s in v {
                let next = polyhedra(s, depth + 1)?;
                if out.len() * next.len() > MOST {
                    return None;
                }
                out = out
                    .iter()
                    .flat_map(|p| {
                        next.iter().map(move |q| {
                            let n = p.dims + q.dims;
                            let first = p.rows.iter().map(|(r, s)| (r.iter().cloned().chain(std::iter::repeat_n(zero(), q.dims)).collect(), *s));
                            let last = q.rows.iter().map(|(r, s)| (std::iter::once(r[0].clone()).chain(std::iter::repeat_n(zero(), p.dims)).chain(r[1..].iter().cloned()).collect(), *s));
                            Poly { dims: n, rows: first.chain(last).collect() }
                        })
                    })
                    .collect();
            }
            Some(out)
        }
        SetE::Inter(a, b) => meet(polyhedra(a, depth + 1)?, &polyhedra(b, depth + 1)?),
        SetE::Union(a, b) => Some([polyhedra(a, depth + 1)?, polyhedra(b, depth + 1)?].concat()),
        SetE::Builder { point, cond } => {
            let (names, cond) = opened(s, point, cond, depth)?;
            formula(&cond, &names, depth + 1)
        }
        _ => None,
    }
}

/// 空でない凸多面体 1 つの形
#[derive(Debug, Clone)]
pub(crate) struct Face {
    pub dims: usize,
    /// 頂点（同次座標でない）
    pub vertices: Vec<Vec<Num>>,
    pub bounded: bool,
    /// 入らない縁があるか
    pub open: bool,
}

/// 条件 `f` をみたす `vars` の点の全体を、空でない凸多面体の並びに。1 次の条件に読めなければ None
pub(crate) fn section(f: &Formula, vars: &[String]) -> Option<Vec<Face>> {
    let mut out: Vec<Face> = Vec::new();
    for p in formula(f, vars, 0)? {
        let Some(g) = p.generators()? else { continue };
        // 頂点の差と伸びる向きの張る次元
        let first = g.vertices.first()?;
        let spans: Vec<Ray> = g.vertices[1..].iter().map(|v| v.iter().zip(first).map(|(a, b)| a.sub(b)).collect()).chain(g.rays.iter().cloned()).collect();
        out.push(Face {
            dims: rank(spans),
            vertices: g.vertices.iter().map(|v| v[1..].to_vec()).collect(),
            bounded: g.rays.is_empty(),
            open: p.rows.iter().any(|(r, strict)| *strict && g.vertices.iter().any(|v| side(r, v) == Ordering::Equal)),
        });
    }
    // 同じ点・同じ形は 1 つに
    let mut kept: Vec<Face> = Vec::new();
    for f in out {
        let same = |g: &Face| g.dims == f.dims && g.open == f.open && g.bounded && f.bounded && g.vertices.len() == f.vertices.len() && g.vertices.iter().zip(&f.vertices).all(|(a, b)| a.iter().zip(b).all(|(a, b)| a.cmp(b).is_eq()));
        if !kept.iter().any(same) {
            kept.push(f);
        }
    }
    Some(kept)
}

/// 向きの並びの階数（掃き出し）
fn rank(mut rows: Vec<Ray>) -> usize {
    let n = rows.first().map_or(0, Vec::len);
    let mut done = 0;
    for c in 0..n {
        let Some(k) = (done..rows.len()).max_by(|a, b| rows[*a][c].v.abs().total_cmp(&rows[*b][c].v.abs())).filter(|k| rows[*k][c].sign_at(1.0) != Ordering::Equal) else { continue };
        rows.swap(done, k);
        for j in done + 1..rows.len() {
            let by = rows[j][c].div(&rows[done][c]);
            if !by.is_zero() {
                rows[j] = rows[j].iter().zip(&rows[done]).map(|(a, b)| a.sub(&b.mul(&by))).collect();
            }
        }
        done += 1;
    }
    done
}

/// 条件を、`vars` の多面体の並びに
pub(super) fn formula(f: &Formula, vars: &[String], depth: usize) -> Option<Vec<Poly>> {
    let whole = || vec![Poly { dims: vars.len(), rows: Vec::new() }];
    if depth > DEEP {
        return None;
    }
    match f {
        Formula::True => Some(whole()),
        Formula::False => Some(Vec::new()),
        Formula::And(v) => v.iter().try_fold(whole(), |out, g| meet(out, &formula(g, vars, depth)?)),
        Formula::Or(v) => v.iter().map(|g| formula(g, vars, depth)).collect::<Option<Vec<_>>>().map(|v| v.concat()),
        Formula::Chain(c) => {
            let mut p = Poly { dims: vars.len(), rows: Vec::new() };
            for (k, r) in c.rels.iter().enumerate() {
                let (a, b) = (expanded(&c.exprs[k])?, expanded(&c.exprs[k + 1])?);
                let (gap, strict) = match r {
                    Rel::Le => (sub(a, b), false),
                    Rel::Lt => (sub(a, b), true),
                    Rel::Ge => (sub(b, a), false),
                    Rel::Gt => (sub(b, a), true),
                    Rel::Eq => {
                        let [r] = <[Row; 1]>::try_from(largest(&sub(a, b), vars)?).ok()?;
                        p.rows.push((scaled(&r, &Num::whole(-1)), false));
                        p.rows.push((r, false));
                        continue;
                    }
                    #[allow(unreachable_patterns)]
                    _ => return None,
                };
                p.rows.extend(largest(&gap, vars)?.into_iter().map(|r| (r, strict)));
            }
            Some(vec![p])
        }
        Formula::In(e, s) => {
            let at = crate::logic::components(&expanded(e)?);
            let own: Vec<Row> = at.iter().map(|e| largest(e, vars).and_then(|v| <[Row; 1]>::try_from(v).ok()).map(|[r]| r)).collect::<Option<_>>()?;
            let of = polyhedra(s, depth + 1)?;
            of.iter()
                .map(|p| {
                    (p.dims == own.len()).then_some(())?;
                    let put = |r: &Row| {
                        let mut first = vec![zero(); vars.len() + 1];
                        first[0] = r[0].clone();
                        r[1..].iter().zip(&own).fold(first, |out, (c, o)| plus(&out, &scaled(o, c)))
                    };
                    Some(Poly { dims: vars.len(), rows: p.rows.iter().map(|(r, s)| (put(r), *s)).collect() })
                })
                .collect()
        }
        // ∀y ∈ K, g(x, y) ≤ c: g が y の 1 次式なら、K の頂点だけで決まる
        Formula::Quant { exists: false, var, range: Some(k), body } => {
            let parts = polyhedra(k, depth + 1)?;
            let n = parts.first().map_or(1, |p| p.dims);
            let names: Vec<String> = (1..=n).map(|j| format!("?all{depth}.{j}")).collect();
            let items: Vec<Expr> = names.iter().cloned().map(Expr::Var).collect();
            let body = if n == 1 { crate::logic::substitute(body, &|w| (w == var).then(|| items[0].clone())) } else { crate::views::point_letters::put_formula(body, var, items) };
            let strict = convex(&body, &names)?;
            let mut out = whole();
            for p in &parts {
                let Some(g) = p.generators()? else { continue };
                // 入らない縁のある K で、< のとき: 頂点では等しくてもよいので、ここでは決めない
                if !g.rays.is_empty() || strict && p.rows.iter().any(|r| r.1) {
                    return None;
                }
                for v in &g.vertices {
                    let at = crate::logic::substitute(&body, &|w| names.iter().position(|n| n == w).map(|k| v[k + 1].expr()));
                    out = meet(out, &formula(&at, vars, depth + 1)?)?;
                }
            }
            Some(out)
        }
        _ => None,
    }
}

/// 不等式の「かつ」（と、中の ∀）だけで、どの不等式も `names` の 1 次式か。< があれば true
fn convex(f: &Formula, names: &[String]) -> Option<bool> {
    match f {
        Formula::And(v) => v.iter().map(|g| convex(g, names)).collect::<Option<Vec<_>>>().map(|v| v.contains(&true)),
        Formula::Chain(c) => {
            for (k, r) in c.rels.iter().enumerate() {
                let (a, b) = (expanded(&c.exprs[k])?, expanded(&c.exprs[k + 1])?);
                let ok = match r {
                    Rel::Le | Rel::Lt => bends_up(&sub(a, b), names, true),
                    Rel::Ge | Rel::Gt => bends_up(&sub(b, a), names, true),
                    _ => affine(&sub(a, b), names),
                };
                ok.then_some(())?;
            }
            Some(c.rels.iter().any(|r| matches!(r, Rel::Lt | Rel::Gt)))
        }
        Formula::Quant { exists: false, range: Some(_), body, .. } => convex(body, names),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 頂点（二重記述法）
// ---------------------------------------------------------------------------

/// 多面体の頂点（t = 1）と、限りなく伸びる向き（t = 0。直線は両向き）
struct Generators {
    vertices: Vec<Ray>,
    rays: Vec<Ray>,
}

fn dot(a: &[Num], b: &[Num]) -> Num {
    a.iter().zip(b).filter(|(a, b)| !a.is_zero() && !b.is_zero()).fold(zero(), |s, (a, b)| s.add(&a.mul(b)))
}

/// 内積の符号（丸めの大きさは、足した項の大きさに対して）
fn side(a: &[Num], b: &[Num]) -> Ordering {
    dot(a, b).sign_at(a.iter().zip(b).map(|(a, b)| (a.v * b.v).abs()).fold(0.0, f64::max))
}

/// 向きの長さをそろえる（分数の桁が増え続けないように）
fn trimmed(r: Ray) -> Ray {
    let m = if r[0].sign_at(1.0) == Ordering::Greater { r[0].clone() } else { r.iter().fold(zero(), |m, a| if a.v.abs() > m.v { if a.v < 0.0 { a.neg() } else { a.clone() } } else { m }) };
    if m.is_zero() { r } else { r.iter().map(|a| a.div(&m)).collect() }
}

fn combined(a: &Ray, c: &Num, b: &Ray, d: &Num) -> Ray {
    trimmed(a.iter().zip(b).map(|(x, y)| x.mul(c).add(&y.mul(d))).collect())
}

/// 成分の順に並べ、同じ点を 1 つに
pub(super) fn in_order(vertices: &mut Vec<Ray>) {
    vertices.sort_by(|a, b| a.iter().zip(b).map(|(a, b)| a.cmp(b)).find(|o| o.is_ne()).unwrap_or(Ordering::Equal));
    vertices.dedup_by(|a, b| a.iter().zip(b.iter()).all(|(a, b)| a.cmp(b).is_eq()));
}

impl Poly {
    /// 点 `at`（同次座標）が入るか
    fn holds(&self, at: &Ray) -> bool {
        self.rows.iter().all(|(r, strict)| match side(r, at) {
            Ordering::Less => true,
            Ordering::Equal => !strict,
            Ordering::Greater => false,
        })
    }

    /// 頂点と伸びる向き。空集合なら `Some(None)`、大きすぎて求められなければ None
    fn generators(&self) -> Option<Option<Generators>> {
        let n = self.dims + 1;
        let unit = |k: usize| (0..n).map(|j| Num::whole(i32::from(j == k))).collect::<Ray>();
        let mut lines: Vec<Ray> = (0..n).map(unit).collect();
        // 生成元と、等号で乗っている条件の番号
        let mut rays: Vec<(Ray, Vec<usize>)> = Vec::new();
        // t ≥ 0 と、−row·(t, x) ≥ 0
        let walls: Vec<Ray> = std::iter::once(unit(0)).chain(self.rows.iter().map(|(r, _)| scaled(r, &Num::whole(-1)))).collect();
        let start = crate::timing::now_ms();
        for (k, w) in walls.iter().enumerate() {
            if crate::timing::now_ms() - start > PATIENCE {
                crate::timing::note_cut();
                return None;
            }
            if let Some(at) = lines.iter().position(|l| side(w, l) != Ordering::Equal) {
                let mut l = lines.swap_remove(at);
                if side(w, &l) == Ordering::Less {
                    l = l.iter().map(Num::neg).collect();
                }
                let up = dot(w, &l);
                let flat = |r: &Ray| if side(w, r) == Ordering::Equal { r.clone() } else { combined(r, &up, &l, &dot(w, r).neg()) };
                lines = lines.iter().map(flat).collect();
                for (r, on) in &mut rays {
                    *r = flat(r);
                    on.push(k);
                }
                // 直線だった向きは、前の条件の全部に乗っている
                rays.push((trimmed(l), (0..k).collect()));
                continue;
            }
            let sides: Vec<Ordering> = rays.iter().map(|(r, _)| side(w, r)).collect();
            let mut next: Vec<(Ray, Vec<usize>)> = Vec::new();
            for (i, (p, on)) in rays.iter().enumerate().filter(|(i, _)| sides[*i] == Ordering::Greater) {
                for (j, (q, by)) in rays.iter().enumerate().filter(|(j, _)| sides[*j] == Ordering::Less) {
                    let both: Vec<usize> = on.iter().copied().filter(|c| by.binary_search(c).is_ok()).collect();
                    // 隣り合う 2 つだけ: 2 つの共通の条件に、ほかの生成元が乗っていない
                    let apart = rays.iter().enumerate().any(|(m, (_, o))| m != i && m != j && both.iter().all(|c| o.binary_search(c).is_ok()));
                    if !apart {
                        let new = combined(p, &dot(w, q).neg(), q, &dot(w, p));
                        next.push((new, both.into_iter().chain([k]).collect()));
                    }
                }
            }
            for ((r, mut on), s) in std::mem::take(&mut rays).into_iter().zip(sides) {
                if s != Ordering::Less {
                    if s == Ordering::Equal {
                        on.push(k);
                    }
                    next.push((r, on));
                }
            }
            rays = next;
            if rays.len() > MOST {
                return None;
            }
        }
        let (mut vertices, mut ends) = (Vec::new(), Vec::new());
        for (r, _) in rays {
            if r[0].sign_at(1.0) == Ordering::Greater { vertices.push(r) } else { ends.push(r) }
        }
        ends.extend(lines.into_iter().flat_map(|l| [l.iter().map(Num::neg).collect(), l]));
        if vertices.is_empty() {
            return Some(None);
        }
        // 入らない縁だけでできていないか: 頂点の平均から、伸びる向きへ寄せた点で見る
        let count = Num::whole(vertices.len() as i32);
        let middle = ends.iter().fold((0..n).map(|k| vertices.iter().fold(zero(), |s, v| s.add(&v[k])).div(&count)).collect::<Ray>(), |m, r| m.iter().zip(r).map(|(a, b)| a.add(b)).collect());
        if self.rows.iter().any(|(r, strict)| *strict && side(r, &middle) != Ordering::Less) {
            return Some(None);
        }
        in_order(&mut vertices);
        Some(Some(Generators { vertices, rays: ends }))
    }
}

// ---------------------------------------------------------------------------
// 最大
// ---------------------------------------------------------------------------

/// 注に並べる頂点の数
const SHOWN: usize = 6;
/// 箱の頂点を並べる次元（これより大きければ、頂点を並べずに [`super::balls`]）
const SMALL: usize = 4;

pub(super) fn point_text(v: &[Num]) -> String {
    listed(&v.iter().map(super::super::set_of_sets::number_text).collect::<Vec<_>>())
}

/// 成分の並びの文。9 個からは、続く同じ成分を「1, …, 1（60 個）」にまとめる
pub(super) fn listed(parts: &[String]) -> String {
    if parts.len() <= 8 {
        return format!("({})", parts.join(", "));
    }
    let runs = parts.chunk_by(|a, b| a == b).flat_map(|r| if r.len() > 3 { vec![format!("{0}, …, {0}（{1} 個）", r[0], r.len())] } else { r.to_vec() });
    format!("({})", runs.collect::<Vec<_>>().join(", "))
}

/// 最大になる所の文（頂点が 1 つなら点、2 つなら辺、3 つ以上なら面）
fn place_text(at: &[&Ray], flat: bool) -> String {
    let list = at.iter().take(SHOWN).map(|v| point_text(&v[1..])).collect::<Vec<_>>().join("・");
    let more = if at.len() > SHOWN { format!(" など {} 個", at.len()) } else { String::new() };
    match at.len() {
        1 if flat => format!("{list} の 1 点だけ"),
        1 => list,
        2 if flat => format!("{list} を結ぶ辺の全部"),
        _ if flat => format!("{list}{more} を頂点に持つ面の全部"),
        _ => format!("頂点 {list}{more}"),
    }
}

/// 展開した式 `e` に、動く成分 `vars`・スライダー・定義・仮引数のどれでもない文字があれば、その名前の誤り
fn undecided(e: &Expr, vars: &[String], params: &crate::eval::Params) -> Option<String> {
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    let defs = crate::expand::current_defs();
    let defined = |v: &str| crate::expand::is_defined(v) || defs.views.get(v).is_some();
    let known = |v: &String| vars.contains(v) || params.contains_key(v) || defined(v) || v == "T" || !v.starts_with(|c: char| c.is_ascii_alphabetic());
    let first = used.into_iter().find(|v| !known(v))?;
    crate::eval::param_error_in(&Expr::Var(first), &[], params)
}

/// $\max_{x\in S}$ の値の式。集合が多面体の合併・中身が 1 次式（最大なら凸な折れ線）と読めなければ None
pub(super) fn extreme(x: &mut Expander, set: &SetE, names: &[String], body: &Expr, max: bool, taken: bool) -> Result<Option<Expr>, String> {
    let Ok(n) = crate::logic::arity(set, &crate::expand::set_def) else { return Ok(None) };
    if n < 2 || names.len() != 1 && names.len() != n {
        return Ok(None);
    }
    let vars = fresh(DEEP + 1, n);
    let items: Vec<Expr> = vars.iter().cloned().map(Expr::Var).collect();
    let e = match names {
        [one] => crate::views::point_letters::put_point(body, one, items),
        _ => body.substitute(&|w| names.iter().position(|n| n == w).map(|k| items[k].clone())),
    };
    let Ok(crate::expand::Val::S(e)) = x.val(&e) else { return Ok(None) };
    // 平面・空間のほかの道は無い次元なので、決めていない文字があれば、ここで言う
    if n > 3 {
        if let Some(missing) = undecided(&e, &vars, x.params) {
            return Err(missing);
        }
    }
    if matches!(e, Expr::Tuple(_)) || !uses(&e, &vars) || !bends_up(&e, &vars, max) {
        return Ok(None);
    }
    let word = if max { "最大値" } else { "最小値" };
    // 頂点を求めなくても分かる形
    let ball = if affine(&e, &vars) { super::balls::read(set, 0).filter(|b| b.center.len() == n) } else { None };
    if ball.as_ref().is_some_and(|b| b.hollow()) {
        return Err(format!("{word}は無い（集合が空です）"));
    }
    if let Some(b) = ball.as_ref().filter(|b| b.kind == Kind::Round || b.kind == Kind::Cube && n > SMALL || b.open) {
        // 開いた絶対値の和の形は、頂点の値の最大
        let found = if b.kind == Kind::Cross { corner_value(b, &e, &vars, max) } else { b.best(&e, &vars, max) };
        if let Some((v, place)) = found {
            if b.open {
                // 係数が全部 0 かもしれない式（文字だけの係数）は、取るかが決まらない
                if !super::balls::Ball::slanted(&e, &vars) {
                    return Ok(None);
                }
                return unreached(&v, &e, max, taken).map(Some);
            }
            let used: Vec<String> = crate::expand::sliders().keys().filter(|s| e.uses_var(s)).cloned().collect();
            crate::expand::note_params(&used);
            crate::expand::add_note(&format!("{word}になるのは {place}"));
            return Ok(Some(v));
        }
    }
    let (mut vertices, mut rays): (Vec<Ray>, Vec<Ray>) = (Vec::new(), Vec::new());
    let cross = ball.filter(|b| b.kind == Kind::Cross);
    let parts = match &cross {
        Some(b) => {
            vertices = b.corners();
            Vec::new()
        }
        None => match polyhedra(set, 0) {
            Some(p) => p,
            None => return Ok(None),
        },
    };
    let single = cross.is_some() || parts.len() == 1;
    // 入らない縁のある部分: 頂点の値の上限を取るかを、部分ごとに見る
    let mut open: Vec<(&Poly, Vec<Ray>)> = Vec::new();
    let cuts = crate::timing::cuts();
    for p in &parts {
        match p.generators() {
            None if n > 3 && crate::timing::cuts() > cuts => {
                return Err("時間切れ: 集合の頂点が多く、時間の中で並べ終わりませんでした".into());
            }
            None => return Ok(None),
            Some(None) => {}
            Some(Some(g)) => {
                // 入らない縁があれば、頂点の値を取るとは限らない
                if p.rows.iter().any(|r| r.1) {
                    if !affine(&e, &vars) || !g.rays.is_empty() {
                        return Ok(None);
                    }
                    open.push((p, g.vertices.clone()));
                } else if parts.len() > 1 {
                    open.push((p, g.vertices.clone()));
                }
                vertices.extend(g.vertices);
                rays.extend(g.rays);
            }
        }
    }
    if vertices.is_empty() {
        return Err(format!("{word}は無い（集合が空です）"));
    }
    let strict = open.iter().any(|(p, _)| p.rows.iter().any(|r| r.1));
    if strict && !rays.is_empty() {
        return Ok(None);
    }
    let at = |v: &Ray| e.substitute(&|w| vars.iter().position(|n| n == w).map(|k| v[k + 1].expr()));
    let flat = affine(&e, &vars);
    let sliders = crate::expand::sliders();
    if !rays.is_empty() {
        // 伸びる向きで増えるかは、向きの式が数に決まるときだけ
        if !flat {
            return Ok(None);
        }
        let origin = at(&vec![zero(); n + 1]);
        let mut far = false;
        for r in &rays {
            let Some(up) = number(&sub(at(r), origin.clone())) else { return Ok(None) };
            far |= up.sign_at(1.0) == if max { Ordering::Greater } else { Ordering::Less };
        }
        if far {
            if taken {
                return Err(format!("{word}は無い（集合が限りなく伸びていて、いくらでも{}できます）", if max { "大きく" } else { "小さく" }));
            }
            return Ok(Some(Expr::Num(if max { f64::INFINITY } else { f64::NEG_INFINITY })));
        }
    }
    let values: Vec<Expr> = vertices.iter().map(at).collect();
    let better = |a: &Num, b: &Num| if max { a.cmp(b) } else { b.cmp(a) };
    let numbers: Option<Vec<Num>> = values.iter().map(number).collect();
    let edge = flat && single && rays.is_empty();
    if let Some(v) = &numbers {
        let used: Vec<String> = sliders.keys().filter(|s| e.uses_var(s)).cloned().collect();
        crate::expand::note_params(&used);
        let best = v.iter().fold(&v[0], |m, a| if better(a, m).is_gt() { a } else { m });
        let on: Vec<&Ray> = vertices.iter().zip(v).filter(|(_, a)| a.cmp(best).is_eq()).map(|p| p.0).collect();
        if strict {
            // 最大の面（その部分の、値が最大の頂点の全部で張る）の真ん中が入れば、取る
            let face = |corners: &[Ray]| {
                let on: Vec<&Ray> = corners.iter().filter(|r| number(&at(r)).is_some_and(|a| a.cmp(best).is_eq())).collect();
                (!on.is_empty()).then(|| middle(&on))
            };
            let Some(hit) = open.iter().find_map(|(p, corners)| face(corners).filter(|m| p.holds(m))) else {
                return unreached(&best.expr(), &e, max, taken).map(Some);
            };
            if sliders.keys().any(|s| e.uses_var(s)) {
                return Ok(None);
            }
            crate::expand::add_note(&format!("{word}は {} で取る", point_text(&hit[1..])));
            return Ok(Some(best.expr()));
        }
        crate::expand::add_note(&format!("{word}になるのは {}", if rays.is_empty() { place_text(&on, edge) } else { format!("{} とそこから伸びる縁の上", place_text(&on, false)) }));
        // スライダーの残る式は、式のまま（動かすたびに描き直さない）
        if !sliders.keys().any(|s| e.uses_var(s)) {
            return Ok(Some(best.expr()));
        }
    } else if strict {
        return Ok(None);
    } else if let Some(text) = ranges(&vertices, &values, max, edge) {
        crate::expand::add_note(&format!("{word}になるのは {text}"));
    } else {
        crate::expand::add_note(&format!("{word}は、頂点 {} 個での値の{}です", vertices.len(), if max { "最大" } else { "最小" }));
    }
    let mut kept: Vec<Expr> = Vec::new();
    for v in values {
        if !kept.contains(&v) {
            kept.push(v);
        }
    }
    let mut values = kept;
    // max・min の命令は 2 つずつ
    Ok(if values.len() == 1 { values.pop() } else { crate::views::setmath::paired(values, if max { Func::Max } else { Func::Min }) })
}

/// 頂点の平均（面の内側の点）
fn middle(face: &[&Ray]) -> Ray {
    let count = Num::whole(face.len() as i32);
    (0..face[0].len()).map(|k| face.iter().fold(zero(), |s, v| s.add(&v[k])).div(&count)).collect()
}

/// 開いた絶対値の和の形の、頂点での値の最大
fn corner_value(b: &super::balls::Ball, e: &Expr, vars: &[String], max: bool) -> Option<(Expr, String)> {
    let values: Option<Vec<Num>> = b.corners().iter().map(|v| number(&e.substitute(&|w| vars.iter().position(|n| n == w).map(|k| v[k + 1].expr())))).collect();
    let best = values?.into_iter().reduce(|m, a| if a.cmp(&m).is_gt() == max { a } else { m })?;
    Some((best.expr(), String::new()))
}

/// 近づくだけで取られない上限・下限 `v`: 最大・最小なら「無い」、上限・下限ならその値
fn unreached(v: &Expr, e: &Expr, max: bool, taken: bool) -> Result<Expr, String> {
    let sliders = crate::expand::sliders();
    let used: Vec<String> = sliders.keys().filter(|s| e.uses_var(s)).cloned().collect();
    crate::expand::note_params(&used);
    if !taken {
        crate::expand::add_note(&format!("{}に限りなく近づくが、ちょうど取る選び方は無い", if max { "上限" } else { "下限" }));
        return Ok(v.clone());
    }
    let (word, side) = if max { ("最大値", "上限") } else { ("最小値", "下限") };
    Err(match number(v) {
        Some(n) => format!("{word}は無い（{side}は {}。取られない）", super::super::set_of_sets::number_text(&n)),
        None => format!("{word}は無い（{side}は文字の値で決まり、どの値でも取られない）"),
    })
}

/// 関数の定義の中の $\max\{f(x,y)\mid(x,y)\in D\}$ で、$f$ に仮引数が残るもの（集合の上限の道は、値の決まった式だけを読む）
pub(crate) fn with_argument(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Option<Expr>, String> {
    let ([Expr::Cond(f)], true) = (args, matches!(op, "maxof" | "minof" | "supof" | "infof")) else { return Ok(None) };
    let Formula::Set(SetE::Builder { point, cond }) = &**f else { return Ok(None) };
    let mut vars = Vec::new();
    point.collect_vars(&mut vars);
    if !vars.iter().any(|v| crate::expand::is_argument(v)) {
        return Ok(None);
    }
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let [Formula::In(at, set)] = parts.as_slice() else { return Ok(None) };
    let Some(names) = crate::bound::distinct_names(at) else { return Ok(None) };
    let names: Vec<String> = names.into_iter().map(String::from).collect();
    extreme(x, set, &names, point, matches!(op, "maxof" | "supof"), op.starts_with('m'))
}

/// 注に書く文字。仮引数 `#0` なら、多面体の上の最大を右辺に持つ定義の、書いた引数の名前
pub(super) fn letter_of(name: &str) -> String {
    let Some(k) = name.strip_prefix('#').and_then(|k| k.parse::<usize>().ok()) else { return crate::expand::screen_name(name) };
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let mut found: Vec<String> = lines
        .iter()
        .filter_map(|l| {
            let (head, body) = l.split_once('=')?;
            ["@choicemax", "@choicemin", "@choicesup", "@choiceinf", "@max", "@min", "@sup", "@inf"].iter().any(|o| body.contains(o)).then_some(())?;
            let inner = head.trim().strip_suffix(')')?.split_once('(')?.1;
            inner.split(',').nth(k).map(|v| crate::expand::screen_name(v.trim()))
        })
        .collect();
    found.sort();
    found.dedup();
    if let [one] = found.as_slice() { one.clone() } else { "引数".into() }
}

/// 文字が 1 つ残る式の、文字の範囲ごとの最大になる所（どの頂点の値も、その文字の 1 次式のとき）
fn ranges(vertices: &[Ray], values: &[Expr], max: bool, edge: bool) -> Option<String> {
    let sliders = crate::expand::sliders();
    let mut names = Vec::new();
    values.iter().for_each(|v| v.collect_vars(&mut names));
    names.retain(|n| !sliders.contains_key(n));
    names.sort();
    names.dedup();
    let [name] = names.as_slice() else { return None };
    let var = std::slice::from_ref(name);
    // 小さいほうを探すときは、符号を変えて大きいほうに
    let lines: Vec<Row> = values.iter().map(|v| <[Row; 1]>::try_from(largest(v, var)?).ok().map(|[r]| if max { r } else { scaled(&r, &Num::whole(-1)) })).collect::<Option<_>>()?;
    let mut cuts: Vec<Num> = Vec::new();
    for (k, a) in lines.iter().enumerate() {
        for b in &lines[..k] {
            let slope = a[1].sub(&b[1]);
            if !slope.is_zero() {
                cuts.push(b[0].sub(&a[0]).div(&slope));
            }
        }
    }
    cuts.sort_by(Num::cmp);
    cuts.dedup_by(|a, b| a.cmp(b).is_eq());
    let best = |b: &Num| -> Vec<usize> {
        let v: Vec<Num> = lines.iter().map(|l| l[0].add(&l[1].mul(b))).collect();
        let m = v.iter().fold(&v[0], |m, a| if a.cmp(m).is_gt() { a } else { m }).clone();
        (0..v.len()).filter(|k| v[*k].cmp(&m).is_eq()).collect()
    };
    // 折れ目だけ（上から見える境）
    let show = |on: &Vec<usize>| place_text(&on.iter().map(|k| &vertices[*k]).collect::<Vec<_>>(), edge);
    pieces(&letter_of(name), &cuts, best, show)
}

/// 文字の範囲ごとの文「b < 0 では …、b = 0 では …、b > 0 では …」。`best` の答えが同じ、隣どうしの範囲はつなぐ。範囲が多すぎれば None
pub(super) fn pieces<K: PartialEq>(letter: &str, cuts: &[Num], best: impl Fn(&Num) -> K, show: impl Fn(&K) -> String) -> Option<String> {
    let half = Num::whole(1).div(&Num::whole(2));
    let between = |k: usize| match (k.checked_sub(1).and_then(|k| cuts.get(k)), cuts.get(k)) {
        (Some(a), Some(b)) => a.add(b).mul(&half),
        (Some(a), None) => a.add(&Num::whole(1)),
        (None, Some(b)) => b.sub(&Num::whole(1)),
        (None, None) => zero(),
    };
    let mut pieces: Vec<(Option<Num>, K)> = vec![(None, best(&between(0)))];
    for (k, c) in cuts.iter().enumerate() {
        let next = best(&between(k + 1));
        if pieces.last().is_some_and(|p| p.1 != next) {
            pieces.push((Some(c.clone()), next));
        }
    }
    if pieces.len() > SHOWN + 1 {
        return None;
    }
    let text = super::super::set_of_sets::number_text;
    let mut out = Vec::new();
    for (k, (from, on)) in pieces.iter().enumerate() {
        let to = pieces.get(k + 1).and_then(|p| p.0.as_ref());
        let range = match (from, to) {
            (None, None) => String::new(),
            (None, Some(b)) => format!("{letter} < {} では ", text(b)),
            (Some(a), None) => format!("{letter} > {} では ", text(a)),
            (Some(a), Some(b)) => format!("{} < {letter} < {} では ", text(a), text(b)),
        };
        if let Some(a) = from {
            out.push(format!("{letter} = {} では {}", text(a), show(&best(a))));
        }
        out.push(format!("{range}{}", show(on)));
    }
    Some(out.join("、"))
}


#[cfg(test)]
mod tests {
    use super::*;

    fn poly(rows: &[&[i32]]) -> Poly {
        Poly { dims: rows[0].len() - 1, rows: rows.iter().map(|r| (r.iter().map(|v| Num::whole(*v)).collect(), false)).collect() }
    }

    /// $\pm x_1\pm\dots\pm x_n\le1$
    fn diamond(n: usize) -> Poly {
        let rows = (0..1u32 << n).map(|m| (std::iter::once(Num::whole(-1)).chain((0..n).map(|k| Num::whole(if m >> k & 1 == 1 { 1 } else { -1 }))).collect(), false));
        Poly { dims: n, rows: rows.collect() }
    }

    #[test]
    fn vertices_of_known_polytopes() {
        for n in 2..=6 {
            let g = diamond(n).generators().unwrap().unwrap();
            assert_eq!((g.vertices.len(), g.rays.len()), (2 * n, 0), "{n}");
            // 立方体 −1 ≤ x_k ≤ 1
            let cube = Poly { dims: n, rows: (0..n).flat_map(|k| [1, -1].map(|s| ((0..=n).map(|j| Num::whole(if j == 0 { -1 } else if j == k + 1 { s } else { 0 })).collect(), false))).collect() };
            assert_eq!(cube.generators().unwrap().unwrap().vertices.len(), 1 << n, "{n}");
        }
    }

    #[test]
    fn unbounded_flat_and_empty() {
        // 第 1 象限: 頂点 1 つと向き 2 つ
        let g = poly(&[&[0, -1, 0], &[0, 0, -1]]).generators().unwrap().unwrap();
        assert_eq!((g.vertices.len(), g.rays.len()), (1, 2));
        // 線分 x + y = 1, x, y ≥ 0
        let g = poly(&[&[-1, 1, 1], &[1, -1, -1], &[0, -1, 0], &[0, 0, -1]]).generators().unwrap().unwrap();
        assert_eq!((g.vertices.len(), g.rays.len()), (2, 0));
        // x ≤ −1 かつ x ≥ 1
        assert!(poly(&[&[1, 1, 0], &[1, -1, 0]]).generators().unwrap().is_none());
        // 1 点を 4 つの条件が囲む
        let g = poly(&[&[0, 1, 1], &[0, -1, 1], &[0, 1, -1], &[0, -1, -1]]).generators().unwrap().unwrap();
        assert_eq!((g.vertices.len(), g.rays.len()), (1, 0));
    }
}
