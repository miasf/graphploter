//! 係数が有理数の多項式の連立 $g_1=\cdots=g_m=0$（変数は 2 つか 3 つ）の、共通の零点の全部。
//!
//! 1. 辞書式順序のグレブナー基底で、解が無い・有限個・無限個（複素数まで広げて）を決める
//! 2. 有限個なら、後ろの変数から順に、平方根の数（実部・虚部）で解く。3 次以上の既約な因数が残るときは、実数の解を近似で出す
//! 3. 無限個なら、式を重なりの無い形に直して読みやすくする。実数の解だけを見るときは、$x^2+y^2=0$ のような和を $x=y=0$ に直し、
//!    それでも無限個なら、でたらめな有理数 $c$ で $x=c$ と切った所に実数の解があることを確かめる（孤立した点は、そういう座標を持たない）

use fieldnum::trees::CollectTree as _;
use super::germ::Cx;
use crate::exact::algebraic::QRad;
use crate::exact::mpoly::MPoly;
use crate::exact::num::{lcm, Int, Rat};
use crate::exact::poly::{self, Poly};
use crate::exact::Budget;
use crate::groebner::{reduced_basis, solve_terms, Terms};

/// 基底 1 つに使う手間
const EFFORT: u64 = 2_000_000;
/// 基底の元の数の上限
const LONGEST: usize = 80;

/// 共通の零点
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Zeros {
    /// 有限個の全部（厳密。空なら 1 つも無い）
    Points(Vec<Vec<Cx>>),
    /// 有限個で、実数の解の近似（全部かどうかは、近似の計算による）
    Near(Vec<Vec<f64>>),
    /// 無限個。共通の零点を決める、簡単にした式と、実数の解が無限個だと確かめたか
    Many(Vec<MPoly>, bool),
    /// 計算が長い
    Unknown,
}

fn terms(p: &MPoly) -> Option<Terms<3>> {
    let l = p.t.values().fold(Int::ONE, |l, c| lcm(&l, &Int::from(c.denominator().clone())));
    p.t.iter()
        .map(|(e, c)| {
            let mut m = [0u16; 3];
            for (k, v) in e.iter().enumerate() {
                m[k] = u16::try_from(*v).ok()?;
            }
            Some((m, c.numerator().clone() * (&l / Int::from(c.denominator().clone()))))
        })
        .collect()
}

fn basis(sys: &[MPoly]) -> Option<Vec<MPoly>> {
    let n = sys.first()?.n;
    let g = reduced_basis::<3>(sys.iter().filter(|p| !p.is_zero()).map(terms).collect::<Option<_>>()?, &Budget::new(EFFORT), f64::INFINITY, LONGEST)?;
    Some(g.into_iter().map(|t| MPoly { n, t: t.into_iter().map(|(m, c)| (m[..n].iter().map(|v| u32::from(*v)).collect::<crate::exact::terms::Exps>(), Rat::from(c))).collect_tree().into() }).collect())
}

fn only_one(g: &[MPoly]) -> bool {
    g.iter().any(|p| p.as_constant().is_some_and(|c| !c.is_zero()))
}

/// 基底の先頭の項に、変数ごとの純粋なべきがそろっているか（解が有限個）
fn finite(g: &[MPoly], n: usize) -> bool {
    (0..n).all(|k| g.iter().filter_map(|p| p.t.keys().last()).any(|e| e.iter().enumerate().all(|(j, v)| (j == k) == (*v > 0))))
}

/// 変数 k の偏微分
pub(crate) fn partial(p: &MPoly, k: usize) -> MPoly {
    let mut out = MPoly::zero(p.n);
    for (e, c) in p.t.iter().filter(|(e, _)| e[k] > 0) {
        let mut f = e.clone();
        f[k] -= 1;
        out.t.insert(f, c.clone() * Rat::from(e[k]));
    }
    out
}

/// 係数を、公約数の無い整数にして、先頭を正に
pub(super) fn tidy(p: &MPoly) -> MPoly {
    let Some(lead) = p.t.values().last() else { return p.clone() };
    let l = p.t.values().fold(Int::ONE, |l, c| lcm(&l, &Int::from(c.denominator().clone())));
    let whole = p.scale(&Rat::from(l));
    let g = whole.t.values().fold(Int::ZERO, |g, c| crate::exact::num::gcd(&g, c.numerator()));
    let sign = if *lead < Rat::ZERO { -Rat::ONE } else { Rat::ONE };
    whole.scale(&(sign / Rat::from(g)))
}

/// 変数 v の係数（低い次数から）
fn coefficients(p: &MPoly, v: usize) -> Vec<MPoly> {
    let mut out = vec![MPoly::zero(p.n); p.deg_in(v) as usize + 1];
    for (e, c) in &p.t {
        let mut f = e.clone();
        let k = std::mem::take(&mut f[v]) as usize;
        out[k].t.insert(f, c.clone());
    }
    out
}

fn raised(p: &MPoly, v: usize, k: u32) -> MPoly {
    MPoly { n: p.n, t: p.t.iter().map(|(e, c)| { let mut e = e.clone(); e[v] += k; (e, c.clone()) }).collect_tree().into() }
}

/// 割り切れるときの商
pub(super) fn divided(a: &MPoly, b: &MPoly) -> Option<MPoly> {
    let (lead, c) = b.t.iter().next_back()?;
    let (mut rest, mut out) = (a.clone(), MPoly::zero(a.n));
    while let Some((e, v)) = rest.t.iter().next_back() {
        let gap: Vec<u32> = e.iter().zip(lead).map(|(x, y)| x.checked_sub(*y)).collect::<Option<_>>()?;
        let one = MPoly { n: a.n, t: [(gap.clone(), v.clone() / c)].into() };
        rest = rest.sub(&b.mul(&one).ok()?).ok()?;
        out.t.extend(one.t);
    }
    Some(out)
}

/// 最大公約数（大きくなりすぎれば None）
pub(super) fn common(a: &MPoly, b: &MPoly) -> Option<MPoly> {
    if a.is_zero() || b.is_zero() {
        return Some(tidy(if a.is_zero() { b } else { a }));
    }
    let Some(v) = (0..a.n).find(|k| a.deg_in(*k) > 0 || b.deg_in(*k) > 0) else { return Some(MPoly::one(a.n)) };
    let content = |p: &MPoly| coefficients(p, v).iter().try_fold(MPoly::zero(p.n), |g, c| common(&g, c));
    let (ca, cb) = (content(a)?, content(b)?);
    let (mut p, mut q) = (divided(a, &ca)?, divided(b, &cb)?);
    if p.deg_in(v) < q.deg_in(v) {
        std::mem::swap(&mut p, &mut q);
    }
    while !q.is_zero() {
        let d = q.deg_in(v);
        if d == 0 {
            p = MPoly::one(a.n);
            break;
        }
        let lead = coefficients(&q, v).pop()?;
        let mut r = p;
        while !r.is_zero() && r.deg_in(v) >= d {
            let k = r.deg_in(v) - d;
            let top = coefficients(&r, v).pop()?;
            r = r.mul(&lead).ok()?.sub(&raised(&q, v, k).mul(&top).ok()?).ok()?;
        }
        p = q;
        q = if r.is_zero() { r } else { tidy(&divided(&r, &content(&r)?)?) };
    }
    Some(tidy(&p.mul(&common(&ca, &cb)?).ok()?))
}

/// 重なりを除いた部分
pub(super) fn squarefree(p: &MPoly) -> Option<MPoly> {
    let g = (0..p.n).try_fold(p.clone(), |g, k| common(&g, &partial(p, k)))?;
    Some(tidy(&divided(p, &g)?))
}

/// 1 つの変数だけの式なら、その変数と 1 変数の多項式
fn single(p: &MPoly) -> Option<(usize, Poly)> {
    let used: Vec<usize> = (0..p.n).filter(|k| p.deg_in(*k) > 0).collect();
    let [v] = used[..] else { return None };
    Some((v, Poly::new(coefficients(p, v).iter().map(|c| c.as_constant()).collect::<Option<_>>()?)))
}

/// 零点の集合を変えずに、式を簡単にする。`real` なら、実数の零点だけを変えない
fn simplified(p: &MPoly, real: bool) -> Option<Vec<MPoly>> {
    let mut p = squarefree(p)?;
    if !real {
        return Some(vec![p]);
    }
    // 実数の根の無い因数
    if let Some((v, u)) = single(&p) {
        let f = poly::factor(&u, &Budget::new(EFFORT));
        if f.complete {
            let mut kept = Poly::constant(Rat::ONE);
            for (g, _) in &f.factors {
                if !crate::exact::roots::isolate(g, &Budget::new(EFFORT)).ok()?.is_empty() {
                    kept = kept.mul(g);
                }
            }
            p = tidy(&kept.0.iter().enumerate().fold(MPoly::zero(p.n), |mut s, (k, c)| {
                if !c.is_zero() {
                    let mut e = vec![0; p.n];
                    e[v] = k as u32;
                    s.t.insert(e, c.clone());
                }
                s
            }));
        }
    }
    // y(x² + y²) = 0 は y = 0（x² + y² = 0 なら y = 0）、x² + y² = 0 は x = 0 かつ y = 0
    let powers: Vec<u32> = (0..p.n).map(|k| p.t.keys().map(|e| e[k]).min().unwrap_or(0)).collect();
    let rest = MPoly { n: p.n, t: p.t.iter().map(|(e, c)| (e.iter().zip(&powers).map(|(a, b)| a - b).collect::<crate::exact::terms::Exps>(), c.clone())).collect_tree().into() };
    let alike = rest.t.len() > 1 && rest.t.iter().all(|(e, c)| e.iter().all(|k| k % 2 == 0) && *c > Rat::ZERO);
    if alike && powers.iter().any(|k| *k > 0) {
        // どの項も 0 になるとき、くくり出した文字のどれかが 0 になるか（定数の項があれば、残りは 0 にならない）
        let forced = rest.t.keys().any(|e| e.iter().enumerate().all(|(k, m)| *m == 0 || powers[k] > 0));
        return Some(vec![if forced { MPoly { n: p.n, t: [(powers, Rat::ONE)].into() } } else { p }]);
    }
    if alike {
        return Some(p.t.keys().map(|e| MPoly { n: p.n, t: [(e.iter().map(|k| u32::from(*k > 0)).collect::<crate::exact::terms::Exps>(), Rat::ONE)].into() }).collect());
    }
    Some(vec![p])
}

/// 共通の零点。`real` なら実数の点だけ
pub(super) fn zeros(sys: &[MPoly], n: usize, real: bool) -> Zeros {
    found(sys, n, real).unwrap_or(Zeros::Unknown)
}

fn found(sys: &[MPoly], n: usize, real: bool) -> Option<Zeros> {
    let mut g = basis(sys)?;
    for _ in 0..12 {
        if only_one(&g) {
            return Some(Zeros::Points(Vec::new()));
        }
        if finite(&g, n) {
            return Some(match points(&g, n, real) {
                Some(p) => Zeros::Points(p),
                None if real => Zeros::Near(near(&g, n)?),
                None => Zeros::Unknown,
            });
        }
        let next: Vec<MPoly> = g.iter().map(|p| simplified(p, real)).collect::<Option<Vec<_>>>()?.concat();
        let next = basis(&next)?;
        if next == g {
            break;
        }
        g = next;
    }
    let sure = !real || spread(&g, n, 0);
    Some(Zeros::Many(g, sure))
}

/// でたらめな有理数の座標を持つ実数の零点があるか
fn spread(g: &[MPoly], n: usize, from: usize) -> bool {
    const AT: [(i64, i64); 10] = [(371, 997), (-389, 991), (1409, 983), (-1511, 977), (4513, 971), (-4703, 967), (37, 953), (-41, 947), (29009, 941), (-28001, 937)];
    (from..n).any(|v| {
        AT.iter().any(|(p, q)| {
            let c = Rat::from_parts_signed(Int::from(*p), Int::from(*q));
            let Ok(cut) = MPoly::var(n, v).sub(&MPoly::constant(n, c)) else { return false };
            let mut sys = g.to_vec();
            sys.push(cut);
            let Some(b) = basis(&sys) else { return false };
            if only_one(&b) {
                false
            } else if finite(&b, n) {
                near(&b, n).is_some_and(|p| !p.is_empty())
            } else {
                spread(&b, n, v + 1)
            }
        })
    })
}

/// 実数の零点の近似
fn near(g: &[MPoly], n: usize) -> Option<Vec<Vec<f64>>> {
    let mut sys: Vec<Terms<3>> = g.iter().map(terms).collect::<Option<_>>()?;
    while sys.len() < n {
        sys.push(sys.first()?.clone());
    }
    Some(solve_terms(&sys, n, &Budget::new(4 * EFFORT), f64::INFINITY)?.into_iter().map(|p| p[..n].to_vec()).collect())
}

/// 有限個の零点の全部を、平方根の数で
fn points(g: &[MPoly], n: usize, real: bool) -> Option<Vec<Vec<Cx>>> {
    let mut found = vec![vec![Cx::zero(); n]];
    for k in (0..n).rev() {
        let level: Vec<&MPoly> = g.iter().filter(|p| (0..k).all(|j| p.deg_in(j) == 0) && p.deg_in(k) > 0).collect();
        let mut next = Vec::new();
        for s in &found {
            let us: Vec<Vec<Cx>> = level.iter().map(|p| at_tail(p, k, s)).collect();
            for r in roots(us, real)? {
                let mut p = s.clone();
                p[k] = r;
                next.push(p);
            }
        }
        found = next;
    }
    found.sort_by(|a, b| {
        let key = |p: &Vec<Cx>| p.iter().flat_map(|c| { let (x, y) = c.approx(); [x, y] }).collect::<Vec<f64>>();
        key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal)
    });
    Some(found)
}

/// 後ろの変数に値を入れた、変数 k の多項式（低い次数から。末尾の 0 は無い）
fn at_tail(p: &MPoly, k: usize, at: &[Cx]) -> Vec<Cx> {
    let mut c = vec![Cx::zero(); p.deg_in(k) as usize + 1];
    for (e, v) in &p.t {
        let mut t = Cx::rational(v.clone());
        for (a, m) in at.iter().zip(e).skip(k + 1) {
            for _ in 0..*m {
                t = t.mul(a);
            }
        }
        c[e[k] as usize] = c[e[k] as usize].add(&t);
    }
    trim(c)
}

fn trim(mut c: Vec<Cx>) -> Vec<Cx> {
    while c.last().is_some_and(Cx::is_zero) {
        c.pop();
    }
    c
}

fn monic(c: &[Cx]) -> Option<Vec<Cx>> {
    let inv = c.last()?.inverse()?;
    Some(c.iter().map(|v| v.mul(&inv)).collect())
}

/// 商と余り（b は先頭が 1）
fn split(a: &[Cx], b: &[Cx]) -> (Vec<Cx>, Vec<Cx>) {
    let mut r = a.to_vec();
    let mut q = vec![Cx::zero(); a.len().saturating_sub(b.len()) + 1];
    while r.len() >= b.len() {
        let k = r.len() - b.len();
        let Some(top) = r.last().cloned() else { break };
        for (i, v) in b.iter().enumerate() {
            r[k + i] = r[k + i].sub(&v.mul(&top));
        }
        r.pop();
        r = trim(r);
        q[k] = top;
    }
    (trim(q), r)
}

fn shared(a: Vec<Cx>, b: Vec<Cx>) -> Option<Vec<Cx>> {
    let (mut a, mut b) = (a, b);
    while !b.is_empty() {
        let m = monic(&b)?;
        let r = split(&a, &m).1;
        a = m;
        b = r;
    }
    monic(&a)
}

fn square_root(d: &Cx, real: bool) -> Option<Option<Cx>> {
    let q = d.as_rational()?;
    if q < Rat::ZERO {
        if real {
            return Some(None);
        }
        return Some(Some(Cx { re: QRad::rational(Rat::ZERO), im: QRad::sqrt_rational(&-q)? }));
    }
    Some(Some(Cx { re: QRad::sqrt_rational(&q)?, im: QRad::rational(Rat::ZERO) }))
}

/// 2 次以下の多項式の根（先頭が 1）。書けなければ None
fn quadratic(c: &[Cx], real: bool) -> Option<Vec<Cx>> {
    match c {
        [a, _] => Some(vec![a.neg()]),
        [a, b, _] => {
            let half = Rat::ONE / Rat::from(2);
            let mid = b.scale(&half).neg();
            let Some(s) = square_root(&mid.mul(&mid).sub(a), real)? else { return Some(Vec::new()) };
            Some(if s.is_zero() { vec![mid] } else { vec![mid.sub(&s), mid.add(&s)] })
        }
        _ => None,
    }
}

/// 1 変数の式の、違う根の数と、重なった根の全部（複素数まで）。平方根の数で書けなければ None。定数なら 0 個
pub(super) fn repeated(c: &[Cx]) -> Option<(usize, Vec<Cx>)> {
    if c.len() < 2 {
        return Some((0, Vec::new()));
    }
    let slope: Vec<Cx> = c.iter().enumerate().skip(1).map(|(k, v)| v.scale(&Rat::from(k as u32))).collect();
    let many = shared(c.to_vec(), slope)?;
    Some((c.len() - many.len(), if many.len() < 2 { Vec::new() } else { roots(vec![many], false)? }))
}

/// 1 変数の式の、違う根の全部（複素数まで）。平方根の数で書けなければ None。定数なら空
pub(super) fn all_roots(c: &[Cx]) -> Option<Vec<Cx>> {
    if c.len() < 2 { Some(Vec::new()) } else { roots(vec![c.to_vec()], false) }
}

/// 式の並びの共通の根。平方根の数で書けなければ None
fn roots(us: Vec<Vec<Cx>>, real: bool) -> Option<Vec<Cx>> {
    let g = us.into_iter().filter(|c| !c.is_empty()).try_fold(Vec::new(), |g, c| if g.is_empty() { monic(&c) } else { shared(g, c) })?;
    if g.len() < 2 {
        // 全部の式が 0 なら、有限個でない（呼ぶ前に外してある）
        return (!g.is_empty()).then(Vec::new);
    }
    let slope: Vec<Cx> = g.iter().enumerate().skip(1).map(|(k, c)| c.scale(&Rat::from(k as u32))).collect();
    let g = split(&g, &shared(g.clone(), slope)?).0;
    let Some(q) = g.iter().map(Cx::as_rational).collect::<Option<Vec<_>>>() else {
        let out = quadratic(&g, real)?;
        return Some(if real { out.into_iter().filter(Cx::is_real).collect() } else { out });
    };
    let f = poly::factor(&Poly::new(q), &Budget::new(EFFORT));
    if !f.complete {
        return None;
    }
    let mut out = Vec::new();
    for (p, _) in &f.factors {
        if real && crate::exact::roots::isolate(p, &Budget::new(EFFORT)).ok()?.is_empty() {
            continue;
        }
        out.extend(quadratic(&p.monic().0.iter().map(|c| Cx::rational(c.clone())).collect::<Vec<_>>(), real)?);
    }
    Some(out)
}
