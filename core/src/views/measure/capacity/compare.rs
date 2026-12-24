//! 集合関数の性質（文書 41 の CG8）: 有限集合の上で足し算が成り立つか・2 つの集合について凸か凹か、2 つの関数が同じ順に並ぶか。
//!
//! $\nu(A\cup B)+\nu(A\cap B)\ge\nu(A)+\nu(B)$（凸）は、全部の $A$ と、$A$ に入らない 2 点 $p,q$ について
//! $\nu(A\cup\{p,q\})+\nu(A)\ge\nu(A\cup\{p\})+\nu(A\cup\{q\})$ を見れば分かる（同じこと）。
//! 凸なら $(C)\int(f+g)\,d\nu\ge(C)\int f\,d\nu+(C)\int g\,d\nu$。$f$ と $g$ が同じ順に並べば、どんな $\nu$ でも足せる

use super::super::exprs::{self, var};
use super::super::mass::Meter;
use super::integral::{asked, listed, title, Asked, Way};
use super::{order, short, subset, Capacity, Rule};
use crate::expand::Expander;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::views::darboux::shape::{rises, shape};
use crate::views::Row;
use std::cmp::Ordering;

/// 部分集合を全部測る点の数（2¹² = 4096 個まで。これより多ければ、性質は言わない）
const ALL: usize = 12;

/// 有限集合の部分集合ごとの値
pub(super) struct Lattice {
    pub points: Vec<(f64, Expr)>,
    pub values: Vec<f64>,
}

/// 2 つの集合について凸・凹か（破れる組の文）
pub(super) struct Bend {
    pub convex: Result<(), String>,
    pub concave: Result<(), String>,
}

impl Lattice {
    fn text(&self, mask: u64) -> String {
        subset(&self.points, mask)
    }

    /// 足し算が成り立つか（成り立たなければ、重ならない 2 つの集合）
    pub fn additive(&self) -> Result<(), (u64, u64)> {
        for mask in 1..self.values.len() as u64 {
            let low = mask & mask.wrapping_neg();
            let rest = mask ^ low;
            if rest != 0 && order(self.values[mask as usize], self.values[rest as usize] + self.values[low as usize]) != Ordering::Equal {
                return Err((low, rest));
            }
        }
        Ok(())
    }

    pub fn bend(&self) -> Bend {
        let mut out = Bend { convex: Ok(()), concave: Ok(()) };
        let n = self.points.len();
        for mask in 0..self.values.len() as u64 {
            for p in (0..n).filter(|p| mask >> p & 1 == 0) {
                for q in (p + 1..n).filter(|q| mask >> q & 1 == 0) {
                    let (a, b) = (mask | 1 << p, mask | 1 << q);
                    let v = |m: u64| self.values[m as usize];
                    let (joined, apart) = (v(a | b) + v(mask), v(a) + v(b));
                    let side = match order(joined, apart) {
                        Ordering::Less => &mut out.convex,
                        Ordering::Greater => &mut out.concave,
                        Ordering::Equal => continue,
                    };
                    if side.is_ok() {
                        *side = Err(format!("A = {}・B = {}", self.text(a), self.text(b)));
                    }
                }
            }
        }
        out
    }
}

impl Capacity {
    /// 有限集合の部分集合の全部の値（多すぎる・測れないものがあれば None）
    pub(super) fn lattice(&self, x: &mut Expander, on: &SetE) -> Option<Lattice> {
        if let Rule::Table { points, values } = &self.rule {
            return Some(Lattice { points: points.clone(), values: values.iter().map(|v| v.value).collect() });
        }
        let points: Vec<(f64, Expr)> = listed(x, on)?.into_iter().map(|e| exprs::value(&e, x.params).map(|v| (v, e))).collect::<Option<_>>()?;
        if points.len() > ALL {
            return None;
        }
        let job = crate::timing::job();
        let mut values = Vec::with_capacity(1 << points.len());
        for mask in 0..1u64 << points.len() {
            let own: Vec<Expr> = points.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1).map(|(_, p)| p.1.clone()).collect();
            let set = if own.is_empty() { SetE::Empty } else { SetE::Finite(own) };
            values.push(crate::expand::isolated(|| self.size(x, &set)).ok()?.value);
            if mask % 64 == 63 && job.out_of_time() {
                return None;
            }
        }
        Some(Lattice { points, values })
    }

    /// 範囲 `on` の部分集合で、足し算が成り立つか（分からなければ None）
    pub(super) fn adds_up(&self, x: &mut Expander, on: &SetE) -> Option<bool> {
        self.lattice(x, on).map(|l| l.additive().is_ok())
    }
}

/// 和の項に分ける
fn terms<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            terms(a, out);
            terms(b, out);
        }
        e => out.push(e),
    }
}

/// $\int(f+g)$ と $\int f+\int g$ を比べる行（どの関係でも）に、足せるか・凸かの説明を添える。値は両辺を別々に計算したもの
pub(in crate::views::measure) fn told(row: &Row) {
    let text = row.source;
    if !text.contains("@lebint(") || !text.contains(['=', '<', '>', '≤', '≥', '≠']) {
        return;
    }
    let Ok(Formula::Chain(c)) = crate::parser::parse_formula(text, &crate::expand::names()) else { return };
    let ([l, r], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let mut read = |e: &Expr| -> Option<Vec<Asked>> {
        let mut parts = Vec::new();
        terms(e, &mut parts);
        parts
            .into_iter()
            .map(|p| match p {
                Expr::Binder { op, var: v, args, body } if op == "lebint" => {
                    let all = vec![var(v), args[0].clone(), args[1].clone(), (**body).clone()];
                    crate::expand::isolated(|| asked(&mut x, &all))?.ok()
                }
                _ => None,
            })
            .collect()
    };
    let (Some(l), Some(r)) = (read(l), read(r)) else { return };
    let (one, two, rel) = match (l.as_slice(), r.as_slice()) {
        ([one], [a, b]) => (one, [a, b], *rel),
        ([a, b], [one]) => (one, [a, b], exprs::turned(*rel)),
        _ => return,
    };
    // 同じ ν・同じ範囲の、f + g と f・g か
    let same = |q: &Asked| q.way == Way::Choquet && q.by.name == one.by.name && q.on == one.on;
    if !two.iter().all(|q| same(q)) || one.way != Way::Choquet || one.by.measure.is_some() {
        return;
    }
    let mut parts = Vec::new();
    terms(&one.f, &mut parts);
    let sum = |a: &Expr, b: &Expr| {
        let mut own = Vec::new();
        terms(a, &mut own);
        terms(b, &mut own);
        own.len() == parts.len() && own.iter().all(|e| parts.contains(e))
    };
    if !sum(&two[0].f, &two[1].f) {
        return;
    }
    let n = &one.by.name;
    match crate::expand::isolated(|| together(&mut x, two[0], two[1])) {
        Some(Ok(())) => crate::expand::add_note(&format!("足す 2 つの関数は同じ順に並ぶ（片方が大きい点では、もう片方も小さくない）ので、{}は足せます", title(Way::Choquet))),
        Some(Err((a, b))) => crate::expand::add_note(&format!("足す 2 つの関数は x = {} と x = {} で大小が逆なので、{n} で足した層の重なり方が変わります", short(a), short(b))),
        None => {}
    }
    if rel == Rel::Eq {
        return;
    }
    let bend = crate::expand::isolated(|| one.by.lattice(&mut x, &one.on)).map(|l| l.bend());
    if let Some(b) = bend {
        match (b.convex, b.concave) {
            (Ok(()), Ok(())) => crate::expand::add_note(&format!("{n} は足し算が成り立つので、いつも等しくなります")),
            (Ok(()), _) => crate::expand::add_note(&format!("{n} は凸（{n}(A∪B) + {n}(A∩B) ≥ {n}(A) + {n}(B)）なので、どの f・g でも (C)∫(f+g) d{n} ≥ (C)∫f d{n} + (C)∫g d{n}")),
            (_, Ok(())) => crate::expand::add_note(&format!("{n} は凹（{n}(A∪B) + {n}(A∩B) ≤ {n}(A) + {n}(B)）なので、どの f・g でも (C)∫(f+g) d{n} ≤ (C)∫f d{n} + (C)∫g d{n}")),
            _ => crate::expand::add_note(&format!("{n} は凸でも凹でもないので、大小は f・g によって変わります")),
        }
    }
}

/// 2 つの関数が、範囲の上で同じ順に並ぶか（逆になる 2 点。決められなければ None）
fn together(x: &mut Expander, f: &Asked, g: &Asked) -> Option<Result<(), (f64, f64)>> {
    let against = |at: &[(f64, f64, f64)]| {
        at.iter().enumerate().find_map(|(k, p)| {
            at[k + 1..].iter().find(|q| {
                let (d, e) = (order(p.1, q.1), order(p.2, q.2));
                d != Ordering::Equal && e != Ordering::Equal && d != e
            }).map(|q| (p.0, q.0))
        })
    };
    if let Some(points) = listed(x, &f.on) {
        let mut at = Vec::new();
        for p in points {
            let a = std::slice::from_ref(&p);
            at.push((exprs::value(&p, x.params)?, Meter { x }.value_at(&f.f, a).ok()?.value, Meter { x }.value_at(&g.f, a).ok()?.value));
        }
        return Some(against(&at).map_or(Ok(()), Err));
    }
    let spans = super::super::spans(&f.on, x.params).ok()?;
    let [[Some(lo), Some(hi)]] = spans.as_slice() else { return None };
    let (a, b) = (lo.value, hi.value);
    let (p, q) = (x.scalar(&f.f).ok()?, x.scalar(&g.f).ok()?);
    // 逆の 2 点が見つかれば、それが証拠
    // （粗い刻みから。離れた 2 点のほうが分かりやすい）
    for n in [1, 2, 4, 32] {
        let xs: Vec<f64> = (0..=n).map(|k| a + (b - a) * f64::from(k) / f64::from(n)).collect();
        let (u, v) = (exprs::values(&p, "x", &xs, x.params)?, exprs::values(&q, "x", &xs, x.params)?);
        let at: Vec<(f64, f64, f64)> = xs.iter().zip(u).zip(v).map(|((x, u), v)| (*x, u, v)).filter(|p| p.1.is_finite() && p.2.is_finite()).collect();
        if let Some(e) = against(&at) {
            return Some(Err(e));
        }
    }
    // 無いと言うのは、どちらも端から端まで上がるだけ（下がるだけ）と分かるときだけ
    let way = |e: &Expr| -> Option<[bool; 2]> {
        let form = shape(e, "x", x.params, a, b).ok()?;
        let [gap] = form.gaps.as_slice() else { return None };
        let (runs, stuck) = rises(gap, "x", x.params, 10f64.max(2.0 * a.abs()).max(2.0 * b.abs()));
        (form.complete() && stuck.is_empty()).then(|| [runs.iter().all(|r| r.to >= r.from), runs.iter().all(|r| r.to <= r.from)])
    };
    let (p, q) = (way(&p)?, way(&q)?);
    (p[0] && q[0] || p[1] && q[1]).then_some(Ok(()))
}
