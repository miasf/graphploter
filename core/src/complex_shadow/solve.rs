//! 連立の実数の解の全体が、どんな図形か（影の 1 点の上の解・実の切り口）。
//!
//! 係数が数の 1 次の等式は解いて代入し、残りを次の順で見る。種類・個数・次元・空かどうかは厳密に決め、座標だけを近似値でも返す:
//!
//! - 等式の文字が 1 つ: 根の数だけの点・平行な線・面。2 次以下の有理数・平方根の根は、厳密な数のまま代入して続ける
//! - 2 次以下の等式 1 本: 符号数で種類を、元の座標の長さ（代入で使った式のグラム行列）で半径・半軸を決める
//! - 有限個の連立: [`super::ideal`] の数え方
//! - ほか: 実数の解があるかだけを厳密に、次元は見つけた点の近くで

use super::ideal::{self, Exists, Ring};
use super::pol::*;
use super::project::{holds, simplified, Rel, Sys, Why, R};
use crate::exact::algebraic::QRad;
use crate::exact::num::{Int, Rat};
use crate::exact::poly::{factor, gcd, Poly};
use crate::exact::roots::{isolate, refine};
use crate::exact::Budget;

/// 図形の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// 点・直線・平面（次元は [`Part::dim`]）
    Flat,
    /// 円・球面と、その高い次元
    Sphere,
    Ellipsoid,
    /// 円柱面（切り口が円か球）
    Cylinder,
    EllipticCylinder,
    Hyperbola,
    HyperbolicCylinder,
    OneSheet,
    TwoSheets,
    Cone,
    /// 交わる 2 直線・2 平面
    Crossing,
    Parabola,
    ParabolicCylinder,
    EllipticParaboloid,
    HyperbolicParaboloid,
    /// 平行な 2 直線・2 平面の間（1 次元なら区間）
    Slab,
    /// 1 次の不等式
    Half,
    /// 種類に名前を付けられない 2 次の図形
    Quadric,
    /// 座標の一部の多項式のグラフ
    Graph,
    /// 多項式の曲線・曲面
    Algebraic,
    /// 不等式の領域
    Region,
}

/// 2 次の図形の、どちら側か
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    On,
    Inside,
    Outside,
}

#[derive(Debug, Clone)]
pub(super) struct Part {
    pub kind: Kind,
    pub dim: Option<usize>,
    pub side: Side,
    /// 縁を含まない領域か
    pub open: bool,
    /// 点の座標（平らな図形なら、それぞれの上の、原点にいちばん近い点）
    pub at: Vec<Vec<f64>>,
    /// 点の座標の、厳密な文
    pub exact: Vec<Option<Vec<K>>>,
    /// 個数（`at` が求まらなくても、これは厳密）
    pub count: usize,
    pub center: Option<Vec<f64>>,
    pub radius: Option<f64>,
    pub radius2: Option<K>,
    /// 主軸の向き（長さ 1）と半軸の長さ・実の軸か
    pub axes: Vec<(Vec<f64>, f64, bool)>,
    /// 平らな向き（長さ 1 で直交）
    pub dirs: Vec<Vec<f64>>,
    /// ほかの条件で、一部だけになっているか
    pub cut: bool,
}

impl Part {
    fn new(kind: Kind, dim: Option<usize>) -> Part {
        Part { kind, dim, side: Side::On, open: false, at: Vec::new(), exact: Vec::new(), count: 1, center: None, radius: None, radius2: None, axes: Vec::new(), dirs: Vec::new(), cut: false }
    }
}

impl Part {
    /// 点の並び（`at`・`exact`・`count` は後で入れる）
    pub fn points() -> Part {
        Part::new(Kind::Flat, Some(0))
    }
}

/// 計算の途中で共有するもの
pub(super) struct Ctx {
    pub work: Work,
    /// 係数を丸めた（答えは近似の式についてのもの）
    pub rounded: std::cell::Cell<bool>,
}

impl Ctx {
    pub fn new(rounded: bool, effort: u64) -> Ctx {
        Ctx { work: Work::new(effort), rounded: std::cell::Cell::new(rounded) }
    }
}

/// 有理数の近似（相対に $10^{-15}$ ほど）
fn near(v: f64) -> K {
    rat(crate::exact::num::rat_of_literal(v).unwrap_or(Rat::ZERO))
}

fn rational(p: &Pol, c: &Ctx) -> Pol {
    if p.rational() {
        return p.clone();
    }
    c.rounded.set(true);
    let mut out = Pol::zero(p.n);
    p.t.iter().for_each(|(e, k)| out.put(e.clone(), near(k.approx())));
    out
}

/// 関係の並び（変数は全部、座標）の解の全体。空なら空の並び
pub(super) fn classify(sys: &Sys, n: usize, c: &Ctx) -> Result<Vec<Part>, Why> {
    let coords = (0..n).map(|i| Pol::var(n, i)).collect();
    let mut out: Vec<Part> = Vec::new();
    for p in run(sys, coords, (0..n).collect(), c)? {
        // 同じ次元・同じ向きの平らな図形は、1 つにまとめる
        let same = |q: &&mut Part| p.kind == Kind::Flat && q.kind == Kind::Flat && q.dim == p.dim && q.dirs == p.dirs && !p.cut && !q.cut;
        match out.iter_mut().find(same) {
            Some(q) => {
                for (k, at) in p.at.iter().enumerate() {
                    let twin = p.exact[k].is_some() && q.exact.contains(&p.exact[k]);
                    if !twin {
                        q.at.push(at.clone());
                        q.exact.push(p.exact[k].clone());
                        q.count += 1;
                    }
                }
                if p.at.is_empty() {
                    q.count += p.count;
                }
            }
            None => out.push(p),
        }
    }
    for p in out.iter_mut().filter(|p| p.kind == Kind::Flat && p.at.len() == p.count) {
        let mut order: Vec<usize> = (0..p.at.len()).collect();
        order.sort_by(|a, b| p.at[*a].partial_cmp(&p.at[*b]).unwrap_or(std::cmp::Ordering::Equal));
        p.at = order.iter().map(|k| p.at[*k].clone()).collect();
        p.exact = order.iter().map(|k| p.exact[*k].clone()).collect();
    }
    Ok(out)
}

fn run(sys: &Sys, coords: Vec<Pol>, live: Vec<usize>, c: &Ctx) -> Result<Vec<Part>, Why> {
    let w = &c.work;
    w.spend(1)?;
    let Some(sys) = simplified(sys) else { return Ok(Vec::new()) };
    // 1 次の等式（係数は数）を解いて代入する。2 次の等式 1 本だけなら、図形の種類を見るので代入しない（放物線 $y=x^2$）
    let whole: Vec<usize> = (0..sys.first().map_or(0, |r| r.0.n)).collect();
    let mut order: Vec<(usize, &Rel)> = sys.iter().enumerate().filter(|(_, r)| r.1 == R::Eq).collect();
    order.sort_by_key(|(_, r)| r.0.deg_over(&whole));
    let conic = matches!(order[..], [(_, (p, _))] if p.deg_over(&whole) == 2) && coords.iter().all(|p| p.deg_over(&live) <= 1);
    for (k, (p, _)) in order.into_iter().filter(|_| !conic) {
        for v in live.iter().rev().filter(|v| p.deg_in(**v) == 1) {
            let cs = p.coefs(*v);
            let Some(a) = cs[1].as_constant() else { continue };
            let x = cs[0].scale(&div(&int(-1), &a));
            let next = sys.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, (q, r))| Ok((q.put_in(*v, &x, w)?, *r))).collect::<Result<Sys, Stop>>()?;
            let coords = coords.iter().map(|q| q.put_in(*v, &x, w)).collect::<Result<Vec<_>, _>>()?;
            return run(&next, coords, live.iter().copied().filter(|u| u != v).collect(), c);
        }
    }
    let used = |s: &Sys| live.iter().copied().filter(|v| s.iter().any(|r| r.0.uses(*v))).collect::<Vec<usize>>();
    let act = used(&sys);
    let straight = coords.iter().all(|p| p.deg_over(&live) <= 1);
    if act.is_empty() {
        return Ok(vec![if straight { flat(&coords, &live, true) } else { Part { at: Vec::new(), ..Part::new(Kind::Graph, Some(live.len())) } }]);
    }
    let (eqs, cuts): (Sys, Sys) = sys.iter().cloned().partition(|r| r.1 == R::Eq);
    if eqs.is_empty() && straight && cuts.iter().all(|r| r.1 == R::Ne) {
        // 多項式の 0 の所を除いただけなら、ほとんど全部が残る
        return Ok(vec![Part { cut: true, exact: vec![None], ..flat(&coords, &live, true) }]);
    }
    // 等式の中の文字が 1 つの等式があれば、その根ごとに
    if let Some((p, v)) = eqs.iter().find_map(|(p, _)| if let [v] = used(&vec![(p.clone(), R::Eq)])[..] { Some((p, v)) } else { None }) {
        return one_letter(p, v, &sys, &coords, &live, c);
    }
    // 積の形の等式は分ける（条件の無い 2 次の 1 本は、交わる 2 本のまま）
    for (k, (p, _)) in eqs.iter().enumerate() {
        if conic && cuts.is_empty() {
            break;
        }
        if let Some((v, m)) = live.iter().map(|v| (*v, p.content_in(*v))).find(|(_, m)| *m > 0) {
            let rest = |q: Pol| eqs.iter().enumerate().map(|(j, x)| if j == k { (q.clone(), R::Eq) } else { x.clone() }).chain(cuts.iter().cloned()).collect::<Sys>();
            let mut out = run(&rest(Pol::var(p.n, v)), coords.clone(), live.clone(), c)?;
            out.extend(run(&rest(p.divided(v, m)), coords.clone(), live.clone(), c)?);
            return Ok(out);
        }
    }
    // 1 次式の 2 乗だけの等式（平行な 2 枚）は、1 次の等式 2 本に
    if let Some((e, sides)) = eqs.iter().find_map(|(e, _)| Some((e.clone(), pair(e, &live)?))) {
        let mut out = Vec::new();
        for line in sides {
            let next: Sys = sys.iter().map(|(q, r)| if *q == e { (line.clone(), R::Eq) } else { (q.clone(), *r) }).collect();
            out.extend(run(&next, coords.clone(), live.clone(), c)?);
        }
        return Ok(out);
    }
    if let ([(e, _)], true) = (&eqs[..], straight) {
        if let Some(part) = quadric(e, &coords, &live)? {
            let Some(mut part) = part else { return Ok(Vec::new()) };
            let mut left = Sys::new();
            for (g, r) in &cuts {
                // 等式の定数倍を足して数になる条件は、図形の上で一定
                let key = e.t.keys().find(|k| k.iter().sum::<u16>() == 2).cloned().ok_or(Why::Shape)?;
                let by = div(g.t.get(&key).unwrap_or(&zero()), &e.t[&key]);
                match g.sub(&e.scale(&by)).as_constant() {
                    Some(v) if !r.holds(v.sign()) => return Ok(Vec::new()),
                    Some(_) => {}
                    None => left.push((g.clone(), *r)),
                }
            }
            if left.is_empty() {
                return Ok(vec![part]);
            }
            if part.dim == Some(0) {
                let own = part.exact.iter().flatten().all(|p| solves(&sys, &coords, &live, p));
                return Ok(if own { vec![part] } else { Vec::new() });
            }
            let on = |more: Sys| -> Result<bool, Why> {
                if let [(g, r)] = &more[..] {
                    if let Some(yes) = meets(e, g, *r, c)? {
                        return Ok(yes);
                    }
                }
                Ok(matches!(there(&[(e.clone(), R::Eq)].into_iter().chain(more).collect(), c)?, Exists::Yes(_)))
            };
            if !on(left.clone())? {
                return Ok(Vec::new());
            }
            // どれかの条件の外に、図形の点があるか
            part.cut = false;
            for (g, r) in &left {
                let outside = match r {
                    R::Le => (g.neg(), R::Lt),
                    R::Lt => (g.neg(), R::Le),
                    _ => (g.clone(), R::Eq),
                };
                part.cut |= on(vec![outside])?;
            }
            return Ok(vec![part]);
        }
    }
    if let ([], [(g, r)], true) = (&eqs[..], &cuts[..], straight) {
        if let Some(part) = solid(g, *r, &coords, &live)? {
            return Ok(vec![part]);
        }
    }
    general(&eqs, &cuts, &act, &coords, &live, c)
}

/// $e=k(\ell^2-t)$（ℓ は 1 次式、$\sqrt t$ が平方根の数）なら $\ell\pm\sqrt t$。$t<0$ なら空の並び
fn pair(e: &Pol, live: &[usize]) -> Option<Vec<Pol>> {
    let (m, b, c) = e.quadratic(live)?;
    let (pos, neg) = signature(&m);
    if pos + neg != 1 {
        return None;
    }
    let half = div(&int(-1), &int(2));
    let s0 = solve(&m, &b.iter().map(|v| v.mul(&half)).collect::<Vec<_>>())?;
    let k = (0..live.len()).find(|k| !m[*k][*k].is_zero())?;
    // e = ℓ²/m_kk − (s₀ᵀMs₀ − c)、ℓ = m_k·(s − s₀)
    let t = dot(&s0, &apply(&m, &s0)).sub(&c).mul(&m[k][k]);
    if t.sign() < 0 {
        return Some(Vec::new());
    }
    let root = QRad::sqrt_rational(&t.as_rational()?)?;
    let line = live.iter().zip(&m[k]).fold(Pol::constant(e.n, dot(&m[k], &s0).neg()), |p, (i, a)| p.add(&Pol::var(e.n, *i).scale(a)));
    let side = |s: K| line.add(&Pol::constant(e.n, s));
    Some(if root.is_zero() { vec![line] } else { vec![side(root.clone()), side(root.neg())] })
}

/// 元の座標 p が関係を満たすか。残っている文字の値は、文字がそのまま座標になっているものから読む
fn solves(sys: &Sys, coords: &[Pol], live: &[usize], p: &[K]) -> bool {
    let n = coords.first().map_or(0, |q| q.n);
    let mut v = vec![zero(); n];
    for i in live {
        if let Some(k) = coords.iter().position(|q| *q == Pol::var(n, *i)) {
            v[*i] = p[k].clone();
        }
    }
    holds(sys, &v)
}

/// 2 次の図形 e = 0 の上に $g\le0$（$g<0$）の点があるか。g の最小値が必ずあるとき（図形が有界か、g が遠くで大きくなるとき）は、
/// 最小の点（勾配が 1 次従属の点）の全部で調べる。この方法で決まらなければ None
fn meets(e: &Pol, g: &Pol, r: R, c: &Ctx) -> Result<Option<bool>, Why> {
    let act: Vec<usize> = (0..e.n).filter(|i| e.uses(*i) || g.uses(*i)).collect();
    let m = act.len();
    let grows = |p: &Pol| p.quadratic(&act).map(|(a, ..)| signature(&a));
    let bounded = grows(e).is_some_and(|s| s == (m, 0) || s == (0, m));
    if !matches!(r, R::Le | R::Lt) {
        return Ok(None);
    }
    match grows(g) {
        Some((k, 0)) if k == m => {}
        // 有界でない図形の上で、いくらでも小さくなる
        Some((0, k)) if k == m && !bounded => return Ok(Some(true)),
        _ if bounded => {}
        _ => return Ok(None),
    }
    let to = |p: &Pol| rational(p, c).renumber(m, &|i| act.iter().position(|a| *a == i).unwrap_or(0));
    let (e, g) = (to(e), to(g));
    let mut all = vec![e.clone()];
    for i in 0..m {
        for j in i + 1..m {
            all.push(e.diff(i).mul(&g.diff(j), &c.work)?.sub(&e.diff(j).mul(&g.diff(i), &c.work)?));
        }
    }
    match ideal::ring(&all, &c.work)? {
        Ring::Nothing => Ok(Some(false)),
        Ring::Finite(q) => Ok(Some(q.count(&vec![(g, r)], &c.work)? > 0)),
        Ring::Infinite => Ok(None),
    }
}

/// 関係の並びに実数の解があるか（係数は、要れば有理数に丸める）
fn there(sys: &Sys, c: &Ctx) -> Result<Exists, Why> {
    let n = sys[0].0.n;
    let act: Vec<usize> = (0..n).filter(|i| sys.iter().any(|r| r.0.uses(*i))).collect();
    let sys: Sys = sys.iter().map(|(p, r)| (rational(p, c).renumber(act.len(), &|i| act.iter().position(|a| *a == i).unwrap_or(0)), *r)).collect();
    ideal::exists(&sys, &c.work).map_err(|_| Why::Long)
}

/// 座標が文字の 1 次式の、点・直線・平面・…。`sure` は、座標が厳密か
fn flat(coords: &[Pol], live: &[usize], sure: bool) -> Part {
    let (base, span) = straight(coords, live);
    let dirs = orthonormal(&span.iter().map(|d| d.iter().map(K::approx).collect()).collect::<Vec<Vec<f64>>>());
    // 原点にいちばん近い点（向きのグラム行列を解いて、丸める前に）
    let gram: Mat = span.iter().map(|a| span.iter().map(|b| dot(a, b)).collect()).collect();
    let by = if span.is_empty() { Some(Vec::new()) } else { solve(&gram, &span.iter().map(|d| dot(d, &base)).collect::<Vec<_>>()) };
    let at = match &by {
        Some(by) => base.iter().enumerate().map(|(k, b)| span.iter().zip(by).fold(b.clone(), |b, (d, t)| b.sub(&d[k].mul(t))).approx()).collect(),
        None => foot(&base.iter().map(K::approx).collect::<Vec<_>>(), &dirs),
    };
    let exact = (live.is_empty() && sure).then_some(base);
    Part { at: vec![at], exact: vec![exact], dirs, ..Part::new(Kind::Flat, Some(live.len())) }
}

/// 1 次式の座標の、定数と、文字ごとの向き
fn straight(coords: &[Pol], live: &[usize]) -> (Vec<K>, Mat) {
    let get = |p: &Pol, e: Vec<u16>| p.t.get(&e).cloned().unwrap_or_else(zero);
    let unit = |n: usize, i: Option<usize>| (0..n).map(|k| u16::from(Some(k) == i)).collect::<Vec<u16>>();
    (coords.iter().map(|p| get(p, unit(p.n, None))).collect(), live.iter().map(|i| coords.iter().map(|p| get(p, unit(p.n, Some(*i)))).collect()).collect())
}

/// 向きの張る空間の、正規直交の基底
fn orthonormal(v: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let mut out: Vec<Vec<f64>> = Vec::new();
    for d in v {
        let mut d = d.clone();
        for _ in 0..2 {
            for o in &out {
                let k: f64 = d.iter().zip(o).map(|(a, b)| a * b).sum();
                d.iter_mut().zip(o).for_each(|(a, b)| *a -= k * b);
            }
        }
        let size = d.iter().map(|x| x * x).sum::<f64>().sqrt();
        if size > 1e-12 {
            out.push(d.iter().map(|x| x / size).collect());
        }
    }
    out
}

/// 平らな図形の、原点にいちばん近い点
fn foot(p: &[f64], dirs: &[Vec<f64>]) -> Vec<f64> {
    let mut p = p.to_vec();
    for d in dirs {
        let k: f64 = p.iter().zip(d).map(|(a, b)| a * b).sum();
        p.iter_mut().zip(d).for_each(|(a, b)| *a -= k * b);
    }
    p.iter().map(|v| if v.abs() < 1e-15 { 0.0 } else { *v }).collect()
}

/// 因数（重なりは除く）。偶数次だけの式は、$v^2$ の式として分けてから（$64v^6-27$ の $4v^2-3$）
fn factors(f: &Poly, budget: &Budget) -> Vec<Poly> {
    let own = |f: &Poly| factor(f, budget).factors.into_iter().map(|g| g.0).collect::<Vec<_>>();
    if f.deg() < 4 || f.0.iter().skip(1).step_by(2).any(|c| !c.is_zero()) {
        return own(f);
    }
    let half = Poly::new(f.0.iter().step_by(2).cloned().collect());
    own(&half).iter().flat_map(|g| own(&Poly::new(g.0.iter().flat_map(|c| [c.clone(), Rat::ZERO]).collect()))).collect()
}

/// 等式 p(v) = 0 の根ごとの解
fn one_letter(p: &Pol, v: usize, sys: &Sys, coords: &[Pol], live: &[usize], c: &Ctx) -> Result<Vec<Part>, Why> {
    let rest: Vec<usize> = live.iter().copied().filter(|u| *u != v).collect();
    let at = |x: &K| -> Result<Vec<Part>, Why> { run(&sys.iter().map(|(q, r)| (q.at(v, x), *r)).collect(), coords.iter().map(|q| q.at(v, x)).collect(), rest.clone(), c) };
    if p.deg_in(v) == 2 {
        let cs: Vec<K> = p.coefs(v).iter().filter_map(Pol::as_constant).collect();
        let twice = cs[2].scale(&Rat::from(Int::from(2)));
        let d = cs[1].mul(&cs[1]).sub(&twice.mul(&cs[0]).scale(&Rat::from(Int::from(2))));
        if d.sign() < 0 {
            return Ok(Vec::new());
        }
        if let Some(s) = d.as_rational().and_then(|d| QRad::sqrt_rational(&d)) {
            let mut out = at(&div(&s.sub(&cs[1]), &twice))?;
            if !s.is_zero() {
                out.extend(at(&div(&s.neg().sub(&cs[1]), &twice))?);
            }
            return Ok(out);
        }
    }
    // 3 次以上: 根を区間に分け、ほかの関係の値の符号を、根の区間の上で決める
    let one = |q: &Pol| -> Poly { Poly::new(rational(q, c).coefs(v).iter().map(|k| k.as_constant().and_then(|k| k.as_rational()).unwrap_or(Rat::ZERO)).collect()) };
    let budget = Budget::new(50_000_000);
    let long = |_| Why::Long;
    let mut f = one(p);
    let mine = |q: &Pol| live.iter().all(|u| *u == v || !q.uses(*u));
    let mut signs: Vec<(Poly, R)> = Vec::new();
    let mut others = Sys::new();
    for (q, r) in sys {
        match (mine(q), r) {
            (true, R::Eq) => f = gcd(&f, &one(q)),
            (true, _) => signs.push((one(q), *r)),
            _ => others.push((q.clone(), *r)),
        }
    }
    if f.deg() < 1 {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let mut rest_of = Poly::constant(Rat::ONE);
    for g in factors(&f, &budget) {
        if g.deg() > 2 {
            rest_of = rest_of.mul(&g);
            continue;
        }
        // 2 次以下の因数は、厳密な根で続ける
        let mut e = Pol::zero(p.n);
        for (k, a) in g.0.iter().enumerate() {
            let mut m = vec![0; p.n];
            m[v] = k as u16;
            e.put(m, rat(a.clone()));
        }
        let quadratic = g.deg() == 2 && p.deg_in(v) == 2;
        if quadratic {
            // 判別式の平方根が、平方根の数で書けなかった
            rest_of = rest_of.mul(&g);
            continue;
        }
        let next: Sys = sys.iter().filter(|(q, r)| !(mine(q) && *r == R::Eq)).cloned().chain([(e, R::Eq)]).collect();
        out.extend(run(&next, coords.to_vec(), live.to_vec(), c)?);
    }
    let f = rest_of;
    if f.deg() < 1 {
        return Ok(out);
    }
    let width = Rat::from_parts(Int::ONE, crate::exact::num::Nat::ONE << 80);
    'roots: for iv in isolate(&f, &budget).map_err(long)? {
        let mut iv = refine(&f, &iv, &width, &budget).map_err(long)?;
        for (g, r) in &signs {
            // 公約数の根は f の根なので、この区間に重なれば、この根そのもの
            let common = gcd(&f, g);
            let near = if common.deg() >= 1 { isolate(&common, &budget).map_err(long)? } else { Vec::new() };
            let zero_here = near.iter().any(|j| refine(&common, j, &width, &budget).is_ok_and(|j| j.lo <= iv.hi && iv.lo <= j.hi));
            let mut sign = 0;
            if !zero_here {
                // 区間の中に g の根が無くなるまで詰める
                let mut fine = width.clone();
                loop {
                    let roots = isolate(g, &budget).map_err(long)?;
                    let clear = roots.iter().all(|j| refine(g, j, &fine, &budget).is_ok_and(|j| j.hi < iv.lo || iv.hi < j.lo));
                    if clear {
                        sign = crate::exact::num::sign(&g.eval(&iv.lo));
                        break;
                    }
                    budget.charge(1000).map_err(long)?;
                    fine = fine.clone() * &fine;
                    iv = refine(&f, &iv, &fine, &budget).map_err(long)?;
                }
            }
            if !r.holds(sign) {
                continue 'roots;
            }
        }
        let x = rat(if iv.is_exact() { iv.lo.clone() } else { (iv.lo.clone() + &iv.hi) / Rat::from(Int::from(2)) });
        if !others.is_empty() && !iv.is_exact() {
            // 根が無理数で、ほかの文字の関係にも出てくる: 根を丸めずに決める道へ（根の全部をまとめて）
            let (eqs, cuts): (Sys, Sys) = sys.iter().cloned().partition(|r| r.1 == R::Eq);
            let act: Vec<usize> = live.iter().copied().filter(|v| sys.iter().any(|r| r.0.uses(*v))).collect();
            return general(&eqs, &cuts, &act, coords, live, c);
        }
        if iv.is_exact() {
            out.extend(at(&x)?);
            continue;
        }
        let coords: Vec<Pol> = coords.iter().map(|q| q.at(v, &x)).collect();
        out.push(if coords.iter().all(|q| q.deg_over(&rest) <= 1) { flat(&coords, &rest, false) } else { Part::new(Kind::Graph, Some(rest.len())) });
    }
    Ok(out)
}

/// 2 次の図形 e = 0 の種類と寸法（座標は `live` の 1 次式）。None は 2 次でない、Some(None) は空
fn quadric(e: &Pol, coords: &[Pol], live: &[usize]) -> Result<Option<Option<Part>>, Why> {
    let Some((mut m, mut b, mut c)) = e.quadratic(live) else { return Ok(None) };
    let (mut pos, mut neg) = signature(&m);
    if neg > pos {
        m.iter_mut().flatten().for_each(|v| *v = v.neg());
        b.iter_mut().for_each(|v| *v = v.neg());
        c = c.neg();
        (pos, neg) = (neg, pos);
    }
    let (d, r) = (live.len(), pos + neg);
    if r == 0 {
        return Ok(None);
    }
    let (base, span) = straight(coords, live);
    let place = |s: &[K]| -> Vec<K> { base.iter().enumerate().map(|(k, u)| span.iter().zip(s).fold(u.clone(), |x, (d, s)| x.add(&d[k].mul(s)))).collect() };
    let free: Vec<Vec<f64>> = kernel(&m, d).iter().map(|k| place(k).iter().zip(&base).map(|(a, b)| a.sub(b).approx()).collect()).collect();
    let dirs = orthonormal(&free);
    let approx = |v: &[K]| v.iter().map(K::approx).collect::<Vec<f64>>();
    let half = div(&int(-1), &int(2));
    let part = |kind| Part { dirs: dirs.clone(), ..Part::new(kind, Some(d - 1)) };
    let Some(s0) = solve(&m, &b.iter().map(|v| v.mul(&half)).collect::<Vec<_>>()) else {
        return Ok(Some(Some(match (r, d) {
            (1, 2) => Part { dirs: Vec::new(), ..part(Kind::Parabola) },
            (1, _) => part(Kind::ParabolicCylinder),
            (2, 3) if neg == 0 => Part { dirs: Vec::new(), ..part(Kind::EllipticParaboloid) },
            (2, 3) => Part { dirs: Vec::new(), ..part(Kind::HyperbolicParaboloid) },
            _ => part(Kind::Quadric),
        })));
    };
    // 中心からの 2 次形式の値 = size
    let size = dot(&s0, &apply(&m, &s0)).sub(&c);
    let mid = place(&s0);
    let center = foot(&approx(&mid), &dirs);
    if neg == 0 && size.sign() < 0 {
        return Ok(Some(None));
    }
    if neg == 0 && size.is_zero() {
        let exact = (d == r).then(|| mid.clone());
        return Ok(Some(Some(Part { at: vec![center], exact: vec![exact], dirs, ..Part::new(Kind::Flat, Some(d - r)) })));
    }
    if r == 1 {
        // 平行な 2 枚
        let Some(k) = (0..d).find(|k| !m[*k][*k].is_zero()) else { return Ok(None) };
        let t = div(&size, &m[k][k]);
        let root = t.as_rational().and_then(|t| QRad::sqrt_rational(&t));
        let step = root.clone().unwrap_or_else(|| near(t.approx().sqrt()));
        let mut both = Part { at: Vec::new(), dirs, count: 2, ..Part::new(Kind::Flat, Some(d - 1)) };
        for s in [step.neg(), step] {
            let mut x = s0.clone();
            x[k] = x[k].add(&s);
            let p = place(&x);
            both.at.push(foot(&approx(&p), &both.dirs));
            both.exact.push((d == 1 && root.is_some()).then_some(p));
        }
        return Ok(Some(Some(both)));
    }
    // 元の座標の長さで測った固有値
    let gram: Mat = span.iter().map(|a| span.iter().map(|b| dot(a, b)).collect()).collect();
    let axes = axes(&gram, &m, &span, size.approx());
    let mut out = Part { center: Some(center), axes, ..part(Kind::Quadric) };
    if neg == 0 {
        let columns = transpose(&m).iter().map(|col| solve(&gram, col)).collect::<Option<Mat>>().ok_or(Why::Shape)?;
        let ratio = transpose(&columns);
        let trace = |m: &Mat| m.iter().enumerate().fold(zero(), |s, (i, r)| s.add(&r[i]));
        let (t, t2) = (trace(&ratio), trace(&product(&ratio, &ratio)));
        let k = int(r as i64);
        let round = t.mul(&t) == t2.mul(&k);
        if round {
            let r2 = div(&size.mul(&k), &t);
            out.radius = Some(r2.approx().sqrt());
            out.radius2 = Some(r2);
        }
        out.kind = match (d == r, round) {
            (true, true) => Kind::Sphere,
            (true, false) => Kind::Ellipsoid,
            (false, true) => Kind::Cylinder,
            (false, false) => Kind::EllipticCylinder,
        };
        return Ok(Some(Some(out)));
    }
    out.kind = match (size.sign(), r, d == r) {
        (0, 2, _) => Kind::Crossing,
        (0, ..) => Kind::Cone,
        (_, 2, true) => Kind::Hyperbola,
        (_, 2, false) => Kind::HyperbolicCylinder,
        // 正が 2 つ・負が 1 つ
        (1, 3, true) => Kind::OneSheet,
        (_, 3, true) => Kind::TwoSheets,
        _ => Kind::Quadric,
    };
    Ok(Some(Some(out)))
}

/// 主軸の向きと半軸（近似値）
fn axes(gram: &Mat, m: &Mat, span: &Mat, size: f64) -> Vec<(Vec<f64>, f64, bool)> {
    let d = gram.len();
    let g: Vec<Vec<f64>> = gram.iter().map(|r| r.iter().map(K::approx).collect()).collect();
    let a: Vec<Vec<f64>> = m.iter().map(|r| r.iter().map(K::approx).collect()).collect();
    // 正規直交の向き（グラム・シュミットを、文字の成分のまま）
    let inner = |x: &[f64], y: &[f64]| (0..d).map(|i| (0..d).map(|j| x[i] * g[i][j] * y[j]).sum::<f64>()).sum::<f64>();
    let mut e: Vec<Vec<f64>> = Vec::new();
    for k in 0..d {
        let mut x: Vec<f64> = (0..d).map(|i| f64::from(u8::from(i == k))).collect();
        for _ in 0..2 {
            for o in &e {
                let c = inner(&x, o);
                x.iter_mut().zip(o).for_each(|(x, o)| *x -= c * o);
            }
        }
        let s = inner(&x, &x).sqrt();
        e.push(x.iter().map(|v| v / s).collect());
    }
    let mut s: Vec<Vec<f64>> = (0..d).map(|p| (0..d).map(|q| (0..d).map(|i| (0..d).map(|j| e[p][i] * a[i][j] * e[q][j]).sum::<f64>()).sum()).collect()).collect();
    // ヤコビ法
    let scale = s.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    for _ in 0..60 {
        let mut off = 0.0f64;
        for p in 0..d {
            for q in p + 1..d {
                if s[p][q].abs() <= 1e-15 * scale {
                    continue;
                }
                off = off.max(s[p][q].abs());
                let h = 0.5 * (2.0 * s[p][q]).atan2(s[p][p] - s[q][q]);
                let (sn, cs) = h.sin_cos();
                for row in s.iter_mut() {
                    (row[p], row[q]) = (cs * row[p] + sn * row[q], cs * row[q] - sn * row[p]);
                }
                for k in 0..d {
                    (s[p][k], s[q][k]) = (cs * s[p][k] + sn * s[q][k], cs * s[q][k] - sn * s[p][k]);
                    (e[p][k], e[q][k]) = (cs * e[p][k] + sn * e[q][k], cs * e[q][k] - sn * e[p][k]);
                }
            }
        }
        if off == 0.0 {
            break;
        }
    }
    (0..d)
        .filter(|k| s[*k][*k].abs() > 1e-12 * scale)
        .map(|k| {
            let dir = (0..span[0].len()).map(|i| (0..d).map(|j| e[k][j] * span[j][i].approx()).sum()).collect();
            (dir, (size / s[k][k]).abs().sqrt(), size * s[k][k] >= 0.0)
        })
        .collect()
}

/// 不等式 1 本だけの領域
fn solid(g: &Pol, r: R, coords: &[Pol], live: &[usize]) -> Result<Option<Part>, Why> {
    if !matches!(r, R::Le | R::Lt) {
        return Ok(None);
    }
    let Some((m, ..)) = g.quadratic(live) else { return Ok(None) };
    let (pos, neg) = signature(&m);
    let dim = Some(live.len());
    if pos + neg == 0 {
        return Ok(Some(Part { open: r == R::Lt, side: Side::Inside, ..Part::new(Kind::Half, dim) }));
    }
    let Some(Some(edge)) = quadric(g, coords, live)? else { return Ok(None) };
    let side = match (pos, neg) {
        (_, 0) => Side::Inside,
        (0, _) => Side::Outside,
        _ => return Ok(Some(Part { open: r == R::Lt, side: Side::Inside, ..Part::new(Kind::Region, dim) })),
    };
    let kind = if edge.kind == Kind::Flat { Kind::Slab } else { edge.kind };
    Ok(Some(Part { kind, dim, side, open: r == R::Lt, ..edge }))
}

/// 名前の付く形でない連立
fn general(eqs: &Sys, cuts: &Sys, act: &[usize], coords: &[Pol], live: &[usize], c: &Ctx) -> Result<Vec<Part>, Why> {
    let w = &c.work;
    let m = act.len();
    let to = |i: usize| act.iter().position(|a| *a == i).unwrap_or(0);
    let small = |s: &Sys| -> Sys { s.iter().map(|(p, r)| (rational(p, c).renumber(m, &to), *r)).collect() };
    let (es, cs) = (small(eqs), small(cuts));
    let rest: Vec<usize> = live.iter().copied().filter(|v| !act.contains(v)).collect();
    let on = |x: &[f64]| act.iter().zip(x).fold(coords.to_vec(), |q, (v, x)| q.iter().map(|q| q.at(*v, &near(*x))).collect());
    if !es.is_empty() {
        let ps: Vec<Pol> = es.iter().map(|e| e.0.clone()).collect();
        match ideal::ring(&ps, w)? {
            Ring::Nothing => return Ok(Vec::new()),
            Ring::Finite(q) => {
                let count = q.count(&cs, w)?;
                if count == 0 {
                    return Ok(Vec::new());
                }
                let found: Vec<Vec<f64>> = if (2..=3).contains(&m) { ideal::points(&ps, w).unwrap_or_default().into_iter().filter(|p| ideal::nearly(&cs, p)).collect() } else { Vec::new() };
                if found.len() == count && coords.iter().all(|p| p.deg_over(&rest) <= 1) {
                    return Ok(found.iter().map(|x| flat(&on(x), &rest, false)).collect());
                }
                // 数だけが分かる
                return Ok(vec![Part { count, ..Part::new(if rest.is_empty() { Kind::Flat } else { Kind::Graph }, Some(rest.len())) }]);
            }
            Ring::Infinite => {}
        }
    }
    let all: Sys = es.iter().chain(&cs).cloned().collect();
    let Exists::Yes(sample) = ideal::exists(&all, w).map_err(|_| Why::Long)? else { return Ok(Vec::new()) };
    // 見つけた点で勾配が 1 次独立で、不等式に余裕があれば、その近くの次元が決まる
    let dim = sample.as_ref().and_then(|x| {
        let rows: Vec<Vec<f64>> = es.iter().map(|(p, _)| (0..m).map(|i| p.diff(i).approx(x)).collect()).collect();
        let size = rows.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
        let scaled: Vec<Vec<f64>> = rows.iter().map(|r| r.iter().map(|v| v / size.max(1e-300)).collect()).collect();
        let inside = cs.iter().all(|(p, _)| p.approx(x) < -1e-6 * p.size(x));
        (inside && independent(&scaled) == es.len()).then(|| live.len() - es.len())
    });
    let kind = if es.is_empty() { Kind::Region } else { Kind::Algebraic };
    let dim = if es.is_empty() && cs.iter().all(|r| r.1 != R::Le) { Some(live.len()) } else { dim };
    let at: Vec<Vec<f64>> = sample.map(|x| on(&x)).map(|q| q.iter().map(|q| q.at_zero(&rest)).collect()).into_iter().collect();
    Ok(vec![Part { exact: vec![None; at.len()], at, cut: !cs.is_empty() && !es.is_empty(), ..Part::new(kind, dim) }])
}

/// 1 次独立な行の数（近似）
fn independent(rows: &[Vec<f64>]) -> usize {
    let mut kept: Vec<Vec<f64>> = Vec::new();
    for r in rows {
        let mut v = r.clone();
        for o in &kept {
            let k: f64 = v.iter().zip(o).map(|(a, b)| a * b).sum();
            v.iter_mut().zip(o).for_each(|(a, b)| *a -= k * b);
        }
        let s = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        if s > 1e-6 {
            kept.push(v.iter().map(|x| x / s).collect());
        }
    }
    kept.len()
}

impl Pol {
    /// 残りの文字に 0 を入れた値の近似
    fn at_zero(&self, rest: &[usize]) -> f64 {
        rest.iter().fold(self.clone(), |p, v| p.at(*v, &zero())).as_constant().map_or(f64::NAN, |c| c.approx())
    }
}
