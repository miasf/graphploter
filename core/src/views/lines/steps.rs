//! 数直線の上の等間隔の点 aℤ+b（文書 27 の NQ5）と、その ∩・∪・∖・△・補集合を、整数の計算で。
//!
//! - 間隔の比と、ずれの比が有理数の仲間を 1 つの組にして、共通の単位の整数にそろえる（[`Class`]）。aℤ+b の共通部分は中国の剰余定理で 1 つの aℤ+b になる
//! - 組の違う 2 つ（ℤ と √2ℤ）の共通の点は高々 1 つ（[`crossings`]）。有理数の比かを式の形から決められないときは、誤りの文にする
//! - 詰まっているかは、集合を作る前の間隔でなく、答えの点の間隔で決める（101ℤ ∩ 103ℤ は 10403 おき）

use std::cmp::Ordering;

use fieldnum::lattice::gcd_ext;

use super::{open_builder, Piece, Row, Tree, Value};
use crate::exact::term::{add, div, mul, neg, sub, Term};
use crate::parser::{BinOp, Expr, Formula, SetE};
use crate::scene::Scene;
use crate::views::quotient::dense::{common, member, near, ratio, shown, vanishes};

/// 周期の中を調べる点の数（これより多ければ、点が 1 つでもあれば詰まっているとみなす）
const SCAN: i128 = 1_000_000;

/// a > 0 の aℤ + b
#[derive(Debug, Clone)]
pub(super) struct Step {
    a: Term,
    b: Term,
}

/// a > 0・元のままの b で、aS + b を木にする（S は ℤ・ℕ・ℤ と区間の共通部分）
fn tree(a: &Term, b: &Term, set: &SetE, row: &Row) -> Option<Tree> {
    let whole = Tree::Step(Step { a: if near(a) < 0.0 { neg(a.clone()) } else { a.clone() }, b: b.clone() });
    // 端 c は a·c + b へ。a が負なら、向きが変わる
    let half = |lo: Option<(Term, bool)>, hi: Option<(Term, bool)>| {
        let put = |e: Option<(Term, bool)>| e.map(|(c, open)| (value(&add(vec![mul(vec![a.clone(), c]), b.clone()])), open));
        let (lo, hi) = (put(lo), put(hi));
        let span = if near(a) < 0.0 { Tree::Span(hi, lo) } else { Tree::Span(lo, hi) };
        Tree::Inter(Box::new(whole.clone()), Box::new(span))
    };
    Some(match set {
        SetE::Numbers('ℤ') => whole,
        SetE::Numbers('ℕ') => half(Some((Term::one(), false)), None),
        SetE::Inter(l, r) => match (&**l, &**r) {
            (SetE::Numbers('ℤ'), SetE::Interval { lo, hi, lo_open, hi_open }) => {
                let end = |e: &Expr, open: bool| if e.infinity_sign().is_some() { Some(None) } else { term(row, e).map(|t| Some((t, open))) };
                half(end(lo, *lo_open)?, end(hi, *hi_open)?)
            }
            _ => return None,
        },
        _ => return None,
    })
}

/// 式の値を、厳密値の道の式で（実数でなければ `None`）
fn term(row: &Row, e: &Expr) -> Option<Term> {
    let defs = crate::expand::current_defs();
    let v = Value::of(row, e)?;
    let t = crate::exact::with_work_limit(300_000, || crate::exact::convert::Converter::new(&defs, row.params).term(e)).0.ok()?;
    ((near(&t) - v.v).abs() <= 1e-9 * (1.0 + v.v.abs())).then_some(t)
}

pub(super) fn value(t: &Term) -> Value {
    Value { v: near(t), exact: t.as_rat().map(|q| crate::groebner::Rat(q.clone())) }
}

/// `numbers/scaled.rs` が書く {k | (k − (b))/(a) ∈ S}（S は ℤ・ℕ・ℤ と区間）の形なら、その木
pub(super) fn of_builder(row: &Row, point: &Expr, cond: &Formula) -> Option<Tree> {
    let (Expr::Var(v), Formula::In(Expr::Bin(BinOp::Div, l, a), s)) = (point, cond) else { return None };
    let Expr::Bin(BinOp::Sub, x, b) = &**l else { return None };
    if **x != Expr::Var(v.clone()) || a.uses_var(v) || b.uses_var(v) {
        return None;
    }
    let (a, b) = (term(row, a)?, term(row, b)?);
    if vanishes(&a) { None } else { tree(&a, &b, s, row) }
}

/// aS + b の行の絵（`set` は S の文）
pub(in crate::views) fn scene(row: &Row, a: &Term, b: &Term, set: &str, kind: String) -> Result<Scene, String> {
    let t = if vanishes(a) {
        Tree::Items(vec![value(b)])
    } else {
        let set = crate::parser::parse_set(set, &[]).map_err(|e| e.to_string())?;
        tree(a, b, &set, row).ok_or("内部エラー: 等間隔の点の形")?
    };
    let mut s = super::line_scene(row, &[t], &SetE::Empty)?;
    s.kind = kind;
    Ok(s)
}

/// 集合の文（`numbers/scaled.rs` が開いたもの）に、数 p が入るか。1 次元の集合でない・決められないときは `None`
pub(in crate::views) fn holds(row: &Row, set: &str, p: &Term) -> Option<bool> {
    let set = crate::parser::parse_set(set, &crate::expand::names()).ok()?;
    let t = Tree::of(row, &open_builder(&set), 0)?;
    let mask = leaves(&t).iter().enumerate().try_fold(0u64, |m, (k, s)| Some(m | u64::from(contains(s, p)?) << k))?;
    let cut = [value(p)];
    Some(truth(&t, &cut, 1, mask, &mut 0))
}

/// p が aℤ + b の点か
fn contains(s: &Step, p: &Term) -> Option<bool> {
    ratio(&div(sub(p.clone(), s.b.clone()), s.a.clone())).map(|r| r.is_some_and(|r| *r.denominator() == crate::exact::num::Nat::ONE))
}

/// 木の中の等間隔の点（出てくる順。ℤ も）
fn leaves(t: &Tree) -> Vec<Step> {
    let mut out = Vec::new();
    t.visit(&mut |t| match t {
        Tree::Step(s) => out.push(s.clone()),
        Tree::Whole => out.push(Step { a: Term::one(), b: Term::zero() }),
        _ => {}
    });
    out
}

/// 区切り `cuts` の k 番目の所（奇数は点、偶数は間）が集合に入るか。`mask` は等間隔の点のどれに乗っているか（出てくる順のビット）
fn truth(t: &Tree, cuts: &[Value], k: usize, mask: u64, next: &mut u32) -> bool {
    let mut both = |a: &Tree, b: &Tree| {
        let a = truth(a, cuts, k, mask, next);
        (a, truth(b, cuts, k, mask, next))
    };
    match t {
        Tree::Items(items) => k % 2 == 1 && items.iter().any(|v| v.cmp(&cuts[k / 2]) == Ordering::Equal),
        Tree::Span(lo, hi) => {
            // 間 k は、点 k/2 の手前
            let after = |v: &Value, open: bool| match k % 2 {
                1 => match cuts[k / 2].cmp(v) {
                    Ordering::Equal => !open,
                    o => o == Ordering::Greater,
                },
                _ => k > 0 && cuts[k / 2 - 1].cmp(v) != Ordering::Less,
            };
            let before = |v: &Value, open: bool| match k % 2 {
                1 => match cuts[k / 2].cmp(v) {
                    Ordering::Equal => !open,
                    o => o == Ordering::Less,
                },
                _ => k / 2 < cuts.len() && cuts[k / 2].cmp(v) != Ordering::Greater,
            };
            lo.as_ref().is_none_or(|(v, open)| after(v, *open)) && hi.as_ref().is_none_or(|(v, open)| before(v, *open))
        }
        Tree::Whole | Tree::Step(_) => {
            *next += 1;
            mask >> (*next - 1) & 1 == 1
        }
        Tree::Union(a, b) => {
            let (a, b) = both(a, b);
            a || b
        }
        Tree::Inter(a, b) => {
            let (a, b) = both(a, b);
            a && b
        }
        Tree::Diff(a, b) => {
            let (a, b) = both(a, b);
            a && !b
        }
        Tree::Sym(a, b) => {
            let (a, b) = both(a, b);
            a != b
        }
        Tree::Not(a) => !truth(a, cuts, k, mask, next),
    }
}

/// 間隔とずれの比が有理数の仲間。n 番の点は base + n·unit で、仲間の k 番目は n ≡ r (mod m)
struct Class {
    unit: Term,
    base: Term,
    /// （木の中の番号, m, r）
    list: Vec<(u32, i128, i128)>,
}

impl Class {
    fn value(&self, n: i128) -> Value {
        if let (Some(u), Some(b)) = (self.unit.as_rat(), self.base.as_rat()) {
            return value(&Term::Num(b + u * crate::exact::num::Rat::from(crate::exact::num::Int::from(n))));
        }
        Value { v: near(&self.base) + n as f64 * near(&self.unit), exact: None }
    }

    /// 仲間のうち `pick`（ビット）の全部に乗る番号 n ≡ r (mod m)。無ければ `None`
    fn meet(&self, pick: u64) -> Option<(i128, i128)> {
        let mut at = (1i128, 0i128);
        for (_, m, r) in self.list.iter().enumerate().filter(|(k, _)| pick >> k & 1 == 1).map(|p| p.1) {
            let (g, u, _) = gcd_ext(at.0, *m);
            if (r - at.1) % g != 0 {
                return None;
            }
            // at.1 + at.0·t ≡ r (mod m)
            let t = ((r - at.1) / g).checked_mul(u)?.rem_euclid(m / g);
            let l = at.0.checked_mul(m / g)?;
            at = (l, at.0.checked_mul(t)?.checked_add(at.1)?.rem_euclid(l));
        }
        Some(at)
    }

    /// 仲間の全部をくり返す周期
    fn period(&self) -> i128 {
        self.list.iter().try_fold(1i128, |l, (_, m, _)| l.checked_mul(m / gcd_ext(l, *m).0)).unwrap_or(i128::MAX)
    }

    /// 仲間の番号のビットを、木の中のビットに
    fn mask(&self, pick: u64) -> u64 {
        self.list.iter().enumerate().filter(|(k, _)| pick >> k & 1 == 1).fold(0, |m, (_, (i, ..))| m | 1 << i)
    }

    /// n が乗る仲間が、ちょうど `pick` か（`pick` には乗っている n で呼ぶ）
    fn only(&self, pick: u64, n: i128) -> bool {
        self.list.iter().enumerate().all(|(k, (_, m, r))| pick >> k & 1 == 1 || (n - r).rem_euclid(*m) != 0)
    }
}

const UNDECIDED: &str = "点の間隔の比が有理数かどうかを、式の形からは判定できません。∩・∪・∖ をやめて、1 つずつの行にしてください";

fn classes(list: &[Step]) -> Result<Vec<Class>, String> {
    let mut groups: Vec<Vec<(usize, crate::exact::num::Rat, crate::exact::num::Rat)>> = Vec::new();
    'step: for (k, s) in list.iter().enumerate() {
        for g in &mut groups {
            let first = &list[g[0].0];
            let Some(a) = ratio(&div(s.a.clone(), first.a.clone())).ok_or(UNDECIDED)? else { continue };
            let Some(b) = ratio(&div(sub(s.b.clone(), first.b.clone()), first.a.clone())).ok_or(UNDECIDED)? else { continue };
            g.push((k, a, b));
            continue 'step;
        }
        groups.push(vec![(k, crate::exact::num::Rat::ONE, crate::exact::num::Rat::ZERO)]);
    }
    let build = |g: Vec<(usize, _, _)>| {
        let first = &list[g[0].0];
        let all: Vec<_> = g.iter().flat_map(|(_, a, b)| [a, b]).cloned().collect();
        let (n, unit) = common(&all).ok_or("点の間隔の数が大きすぎます")?;
        let list = g.iter().zip(n.chunks_exact(2)).map(|((k, ..), n)| (*k as u32, n[0], n[1].rem_euclid(n[0]))).collect();
        Ok(Class { unit: mul(vec![Term::Num(unit), first.a.clone()]), base: first.b.clone(), list })
    };
    groups.into_iter().map(build).collect()
}

/// 組の違う 2 つの等間隔の点の、共通の点（高々 1 つずつ）
fn crossings(list: &[Step]) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for (k, p) in list.iter().enumerate() {
        for q in &list[k + 1..] {
            // 間隔の比が有理数なら、共通の点は組の中で数える（ずれの比が有理数でなければ、交わらない）
            if ratio(&div(q.a.clone(), p.a.clone())).ok_or(UNDECIDED)?.is_none() {
                if let Some(c) = member(&[p.a.clone(), q.a.clone()], &sub(q.b.clone(), p.b.clone())).ok_or(UNDECIDED)? {
                    let n = Term::Num(crate::exact::num::Rat::from(c[0].clone()));
                    out.push(value(&add(vec![p.b.clone(), mul(vec![n, p.a.clone()])])));
                }
            }
        }
    }
    Ok(out)
}

pub(super) fn has(t: &Tree) -> bool {
    let mut found = false;
    t.visit(&mut |t| found |= matches!(t, Tree::Step(_)));
    found
}

/// 計算できる形か（できなければ、その理由）
pub(super) fn check(t: &Tree) -> Result<(), String> {
    if !has(t) {
        return Ok(());
    }
    let list = leaves(t);
    if list.len() > 60 {
        return Err("等間隔の点の集合が多すぎます（60 個まで）".into());
    }
    crossings(&list)?;
    if classes(&list)?.iter().any(|c| c.list.len() > 16) {
        return Err("間隔の比が有理数の集合が多すぎます（16 個まで）".into());
    }
    Ok(())
}

/// 点と区間の並び（小さい順）と、点が画素より詰まっている所があるか。[`check`] を通った木だけ
pub(super) fn pieces(t: &Tree, view: Option<(f64, f64, f64)>) -> (Vec<Piece>, bool) {
    let steps = leaves(t);
    let (Some((lo, hi, px)), Ok(classes), Ok(mut cuts)) = (view, classes(&steps), crossings(&steps)) else { return (Vec::new(), false) };
    t.visit(&mut |t| match t {
        Tree::Items(v) => cuts.extend(v.iter().cloned()),
        Tree::Span(a, b) => cuts.extend(a.iter().chain(b).map(|e| e.0.clone())),
        _ => {}
    });
    cuts.sort_by(Value::cmp);
    cuts.dedup_by(|a, b| a.cmp(b) == Ordering::Equal);
    let most = ((hi - lo) / (2.0 * px) + 1.0).max(2.0);
    let on = |s: &Step, v: &Value| match (&v.exact, s.a.as_rat(), s.b.as_rat()) {
        (Some(q), Some(a), Some(b)) => *((&q.0 - b) / a).denominator() == crate::exact::num::Nat::ONE,
        _ => {
            let n = (v.v - near(&s.b)) / near(&s.a);
            (n - n.round()).abs() <= 1e-9 * (1.0 + n.abs())
        }
    };
    // 点・間の順に、（点なら場所, 本当に入るか, 塗るか）
    let (mut all, mut real, mut filled): (Vec<Value>, Vec<bool>, Vec<bool>) = (Vec::new(), Vec::new(), Vec::new());
    let mut thick = false;
    for k in 0..=2 * cuts.len() {
        if k % 2 == 1 {
            let mask = steps.iter().enumerate().fold(0u64, |m, (i, s)| m | u64::from(on(s, &cuts[k / 2])) << i);
            let inside = truth(t, &cuts, k, mask, &mut 0);
            all.push(cuts[k / 2].clone());
            real.push(inside);
            filled.push(inside);
            continue;
        }
        let base = truth(t, &cuts, k, 0, &mut 0);
        let (before, after) = (k.checked_sub(2).map(|j| &cuts[j / 2]), cuts.get(k / 2));
        let (from, to) = (before.map_or(lo, |v| v.v.max(lo)), after.map_or(hi, |v| v.v.min(hi)));
        let mut points: Vec<Value> = Vec::new();
        let mut dense = false;
        for c in classes.iter().filter(|_| from <= to) {
            let (u, b) = (near(&c.unit), near(&c.base));
            let ends = (((from - b) / u - 1e-6).ceil() as i128, ((to - b) / u + 1e-6).floor() as i128);
            let period = c.period();
            for pick in 1..1u64 << c.list.len() {
                if truth(t, &cuts, k, c.mask(pick), &mut 0) == base {
                    continue;
                }
                let Some((m, r)) = c.meet(pick) else { continue };
                let mut put = |n: i128| {
                    if ends.0 <= n && n <= ends.1 {
                        let v = c.value(n);
                        if before.is_none_or(|b| v.cmp(b) == Ordering::Greater) && after.is_none_or(|a| v.cmp(a) == Ordering::Less) {
                            points.push(v);
                        }
                    }
                };
                let first = r + (ends.0 - r).div_euclid(m) * m;
                if ((to - from) / (m as f64 * u)) <= most {
                    let mut n = first;
                    while n <= ends.1 {
                        if c.only(pick, n) {
                            put(n);
                        }
                        n += m;
                    }
                    continue;
                }
                // 詰まって見える: 1 つの周期の中の点の数から、本当の間隔を見る
                let turns = period / m;
                let found: Vec<i128> = (0..turns.min(SCAN)).map(|j| r + j * m).filter(|n| c.only(pick, *n)).collect();
                let gap = period as f64 / found.len() as f64 * u;
                if turns > SCAN && !found.is_empty() || (to - from) / gap > most {
                    dense = true;
                } else if turns <= SCAN {
                    for r in found {
                        let mut n = r + (ends.0 - r).div_euclid(period) * period;
                        while n <= ends.1 {
                            put(n);
                            n += period;
                        }
                    }
                }
            }
        }
        points.sort_by(Value::cmp);
        thick |= dense;
        for p in points {
            real.extend([base, !base]);
            filled.extend([base || dense, !base]);
            all.push(p);
        }
        real.push(base);
        filled.push(base || dense);
    }
    (super::assemble(&all, &real, &filled), thick)
}

/// 種類の文: 1 つの等間隔の点になれば、その形（2ℤ ∩ 3ℤ は 6ℤ）
pub(super) fn describe(t: &Tree) -> String {
    single(t).unwrap_or_else(|| "数直線の集合（等間隔の点から作ったもの）".into())
}

fn single(t: &Tree) -> Option<String> {
    let mut plain = true;
    t.visit(&mut |t| plain &= !matches!(t, Tree::Items(_) | Tree::Span(..)));
    let steps = leaves(t);
    let mut classes = classes(&steps).ok()?;
    if !plain || truth(t, &[], 0, 0, &mut 0) || classes.len() != 1 {
        return None;
    }
    let c = classes.pop()?;
    let period = c.period();
    if period > 5000 {
        return None;
    }
    let on = |n: i128| {
        let pick = c.list.iter().enumerate().fold(0u64, |p, (k, (_, m, r))| p | u64::from((n - r).rem_euclid(*m) == 0) << k);
        truth(t, &[], 0, c.mask(pick), &mut 0)
    };
    let list: Vec<i128> = (0..period).filter(|n| on(*n)).collect();
    let Some(first) = list.first() else { return Some("空集合".into()) };
    let gap = period / list.len() as i128;
    if period % list.len() as i128 != 0 || !list.iter().enumerate().all(|(k, n)| *n == first + k as i128 * gap) {
        return Some(format!("数直線の集合（間隔 {} でくり返す点）", shown(&mul(vec![Term::int(i64::try_from(period).ok()?), c.unit.clone()]))));
    }
    let a = mul(vec![Term::int(i64::try_from(gap).ok()?), c.unit.clone()]);
    let mut b = add(vec![mul(vec![Term::int(i64::try_from(*first).ok()?), c.unit.clone()]), c.base.clone()]);
    // ずれは 0 以上・間隔より小さく
    let turns = (near(&b) / near(&a) + 1e-12).floor() as i64;
    b = sub(b, mul(vec![Term::int(turns), a.clone()]));
    let front = if a.is_one() { String::new() } else { Some(shown(&a)).filter(|t| !t.contains('/')).unwrap_or_else(|| format!("({})", shown(&a))) };
    let back = if vanishes(&b) { String::new() } else { format!("+{}", shown(&b)) };
    Some(format!("数直線の集合（{front}ℤ{back}）"))
}
