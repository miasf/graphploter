//! 頂点を並べずに最大が分かる集合: 中心 $c$ と軸ごとの長さ $s_i$ で決まる 3 つの形
//!
//! | 書き方 | 形 | $a\cdot x$ の最大 |
//! |---|---|---|
//! | $\sum_iw_i\lvert x_i-c_i\rvert\le r$ | $c\pm s_ie_i$ の凸包（$s_i=r/w_i$） | $a\cdot c+\max_i\lvert a_i\rvert s_i$ |
//! | $\max_i\lvert x_i-c_i\rvert\le r$・$[l,u]^n$・軸ごとの不等式 | 箱 $\prod[c_i-s_i,c_i+s_i]$ | $a\cdot c+\sum_i\lvert a_i\rvert s_i$ |
//! | $\lVert x-c\rVert\le r$・$\sum_iq_i(x_i-c_i)^2\le r^2$ | 楕円体（$s_i=r/\sqrt{q_i}$） | $a\cdot c+\sqrt{\sum_i(a_is_i)^2}$ |
//!
//! 最大にする点の全体も、同じ所から出る: 1 つ目は $\lvert a_i\rvert s_i$ が最大の番号の $\pm e_i$ の凸包、2 つ目は $a_i=0$ の軸だけ動く面、3 つ目は 1 点。
//! 1 つ目の頂点は 2n 個なので、[`super::linear`] の道にそのまま渡す。読めない集合は None（頂点を求める道に任せる）

use std::cmp::Ordering;

use super::linear::{affine, expanded, formula, largest, letter_of, opened, pieces, point_text, Poly, Row};
use crate::diff::{add, mul, sub};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::views::setmath::convex::Num;
use crate::views::setmath::number;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// 絶対値の和
    Cross,
    /// 箱
    Cube,
    /// 長さ
    Round,
}

/// 形と、軸ごとの中心・長さ（[`Kind::Round`] は長さの 2 乗）
#[derive(Debug, Clone)]
pub(super) struct Ball {
    pub kind: Kind,
    pub center: Vec<Num>,
    pub reach: Vec<Num>,
    /// 縁の点が 1 つも入らないか（どの条件も <）。縁の入る条件と混ざる集合は読まない
    pub open: bool,
    /// 傾いた楕円体 $\sum_id_iy_i^2\le r$（$y=L^\top(x-c)$）の L（対角が 1 の下三角の、対角より左）。軸の向きなら空
    pub turn: Vec<Vec<Num>>,
}

fn positive(n: &Num) -> bool {
    n.sign_at(1.0) == Ordering::Greater
}

fn negative(n: &Num) -> bool {
    n.sign_at(1.0) == Ordering::Less
}

/// 集合を読む（縁が全部入るか、全部入らないもの）
pub(super) fn read(s: &SetE, depth: usize) -> Option<Ball> {
    if depth > super::linear::DEEP {
        return None;
    }
    match s {
        SetE::Named(n) => {
            let set = crate::expand::set_def(n)?;
            crate::expand::note_used(n);
            read(&set, depth + 1)
        }
        SetE::Product(v) => {
            let mut sides = Sides::new(0);
            for s in v {
                let SetE::Interval { lo, hi, lo_open, hi_open } = s else { return None };
                sides.edge(*lo_open)?;
                sides.edge(*hi_open)?;
                sides.0.push((Some(number(lo).filter(|v| v.v.is_finite())?), Some(number(hi).filter(|v| v.v.is_finite())?)));
            }
            sides.cube()
        }
        SetE::Builder { point, cond } => {
            let (vars, cond) = opened(s, point, cond, depth)?;
            let mut parts = Vec::new();
            crate::relation::conjuncts(&cond, &mut parts);
            let mut sides = Sides::new(vars.len());
            let mut found: Option<Ball> = None;
            for p in &parts {
                let Formula::Chain(c) = p else {
                    // x ∈ ℝⁿ・x ∈ [0,1]ⁿ
                    let [one] = <[Poly; 1]>::try_from(formula(p, &vars, depth + 1)?).ok()?;
                    one.rows.iter().try_for_each(|(r, strict)| sides.edge(*strict).and_then(|_| sides.cut(r)))?;
                    continue;
                };
                for (k, r) in c.rels.iter().enumerate() {
                    let (a, b) = (expanded(&c.exprs[k])?, expanded(&c.exprs[k + 1])?);
                    let gap = match r {
                        // 球面・楕円面の上の 1 次式の最大は、中まで入れた形と同じ
                        Rel::Eq if parts.len() == 1 && c.rels.len() == 1 && vars.len() > 1 => {
                            let either = [sub(a.clone(), b.clone()), sub(b, a)].iter().find_map(|g| norm(g, &vars, &mut Sides::new(vars.len())).flatten().filter(|b| b.kind == Kind::Round));
                            return either;
                        }
                        Rel::Le | Rel::Lt => sub(a, b),
                        Rel::Ge | Rel::Gt => sub(b, a),
                        _ => return None,
                    };
                    sides.edge(matches!(r, Rel::Lt | Rel::Gt))?;
                    match norm(&gap, &vars, &mut sides)? {
                        None => {}
                        Some(b) if found.is_none() => found = Some(b),
                        Some(_) => return None,
                    }
                }
            }
            match found {
                Some(b) => sides.0.iter().all(|s| s.0.is_none() && s.1.is_none()).then(|| Ball { open: sides.1 == Some(true), ..b }),
                None => sides.cube(),
            }
        }
        _ => None,
    }
}

/// 軸ごとの下の端・上の端
struct Sides(Vec<(Option<Num>, Option<Num>)>, Option<bool>);

impl Sides {
    fn new(n: usize) -> Sides {
        Sides(vec![(None, None); n], None)
    }

    /// 条件 1 つの縁の開閉。ほかの条件と違えば None
    fn edge(&mut self, open: bool) -> Option<()> {
        (*self.1.get_or_insert(open) == open).then_some(())
    }

    /// 1 次の条件 `row·(1, x) ≤ 0` を、1 つの軸の端に
    fn cut(&mut self, row: &Row) -> Option<()> {
        let mut at = (1..row.len()).filter(|k| !row[*k].is_zero());
        let k = at.next().filter(|_| at.next().is_none())?;
        let end = row[0].div(&row[k]).neg();
        let side = &mut self.0[k - 1];
        if positive(&row[k]) {
            side.1 = Some(side.1.take().filter(|o| o.cmp(&end).is_le()).unwrap_or(end));
        } else {
            side.0 = Some(side.0.take().filter(|o| o.cmp(&end).is_ge()).unwrap_or(end));
        }
        Some(())
    }

    /// どの軸も両端が決まっていれば箱（空なら None）
    fn cube(self) -> Option<Ball> {
        let half = Num::whole(1).div(&Num::whole(2));
        let mut b = Ball { kind: Kind::Cube, center: Vec::new(), reach: Vec::new(), open: self.1 == Some(true), turn: Vec::new() };
        for (lo, hi) in self.0 {
            let (lo, hi) = (lo?, hi?);
            b.center.push(lo.add(&hi).mul(&half));
            b.reach.push(hi.sub(&lo).mul(&half));
        }
        (!b.reach.iter().any(negative)).then_some(b)
    }
}

/// 和の項（係数と式）
fn terms(e: &Expr, by: &Num, vars: &[String], out: &mut Vec<(Num, Expr)>) -> Option<()> {
    let plain = |e: &Expr| !vars.iter().any(|v| e.uses_var(v));
    match e {
        Expr::Neg(a) => terms(a, &by.neg(), vars, out)?,
        Expr::Bin(BinOp::Add, a, b) => {
            terms(a, by, vars, out)?;
            terms(b, by, vars, out)?;
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            terms(a, by, vars, out)?;
            terms(b, &by.neg(), vars, out)?;
        }
        Expr::Bin(BinOp::Mul, a, b) if plain(a) => terms(b, &by.mul(&number(a)?), vars, out)?,
        Expr::Bin(BinOp::Mul, a, b) if plain(b) => terms(a, &by.mul(&number(b)?), vars, out)?,
        Expr::Bin(BinOp::Div, a, b) if plain(b) => terms(a, &by.div(&number(b).filter(|c| !c.is_zero())?), vars, out)?,
        e => out.push((by.clone(), e.clone())),
    }
    Some(())
}

/// 1 つの文字の 1 次式 $kx_i+m$ の、番号・k・m
fn single(e: &Expr, vars: &[String]) -> Option<(usize, Num, Num)> {
    let [r] = <[Row; 1]>::try_from(largest(e, vars)?).ok()?;
    let mut at = (1..r.len()).filter(|k| !r[*k].is_zero());
    let k = at.next().filter(|_| at.next().is_none())?;
    Some((k - 1, r[k].clone(), r[0].clone()))
}

/// 条件 `gap ≤ 0`。軸ごとの端になるものは `sides` に入れて `Some(None)`、和・長さなら形、読めなければ None
#[allow(clippy::option_option)]
fn norm(gap: &Expr, vars: &[String], sides: &mut Sides) -> Option<Option<Ball>> {
    let mut list = Vec::new();
    terms(gap, &Num::whole(1), vars, &mut list)?;
    let mut rest = Num::whole(0);
    let mut own: Vec<(Num, Expr)> = Vec::new();
    for (c, e) in list {
        if vars.iter().any(|v| e.uses_var(v)) { own.push((c, e)) } else { rest = rest.add(&c.mul(&number(&e)?)) }
    }
    // w·N(x) ≤ −rest
    let up = rest.neg();
    if let [(w, e)] = own.as_slice() {
        if positive(w) {
            match e {
                Expr::Call(Func::Max | Func::Abs, _) if vars.len() > 1 || matches!(e, Expr::Call(Func::Abs, _)) => {
                    let end = up.div(w);
                    leaves(e, &end, vars, sides)?;
                    return Some(None);
                }
                Expr::Call(Func::Sqrt, a) => return round(a.first()?, &up.div(w), vars).map(Some),
                Expr::Bin(BinOp::Pow, a, k) if number(k).is_some_and(|k| k.v == 0.5) => return round(a, &up.div(w), vars).map(Some),
                _ => {}
            }
        }
    }
    let mut row: Row = vec![Num::whole(0); vars.len() + 1];
    if own.iter().all(|(_, e)| affine(e, vars)) {
        row[0] = rest;
        for (w, e) in &own {
            let (k, c, m) = single(e, vars)?;
            row[k + 1] = row[k + 1].add(&w.mul(&c));
            row[0] = row[0].add(&w.mul(&m));
        }
        sides.cut(&row)?;
        return Some(None);
    }
    if own.iter().all(|(_, e)| matches!(e, Expr::Call(Func::Abs, _))) {
        let mut at: Vec<Option<(Num, Num)>> = vec![None; vars.len()];
        for (w, e) in &own {
            let Expr::Call(_, a) = e else { return None };
            let (k, c, m) = single(a.first()?, vars)?;
            let size = if negative(&c) { c.neg() } else { c.clone() };
            if !positive(w) || at[k].is_some() {
                return None;
            }
            at[k] = Some((m.div(&c).neg(), up.div(&w.mul(&size))));
        }
        let (center, reach): (Vec<Num>, Vec<Num>) = at.into_iter().collect::<Option<Vec<_>>>()?.into_iter().unzip();
        return (!negative(&up)).then_some(Some(Ball { kind: Kind::Cross, center, reach, open: false, turn: Vec::new() }));
    }
    // Σ(x_i − c_i)² ≤ r²
    squares(&own, &up, vars).map(Some)
}

/// $\max(\lvert\cdot\rvert,\dots)\le$ `end` の、1 つずつの条件
fn leaves(e: &Expr, end: &Num, vars: &[String], sides: &mut Sides) -> Option<()> {
    if let Expr::Call(Func::Max, a) = e {
        return a.iter().try_for_each(|a| leaves(a, end, vars, sides));
    }
    if !vars.iter().any(|v| e.uses_var(v)) {
        return (!positive(&number(e)?.sub(end))).then_some(());
    }
    for r in largest(e, vars)? {
        let mut r = r;
        r[0] = r[0].sub(end);
        sides.cut(&r)?;
    }
    Some(())
}

/// $\sqrt{S(x)}\le r$
fn round(s: &Expr, r: &Num, vars: &[String]) -> Option<Ball> {
    if negative(r) {
        return None;
    }
    let mut list = Vec::new();
    terms(s, &Num::whole(1), vars, &mut list)?;
    squares(&list, &r.mul(r), vars)
}

/// 1 つの軸だけでない項（$x_1x_2$・$(x_1+x_2)^2$）か
fn mixed(e: &Expr, vars: &[String]) -> bool {
    !affine(e, vars) && vars.iter().filter(|v| e.uses_var(v)).count() > 1
}

/// 2 次式の係数 $\sum_{i\ge j}q_{ij}x_ix_j+\sum l_ix_i+m$ を足し込む。2 次より高い項があれば None
struct Quadratic {
    square: Vec<Vec<Num>>,
    line: Vec<Num>,
    rest: Num,
}

impl Quadratic {
    fn read(list: &[(Num, Expr)], vars: &[String]) -> Option<Quadratic> {
        let n = vars.len();
        let mut q = Quadratic { square: vec![vec![Num::whole(0); n]; n], line: vec![Num::whole(0); n], rest: Num::whole(0) };
        let flat = |e: &Expr| if affine(e, vars) { <[Row; 1]>::try_from(largest(e, vars)?).ok().map(|[r]| r) } else { None };
        for (w, e) in list {
            let (a, b) = match e {
                Expr::Bin(BinOp::Pow, a, k) if number(k).is_some_and(|k| k.v == 2.0) => {
                    let a = if let Expr::Call(Func::Abs, a) = &**a { a.first()? } else { a };
                    (flat(a)?, flat(a)?)
                }
                Expr::Bin(BinOp::Mul, a, b) => (flat(a)?, flat(b)?),
                e => (flat(e)?, std::iter::once(Num::whole(1)).chain(vars.iter().map(|_| Num::whole(0))).collect()),
            };
            q.rest = q.rest.add(&w.mul(&a[0].mul(&b[0])));
            for i in 0..n {
                q.line[i] = q.line[i].add(&w.mul(&a[i + 1].mul(&b[0]).add(&b[i + 1].mul(&a[0]))));
                for j in 0..n {
                    let (hi, lo) = (i.max(j), i.min(j));
                    q.square[hi][lo] = q.square[hi][lo].add(&w.mul(&a[i + 1].mul(&b[j + 1])));
                }
            }
        }
        Some(q)
    }

    /// $q(x)\le$ `most` の、傾いた楕円体（2 次の部分が正定値のときだけ）
    fn ball(self, most: &Num) -> Option<Ball> {
        let n = self.line.len();
        let half = Num::whole(1).div(&Num::whole(2));
        // 対称な行列にして LDLᵀ に分ける
        let at = |i: usize, j: usize| if i == j { self.square[i][i].clone() } else { self.square[i.max(j)][i.min(j)].mul(&half) };
        let (mut low, mut d): (Vec<Vec<Num>>, Vec<Num>) = (Vec::new(), Vec::new());
        for i in 0..n {
            let mut row: Vec<Num> = Vec::new();
            for j in 0..i {
                let s = (0..j).fold(at(i, j), |s, k| s.sub(&row[k].mul(&low[j][k]).mul(&d[k])));
                row.push(s.div(&d[j]));
            }
            let own = (0..i).fold(at(i, i), |s, k| s.sub(&row[k].mul(&row[k]).mul(&d[k])));
            let size = self.square[i][i].v.abs();
            if own.sign_at(size) != Ordering::Greater {
                return None;
            }
            d.push(own);
            low.push(row);
        }
        // 中心: 2Q c = −l
        let mut y: Vec<Num> = Vec::new();
        for i in 0..n {
            y.push((0..i).fold(self.line[i].mul(&half).neg(), |s, k| s.sub(&low[i][k].mul(&y[k]))));
        }
        let center = back(&low, y.iter().zip(&d).map(|(y, d)| y.div(d)).collect());
        // 残りの右辺: most − m + cᵀQc、cᵀQc = −l·c/2
        let up = most.sub(&self.rest).sub(&self.line.iter().zip(&center).fold(Num::whole(0), |s, (l, c)| s.add(&l.mul(c))).mul(&half));
        (!negative(&up)).then(|| Ball { kind: Kind::Round, center, reach: d.iter().map(|d| up.div(d)).collect(), open: false, turn: low })
    }
}

/// $L^\top x=y$ の x
fn back(low: &[Vec<Num>], mut y: Vec<Num>) -> Vec<Num> {
    for i in (0..y.len()).rev() {
        for k in i + 1..y.len() {
            y[i] = y[i].sub(&low[k][i].mul(&y[k]));
        }
    }
    y
}

/// 軸ごとの 2 次式の和 $\sum(q_ix_i^2+l_ix_i)+m\le$ `most`
fn squares(list: &[(Num, Expr)], most: &Num, vars: &[String]) -> Option<Ball> {
    if list.iter().any(|(_, e)| mixed(e, vars)) {
        return Quadratic::read(list, vars)?.ball(most);
    }
    let mut at: Vec<(Num, Num)> = vec![(Num::whole(0), Num::whole(0)); vars.len()];
    let mut most = most.clone();
    for (w, e) in list {
        if !vars.iter().any(|v| e.uses_var(v)) {
            most = most.sub(&w.mul(&number(e)?));
            continue;
        }
        let bare = |e: &Expr| match e {
            Expr::Call(Func::Abs, a) => a.first().cloned(),
            e => Some(e.clone()),
        };
        let (a, b) = match e {
            Expr::Bin(BinOp::Pow, a, k) if number(k).is_some_and(|k| k.v == 2.0) => (bare(a)?, bare(a)?),
            Expr::Bin(BinOp::Mul, a, b) => (a.as_ref().clone(), b.as_ref().clone()),
            e if affine(e, vars) => (e.clone(), Expr::Num(1.0)),
            _ => return None,
        };
        let (k, c, m) = single(&a, vars)?;
        let (c2, m2) = if vars.iter().any(|v| b.uses_var(v)) {
            let (j, c2, m2) = single(&b, vars)?;
            (j == k).then_some((c2, m2))?
        } else {
            (Num::whole(0), number(&b)?)
        };
        at[k].0 = at[k].0.add(&w.mul(&c.mul(&c2)));
        at[k].1 = at[k].1.add(&w.mul(&c.mul(&m2).add(&m.mul(&c2))));
        most = most.sub(&w.mul(&m.mul(&m2)));
    }
    if !at.iter().all(|(q, _)| positive(q)) {
        return None;
    }
    let two = Num::whole(2);
    let center: Vec<Num> = at.iter().map(|(q, l)| if l.is_zero() { Num::whole(0) } else { l.div(&q.mul(&two)).neg() }).collect();
    for ((q, _), c) in at.iter().zip(&center) {
        most = most.add(&q.mul(&c.mul(c)));
    }
    (!negative(&most)).then(|| Ball { kind: Kind::Round, reach: at.iter().map(|(q, _)| most.div(q)).collect(), center, open: false, turn: Vec::new() })
}

/// `vars` の 1 次式の係数 [定数, a₁, a₂, …]（ほかの文字が残ってよい）
fn weights(e: &Expr, vars: &[String]) -> Option<Vec<Expr>> {
    let none = || vec![Expr::Num(0.0); vars.len() + 1];
    let each = |a: Vec<Expr>, f: &dyn Fn(Expr) -> Expr| a.into_iter().map(f).collect::<Vec<_>>();
    if !vars.iter().any(|v| e.uses_var(v)) {
        let mut r = none();
        r[0] = e.clone();
        return Some(r);
    }
    Some(match e {
        Expr::Var(v) => {
            let mut r = none();
            r[1 + vars.iter().position(|w| w == v)?] = Expr::Num(1.0);
            r
        }
        Expr::Neg(a) => each(weights(a, vars)?, &crate::diff::neg),
        Expr::Bin(BinOp::Add, a, b) => weights(a, vars)?.into_iter().zip(weights(b, vars)?).map(|(a, b)| add(a, b)).collect(),
        Expr::Bin(BinOp::Sub, a, b) => weights(a, vars)?.into_iter().zip(weights(b, vars)?).map(|(a, b)| sub(a, b)).collect(),
        Expr::Bin(BinOp::Mul, a, b) if !vars.iter().any(|v| a.uses_var(v)) => each(weights(b, vars)?, &|x| mul((**a).clone(), x)),
        Expr::Bin(BinOp::Mul, a, b) => each(weights(a, vars)?, &|x| mul(x, (**b).clone())),
        Expr::Bin(BinOp::Div, a, b) => each(weights(a, vars)?, &|x| crate::diff::div(x, (**b).clone())),
        Expr::Bin(BinOp::Pow, a, _) => weights(a, vars)?,
        _ => return None,
    })
}

/// 数の項はまとめ、文字の残る項はそのまま足す
#[derive(Default)]
struct Total(Option<Num>, Vec<Expr>);

impl Total {
    fn add(&mut self, e: Result<Num, Expr>) {
        match e {
            Ok(n) => self.0 = Some(self.0.take().map_or(n.clone(), |t| t.add(&n))),
            Err(e) => self.1.push(e),
        }
    }

    fn expr(self) -> Expr {
        let first = self.0.filter(|n| self.1.is_empty() || !n.is_zero()).map(|n| n.expr());
        self.1.into_iter().fold(first, |s, e| Some(s.map_or(e.clone(), |s| add(s, e)))).unwrap_or(Expr::Num(0.0))
    }
}

impl Ball {
    /// 開いた形で、長さが 0 の軸がある（空集合）
    pub fn hollow(&self) -> bool {
        self.open && self.reach.iter().any(Num::is_zero)
    }

    /// 1 次式 `e` に、文字の値によらず 0 でない係数があるか（開いた集合の上では、上限を取らない）
    pub fn slanted(e: &Expr, vars: &[String]) -> bool {
        weights(e, vars).is_some_and(|a| a[1..].iter().any(|c| number(c).is_some_and(|n| !n.is_zero())))
    }

    /// 絶対値の和の形の頂点 $c\pm s_ie_i$（同次座標）
    pub fn corners(&self) -> Vec<Vec<Num>> {
        let mut out = Vec::with_capacity(2 * self.center.len());
        for (k, s) in self.reach.iter().enumerate() {
            for s in [s.neg(), s.clone()] {
                let mut v: Vec<Num> = std::iter::once(Num::whole(1)).chain(self.center.iter().cloned()).collect();
                v[k + 1] = v[k + 1].add(&s);
                out.push(v);
            }
        }
        super::linear::in_order(&mut out);
        out
    }

    /// 1 次式 `e` の最大・最小の式（箱と長さ。絶対値の和は、頂点を渡す）と、そこになる所の注
    pub fn best(&self, e: &Expr, vars: &[String], max: bool) -> Option<(Expr, String)> {
        let a = weights(e, vars).filter(|a| a.len() == self.center.len() + 1)?;
        let sliders = crate::expand::sliders();
        let moving = |e: &Expr| sliders.keys().any(|s| e.uses_var(s));
        // 数に決まる係数（スライダーの入る式は、式のまま）
        let plain: Vec<Option<Num>> = a.iter().map(|e| if moving(e) { None } else { number(e) }).collect();
        let absolute = |n: &Num| if negative(n) { n.neg() } else { n.clone() };
        // 傾いた軸 y での係数 L⁻¹a
        let turned = self.turned(&a[1..], &plain[1..]);
        let mut sum = Total::default();
        let mut far = Total::default();
        sum.add(plain[0].clone().ok_or_else(|| a[0].clone()));
        for (k, (c, s)) in self.center.iter().zip(&self.reach).enumerate() {
            let (e, n) = (&a[k + 1], &plain[k + 1]);
            if !c.is_zero() {
                sum.add(n.as_ref().map(|n| n.mul(c)).ok_or_else(|| mul(c.expr(), e.clone())));
            }
            let (e, n) = turned.as_ref().map_or((e, n), |t| (&t[k].0, &t[k].1));
            far.add(match (self.kind, n) {
                (Kind::Round, Some(n)) => Ok(n.mul(n).mul(s)),
                (Kind::Round, None) => Err(mul(s.expr(), Expr::Bin(BinOp::Pow, Box::new(e.clone()), Box::new(Expr::Num(2.0))))),
                (_, Some(n)) => Ok(absolute(n).mul(s)),
                (_, None) => Err(mul(s.expr(), Expr::Call(Func::Abs, vec![e.clone()]))),
            });
        }
        let far = match (self.kind, far) {
            (Kind::Round, Total(Some(n), v)) if v.is_empty() => n.sqrt().expr(),
            (Kind::Round, t) => Expr::Call(Func::Sqrt, vec![t.expr()]),
            (_, t) => t.expr(),
        };
        let value = if max { add(sum.expr(), far) } else { sub(sum.expr(), far) };
        Some((value, self.place(&a[1..], max)))
    }

    /// 傾いた楕円体の軸での係数 $L^{-1}a$（式と、数に決まればその数）
    fn turned(&self, a: &[Expr], plain: &[Option<Num>]) -> Option<Vec<(Expr, Option<Num>)>> {
        if self.turn.is_empty() {
            return None;
        }
        let mut out: Vec<(Expr, Option<Num>)> = Vec::new();
        for (i, row) in self.turn.iter().enumerate() {
            let next = row.iter().zip(&out).fold((a[i].clone(), plain[i].clone()), |(e, n), (l, (f, m))| {
                if l.is_zero() {
                    return (e, n);
                }
                (sub(e, mul(l.expr(), f.clone())), n.zip(m.as_ref()).map(|(n, m)| n.sub(&l.mul(m))))
            });
            out.push(next);
        }
        Some(out)
    }

    /// 最大になる所の文
    fn place(&self, a: &[Expr], max: bool) -> String {
        let sliders = crate::expand::sliders();
        let mut names = Vec::new();
        a.iter().for_each(|e| e.collect_vars(&mut names));
        names.retain(|n| !sliders.contains_key(n));
        names.sort();
        names.dedup();
        let sign = |n: Num| if max { n } else { n.neg() };
        match names.as_slice() {
            [] => a.iter().map(number).collect::<Option<Vec<_>>>().map(|v| self.spot(&v.into_iter().map(sign).collect::<Vec<_>>())),
            [one] if self.kind == Kind::Cube => {
                // 係数の符号の変わる所で分ける
                let var = std::slice::from_ref(one);
                let lines: Option<Vec<Row>> = a.iter().map(|e| <[Row; 1]>::try_from(largest(e, var)?).ok().map(|[r]| r)).collect();
                lines.and_then(|lines| {
                    let mut cuts: Vec<Num> = lines.iter().filter(|l| !l[1].is_zero()).map(|l| l[0].div(&l[1]).neg()).collect();
                    cuts.sort_by(Num::cmp);
                    cuts.dedup_by(|a, b| a.cmp(b).is_eq());
                    let at = |b: &Num| lines.iter().map(|l| sign(l[0].add(&l[1].mul(b)))).map(|n| if n.is_zero() { 0 } else if positive(&n) { 1 } else { -1 }).collect::<Vec<i32>>();
                    pieces(&letter_of(one), &cuts, at, |k| self.spot(&k.iter().map(|k| Num::whole(*k)).collect::<Vec<_>>()))
                })
            }
            _ => None,
        }
        .unwrap_or_else(|| match self.kind {
            // 0 でない数の係数があれば、どの文字の値でも 1 点
            Kind::Round if a.iter().any(|e| number(e).is_some_and(|n| !n.is_zero())) => "係数のベクトルの向きに進んだ縁の 1 点だけ".into(),
            Kind::Round => "係数のベクトルの向きに進んだ縁の 1 点だけ（係数が全部 0 なら、集合の全部）".into(),
            _ => "軸ごとに、係数の符号の側の端（係数が 0 の軸は、どこでもよい）".into(),
        })
    }

    /// 係数が数に決まるときの所
    fn spot(&self, a: &[Num]) -> String {
        if self.kind == Kind::Round {
            let whole: Vec<Option<Num>> = a.iter().cloned().map(Some).collect();
            let own: Option<Vec<Num>> = self.turned(&a.iter().map(Num::expr).collect::<Vec<_>>(), &whole).and_then(|t| t.into_iter().map(|p| p.1).collect());
            let a = own.as_deref().unwrap_or(a);
            let size = a.iter().zip(&self.reach).fold(Num::whole(0), |t, (a, s)| t.add(&a.mul(a).mul(s))).sqrt();
            if size.is_zero() {
                return "集合の全部".into();
            }
            let from: Vec<Num> = a.iter().zip(&self.reach).map(|(a, s)| a.mul(s).div(&size)).collect();
            let from = if self.turn.is_empty() { from } else { back(&self.turn, from) };
            let p: Vec<Num> = from.iter().zip(&self.center).map(|(a, c)| c.add(a)).collect();
            return format!("{} の 1 点だけ", point_text(&p));
        }
        // 両端
        let ends: Vec<(Num, Num)> = self.center.iter().zip(&self.reach).map(|(c, s)| (c.sub(s), c.add(s))).collect();
        let free: Vec<usize> = (0..a.len()).filter(|k| a[*k].is_zero() && !self.reach[*k].is_zero()).collect();
        let point = |up: bool| ends.iter().zip(a).map(|((lo, hi), a)| if if a.is_zero() { up } else { positive(a) } { hi.clone() } else { lo.clone() }).collect::<Vec<_>>();
        match free.len() {
            0 => format!("{} の 1 点だけ", point_text(&point(true))),
            1 => format!("{}・{} を結ぶ辺の全部", point_text(&point(false)), point_text(&point(true))),
            n if n == a.len() => "集合の全部".into(),
            _ => {
                let one = super::super::set_of_sets::number_text;
                let parts: Vec<String> = ends.iter().zip(point(true)).enumerate().map(|(k, ((lo, hi), p))| if free.contains(&k) { format!("[{}, {}]", one(lo), one(hi)) } else { one(&p) }).collect();
                format!("{} の面の全部", super::linear::listed(&parts))
            }
        }
    }
}
