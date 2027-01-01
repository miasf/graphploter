//! 原点で 0 になる多項式（と、その高い次数の残り）の、原点のすぐ近くでの符号。
//!
//! $P=Q+O(r^{K+1})$ が「近くで $P\ge0$ か」「負になる曲線があるか」を、有理数の計算だけで決める（[`lowest`]）:
//!
//! 1. **2 次の項で決まる向きを消す**（分裂の補題）: $P=\sum d_i\xi_i^2+\cdots$（$d_i>0$）なら、$\partial P/\partial\xi=0$ の解 $\xi(u)$ を
//!    べき級数で求めて $g(u)=P(\xi(u),u)$ とすると、$P\ge g(u)$（等号は $\xi=\xi(u)$ だけ）。だから $P$ の符号は、文字の少ない $g$ で決まる。
//!    $d_i<0$ があれば、その直線の上で負
//! 2. **1 文字**: 0 でない最初の項の次数の偶奇と係数の符号
//! 3. **2 文字**: ニュートン多角形の辺ごとに、曲線 $y=cx^{q/p}$ の上のいちばん低い項の係数 $\varphi(c)$ の符号を全部の $c$ で見る。
//!    $\varphi$ が 0 に触れる $c_0$ があれば、$y=x^{q/p}(c_0+y_1)$ と置きかえてくり返す（ピュイズー展開）
//! 4. **3 文字以上**: 負になる曲線 $x_i=c_it^{p_i}$ を探す。0 以上の側は、各文字のべき $x_i^{a_i}$ が残りの項を上回るとき
//!    （相加・相乗平均の不等式）だけ言う
//!
//! 負になる曲線は、もとの $P$ に入れ直して最初の項の係数が負であることを確かめてから返す。決まらないときは [`Low::Unknown`]

use fieldnum::trees::CollectTree as _;
use crate::exact::mpoly::MPoly;
use crate::exact::num::{self, Int, Rat};
use crate::exact::poly::{self, Poly};
use crate::exact::roots;
use crate::exact::Budget;

/// 曲線 $x_i=c_i(t)$（$t\to0^+$。どれも $c_i(0)=0$）
pub type Curve = Vec<Poly>;

/// 近くで負になるか
#[derive(Debug, Clone, PartialEq)]
pub enum Low {
    /// この曲線の上で負
    Below(Curve),
    /// 近くで 0 以上。`strict` なら原点のほかで正
    Above { strict: bool },
    /// 決まらない（わけ）
    Unknown(String),
}

/// 多項式と、分からない残り（`None` なら残り無し。`Some(k)` なら $O(r^{k+1})$）
#[derive(Debug, Clone)]
pub struct Germ {
    pub p: MPoly,
    pub known: Option<u32>,
}

/// 分裂の補題で、残り無しの多項式を何次まで計算するか
const REDUCED: u32 = 16;
/// 置きかえのくり返しの深さ
const DEEP: usize = 10;

pub fn total(e: &[u32]) -> u32 {
    e.iter().sum()
}

pub fn small(n: i64) -> Rat {
    Rat::from(Int::from(n))
}

/// いちばん低い次数と、その同次の部分
pub fn low_part(p: &MPoly) -> Option<(u32, MPoly)> {
    let d = p.t.keys().map(|e| total(e)).min()?;
    Some((d, part(p, d)))
}

/// 次数 `d` の同次の部分
pub fn part(p: &MPoly, d: u32) -> MPoly {
    MPoly { n: p.n, t: p.t.iter().filter(|(e, _)| total(e) == d).map(|(e, c)| (e.clone(), c.clone())).collect_tree().into() }
}

fn cut(mut p: MPoly, k: Option<u32>) -> MPoly {
    if let Some(k) = k {
        p.t.retain(|e, _| total(e) <= k);
    }
    p
}

/// $x_i=v_i$ を入れる（`k` 次より上は捨てる）
fn put(p: &MPoly, v: &[MPoly], k: Option<u32>) -> Option<MPoly> {
    let m = v.first()?.n;
    let mut powers: Vec<Vec<MPoly>> = vec![vec![MPoly::one(m)]; v.len()];
    for (i, x) in v.iter().enumerate() {
        for _ in 0..p.deg_in(i) {
            let next = cut(powers[i].last()?.mul(x).ok()?, k);
            powers[i].push(next);
        }
    }
    let mut out = MPoly::zero(m);
    for (e, c) in &p.t {
        let mut term = MPoly::constant(m, c.clone());
        for (i, a) in e.iter().enumerate() {
            term = cut(term.mul(&powers[i][*a as usize]).ok()?, k);
            if term.is_zero() {
                break;
            }
        }
        out = out.add(&term).ok()?;
    }
    Some(out)
}

/// 曲線の上の多項式
pub fn along(p: &MPoly, curve: &Curve) -> Option<Poly> {
    let mut out = Poly::zero();
    for (e, c) in &p.t {
        let mut term = Poly::constant(c.clone());
        for (x, a) in curve.iter().zip(e) {
            if *a > 0 {
                if term.deg().max(0) as u64 + x.deg().max(0) as u64 * u64::from(*a) > 4000 {
                    return None;
                }
                term = term.mul(&x.pow(*a));
            }
        }
        out = out.add(&term);
    }
    Some(out)
}

/// 0 でない最初の項の次数と係数
pub fn first(p: &Poly) -> Option<(u32, Rat)> {
    p.0.iter().enumerate().find(|(_, c)| !c.is_zero()).map(|(k, c)| (k as u32, c.clone()))
}

/// 曲線の上の値の、最初の項。残りの項のほうが先に来るかもしれなければ None
pub fn leading(g: &Germ, curve: &Curve) -> Option<(u32, Rat)> {
    let (k, c) = first(&along(&g.p, curve)?)?;
    let slowest = curve.iter().filter_map(first).map(|f| f.0).min()?;
    g.known.is_none_or(|known| (known + 1) * slowest > k).then_some((k, c))
}

fn monomial(c: Rat, k: u32) -> Poly {
    let mut v = vec![Rat::ZERO; k as usize];
    v.push(c);
    Poly::new(v)
}

/// 近くで負になるかを決める。負になる曲線は確かめてから返す
pub fn lowest(g: &Germ, budget: &Budget) -> Low {
    match decide(g, budget, 0) {
        Low::Below(c) => match leading(g, &c) {
            Some((_, v)) if num::sign(&v) < 0 => Low::Below(c),
            _ => Low::Unknown("見つけた曲線の上の符号を確かめられませんでした".into()),
        },
        l => l,
    }
}

fn decide(g: &Germ, budget: &Budget, depth: usize) -> Low {
    let n = g.p.n;
    let Some((d, form)) = low_part(&g.p) else {
        return match g.known {
            None => Low::Above { strict: false },
            Some(k) => Low::Unknown(format!("{k} 次までの項がすべて 0 です")),
        };
    };
    if crate::exact::exhausted() || budget.charge(g.p.len() as u64).is_err() || depth > DEEP {
        return Low::Unknown("計算が大きくなりすぎました".into());
    }
    if n == 1 {
        let c = &form.t[&vec![d]];
        let s = num::sign(c);
        return match (d % 2, s > 0) {
            (0, true) => Low::Above { strict: true },
            (0, false) => Low::Below(vec![Poly::x()]),
            (_, up) => Low::Below(vec![monomial(small(if up { -1 } else { 1 }), 1)]),
        };
    }
    // 残りの無い多項式が 2 乗の定数倍なら、0 になる所があるかだけを見る
    if g.known.is_none() {
        if let Some((c, root)) = square_root(&g.p) {
            if num::sign(&c) > 0 {
                let q = Germ { p: root, known: None };
                let strict = [q.clone(), Germ { p: q.p.neg(), known: None }].iter().any(|q| decide(q, budget, depth + 1) == Low::Above { strict: true });
                return Low::Above { strict };
            }
        }
    }
    if d == 2 {
        if let Some(l) = split(g, &form, budget, depth) {
            return l;
        }
    }
    if d % 2 == 1 {
        // 奇数次の形は、どこかの向きとその逆で符号が違う
        return match directions(n, 3).into_iter().find(|v| !value(&form, v).is_zero()) {
            Some(v) => {
                let s = -num::sign(&value(&form, &v));
                Low::Below(v.iter().map(|c| monomial(small(*c * i64::from(s)), 1)).collect())
            }
            None => Low::Unknown("最初の項の符号を決める向きが見つかりません".into()),
        };
    }
    if n == 2 { plane(g, budget, depth) } else { space(g, budget) }
}

fn value(p: &MPoly, v: &[i64]) -> Rat {
    p.t.iter().fold(Rat::ZERO, |acc, (e, c)| acc + e.iter().zip(v).fold(c.clone(), |a, (k, x)| a * small(*x).pow(*k as isize)))
}

/// 成分が $-m$ から $m$ の整数の向き（簡単なものから。文字が多いときは、0 でない成分が 2 つまで）
pub fn directions(n: usize, m: i64) -> Vec<Vec<i64>> {
    let mut out: Vec<Vec<i64>> = Vec::new();
    let span = (2 * m + 1) as usize;
    if n <= 3 {
        for k in 0..span.pow(n as u32) {
            out.push((0..n).map(|i| (k / span.pow(i as u32) % span) as i64 - m).collect());
        }
    } else {
        for i in 0..n {
            for j in i..n {
                for a in -m..=m {
                    for b in if i == j { 0..=0 } else { -m..=m } {
                        let mut v = vec![0; n];
                        v[j] = b;
                        v[i] = a;
                        out.push(v);
                    }
                }
            }
        }
    }
    out.retain(|v| v.iter().any(|c| *c != 0));
    out.sort_by_key(|v| (v.iter().map(|c| c.abs()).sum::<i64>(), v.iter().filter(|c| **c < 0).count(), v.iter().map(|c| -c).collect::<Vec<_>>()));
    out.dedup();
    out
}

/// 2 次の項を、文字の 1 次の置きかえで 2 乗の和にする: 新しい文字ごとの係数と、もとの文字を新しい文字で書いた行列
fn diagonal(form: &MPoly) -> Option<(Vec<Rat>, Vec<Vec<Rat>>)> {
    let n = form.n;
    let coef = |i: usize, j: usize| {
        let mut e = vec![0; n];
        e[i] += 1;
        e[j] += 1;
        let c = form.t.get(&e).cloned().unwrap_or(Rat::ZERO);
        if i == j { c } else { c / small(2) }
    };
    let mut a: Vec<Vec<Rat>> = (0..n).map(|i| (0..n).map(|j| coef(i, j)).collect()).collect();
    // x = B y のとき、2 次の項は yᵀ (Bᵀ A B) y
    let mut b: Vec<Vec<Rat>> = (0..n).map(|i| (0..n).map(|j| if i == j { Rat::ONE } else { Rat::ZERO }).collect()).collect();
    // 列 j に列 k の c 倍を足す（行も同じに）
    let mix = |a: &mut Vec<Vec<Rat>>, b: &mut Vec<Vec<Rat>>, j: usize, k: usize, c: &Rat| {
        for r in a.iter_mut().chain(b.iter_mut()) {
            let add = r[k].clone() * c;
            r[j] += add;
        }
        for i in 0..n {
            let add = a[k][i].clone() * c;
            a[j][i] += add;
        }
    };
    let mut done = vec![false; n];
    for _ in 0..n {
        let free: Vec<usize> = (0..n).filter(|i| !done[*i]).collect();
        // 後ろの文字を先に消す（残る文字が x になり、曲線を y = 2x² の形で言える）
        let k = match free.iter().rev().find(|k| !a[**k][**k].is_zero()) {
            Some(k) => *k,
            None => {
                let Some((j, k)) = free.iter().flat_map(|j| free.iter().map(move |k| (*j, *k))).find(|(j, k)| !a[*j][*k].is_zero()) else { break };
                mix(&mut a, &mut b, j, k, &Rat::ONE);
                j
            }
        };
        for j in free.into_iter().filter(|j| *j != k) {
            let c = -(a[k][j].clone() / a[k][k].clone());
            if !c.is_zero() {
                mix(&mut a, &mut b, j, k, &c);
            }
        }
        done[k] = true;
    }
    Some(((0..n).map(|i| a[i][i].clone()).collect(), b))
}

fn combination(row: &[Rat], v: &[MPoly]) -> Option<MPoly> {
    row.iter().zip(v).filter(|(c, _)| !c.is_zero()).try_fold(MPoly::zero(v.first()?.n), |acc, (c, x)| acc.add(&x.scale(c)).ok())
}

/// 分裂の補題
fn split(g: &Germ, form: &MPoly, budget: &Budget, depth: usize) -> Option<Low> {
    let n = g.p.n;
    let (d, b) = diagonal(form)?;
    let back = |v: &[Poly]| -> Curve { b.iter().map(|row| row.iter().zip(v).fold(Poly::zero(), |acc, (c, x)| acc.add(&x.scale(c)))).collect() };
    if let Some(k) = d.iter().position(|c| num::sign(c) < 0) {
        let v: Vec<Poly> = (0..n).map(|i| if i == k { Poly::x() } else { Poly::zero() }).collect();
        return Some(Low::Below(back(&v)));
    }
    let (sure, rest): (Vec<usize>, Vec<usize>) = (0..n).partition(|i| !d[*i].is_zero());
    if rest.is_empty() {
        return Some(Low::Above { strict: true });
    }
    let every: Vec<MPoly> = (0..n).map(|i| MPoly::var(n, i)).collect();
    let turned: Vec<MPoly> = b.iter().map(|row| combination(row, &every)).collect::<Option<_>>()?;
    let p = put(&g.p, &turned, g.known)?;
    let slopes: Vec<MPoly> = sure.iter().map(|i| partial(&p, *i)).collect();
    // ξ(u) を、次数を上げながら
    let m = rest.len();
    let order = g.known.unwrap_or(REDUCED);
    let mut at: Vec<MPoly> = vec![MPoly::zero(m); n];
    for (j, i) in rest.iter().enumerate() {
        at[*i] = MPoly::var(m, j);
    }
    for _ in 0..order {
        if crate::exact::exhausted() || budget.charge(p.len() as u64 * 8).is_err() {
            return Some(Low::Unknown("計算が大きくなりすぎました".into()));
        }
        let before = at.clone();
        for (i, s) in sure.iter().zip(&slopes) {
            let step = put(s, &before, Some(order.saturating_sub(1).max(1)))?.scale(&(Rat::ONE / (small(2) * d[*i].clone())));
            at[*i] = before[*i].sub(&step).ok()?;
        }
        if at == before {
            break;
        }
    }
    let reduced = put(&p, &at, Some(order))?;
    let full = g.known.is_none().then(|| put(&p, &at, None)).flatten();
    // 残りの無い式で、ξ(u) の上でちょうど 0
    if full.as_ref().is_some_and(MPoly::is_zero) {
        return Some(Low::Above { strict: false });
    }
    let stationary = g.known.is_none() && slopes.iter().all(|s| put(s, &at, None).is_some_and(|v| v.is_zero()));
    let h = match (stationary, full) {
        (true, Some(p)) => Germ { p, known: None },
        _ => Germ { p: reduced, known: Some(order) },
    };
    match decide(&h, budget, depth + 1) {
        Low::Below(c) => {
            // ξ(u) の低い項だけで足りるなら、短い曲線にする
            let long: Vec<Poly> = at.iter().map(|x| along(x, &c)).collect::<Option<_>>()?;
            let short = (1..=order as usize).map(|k| back(&long.iter().map(|q| Poly::new(q.0.iter().take(k + 1).cloned().collect())).collect::<Vec<_>>()));
            Some(Low::Below(short.into_iter().find(|v| leading(g, v).is_some_and(|(_, c)| num::sign(&c) < 0)).unwrap_or_else(|| back(&long))))
        }
        Low::Unknown(_) if n == 2 && g.known.is_none() => None,
        l => Some(l),
    }
}

pub fn partial(p: &MPoly, i: usize) -> MPoly {
    let mut out = MPoly::zero(p.n);
    for (e, c) in &p.t {
        if e[i] > 0 {
            let mut f = e.clone();
            f[i] -= 1;
            out.t.insert(f, c.clone() * small(i64::from(e[i])));
        }
    }
    out
}

/// $p=c\,q^2$ なら $(c,q)$（$q$ のいちばん大きい項の係数は 1）
fn square_root(p: &MPoly) -> Option<(Rat, MPoly)> {
    let (top, lead) = p.t.iter().next_back()?;
    if top.iter().any(|a| a % 2 == 1) {
        return None;
    }
    let r = p.scale(&(Rat::ONE / lead.clone()));
    let head: Vec<u32> = top.iter().map(|a| a / 2).collect();
    let mut q = MPoly::zero(p.n);
    q.t.insert(head.clone(), Rat::ONE);
    // 辞書式の順で上から: 残り r − q² のいちばん大きい項を 2·(頭) で割る
    for _ in 0..200 {
        let rest = r.sub(&q.mul(&q).ok()?).ok()?;
        let Some((e, c)) = rest.t.iter().next_back() else { return Some((lead.clone(), q)) };
        let next: Vec<u32> = e.iter().zip(&head).map(|(a, h)| a.checked_sub(*h)).collect::<Option<_>>()?;
        if next >= head || q.t.contains_key(&next) {
            return None;
        }
        q.t.insert(next, c.clone() / small(2));
    }
    None
}

// ---------------------------------------------------------------- 2 文字

/// $s>0$ の側の多項式と、分からない項の下の端（指数の組。それより上の項は分からない）
struct Half {
    p: MPoly,
    open: Vec<(u64, u64)>,
}

fn plane(g: &Germ, budget: &Budget, depth: usize) -> Low {
    let open = |k: u32| (0..=u64::from(k) + 1).map(|i| (i, u64::from(k) + 1 - i)).collect::<Vec<_>>();
    let mut strict = true;
    let mut unsure = None;
    for side in [1i64, -1] {
        let p = if side == 1 { g.p.clone() } else { g.p.flip(0) };
        match half(&Half { p, open: g.known.map_or(Vec::new(), open) }, budget, depth) {
            Low::Below(c) => return Low::Below(vec![c[0].scale(&small(side)), c[1].clone()]),
            Low::Above { strict: s } => strict &= s,
            Low::Unknown(w) => unsure = Some(w),
        }
    }
    // x = 0 の直線の上
    let axis: Vec<(u32, Rat)> = g.p.t.iter().filter(|(e, _)| e[0] == 0).map(|(e, c)| (e[1], c.clone())).collect();
    match axis.first() {
        Some((k, c)) => {
            let s = num::sign(c);
            if k % 2 == 1 || s < 0 {
                return Low::Below(vec![Poly::zero(), monomial(small(if k % 2 == 1 { -i64::from(s) } else { 1 }), 1)]);
            }
        }
        None if g.known.is_some() => return Low::Unknown(unsure.unwrap_or_else(|| "計算した次数までの項では、直線 x = 0 の上で決まりません".into())),
        None => strict = false,
    }
    match unsure {
        Some(w) => Low::Unknown(w),
        None => Low::Above { strict },
    }
}

const TOO_HIGH: &str = "計算した次数までの項では決まりません";

fn half(h: &Half, budget: &Budget, depth: usize) -> Low {
    if depth > DEEP || crate::exact::exhausted() || budget.charge(h.p.len() as u64).is_err() {
        return Low::Unknown("計算が大きくなりすぎました".into());
    }
    let mut points: Vec<(u64, u64, Rat)> = h.p.t.iter().map(|(e, c)| (u64::from(e[0]), u64::from(e[1]), c.clone())).collect();
    let Some(m) = points.iter().map(|p| p.0).min() else {
        return if h.open.is_empty() { Low::Above { strict: false } } else { Low::Unknown(TOO_HIGH.into()) };
    };
    if h.open.iter().any(|o| o.0 < m) {
        // s = 0 に近い側を、分からない項が決めるかもしれない
        return Low::Unknown(TOO_HIGH.into());
    }
    points.iter_mut().for_each(|p| p.0 -= m);
    let open: Vec<(u64, u64)> = h.open.iter().map(|o| (o.0 - m, o.1)).collect();
    // s のべきで割った後、s = 0 で残るいちばん低い y のべき
    let (k, c) = points.iter().filter(|p| p.0 == 0).map(|p| (p.1, p.2.clone())).min_by_key(|p| p.0).expect("s の最低次のべき");
    if open.iter().any(|o| o.0 == 0 && o.1 <= k) {
        return Low::Unknown(TOO_HIGH.into());
    }
    let positive = num::sign(&c) > 0;
    if k == 0 {
        return if positive { Low::Above { strict: true } } else { Low::Below(vec![Poly::x(), Poly::zero()]) };
    }
    if k % 2 == 1 || !positive {
        // y のほうがずっと大きい曲線の上では、c y^k の符号
        let y = if k % 2 == 1 && positive { -1 } else { 1 };
        return match u32::try_from(k + 1) {
            Ok(q) if q < 200 => Low::Below(vec![monomial(Rat::ONE, q), monomial(small(y), 1)]),
            _ => Low::Unknown(TOO_HIGH.into()),
        };
    }
    let mut strict = true;
    let mut from = (0u64, k);
    let mut unsure: Option<String> = None;
    loop {
        // いちばん急な辺: 傾き (i − i0)/(j0 − j) が最小
        let next = points.iter().filter(|p| p.1 < from.1).min_by(|a, b| ((a.0 - from.0) * (from.1 - b.1)).cmp(&((b.0 - from.0) * (from.1 - a.1))).then(a.1.cmp(&b.1)));
        let Some(next) = next.map(|p| (p.0, p.1)) else { break };
        let (di, dj) = (next.0 - from.0, from.1 - next.1);
        let d = gcd(di, dj);
        // y = c s^{q/p}、重み p i + q j = w が辺の上
        let (q, p) = (di / d, dj / d);
        let w = p * from.0 + q * from.1;
        if open.iter().any(|o| p * o.0 + q * o.1 <= w) {
            return Low::Unknown(unsure.unwrap_or_else(|| TOO_HIGH.into()));
        }
        let mut phi = vec![Rat::ZERO; (from.1 - next.1) as usize + 1];
        for (i, j, c) in points.iter().filter(|(i, j, _)| p * i + q * j == w) {
            let _ = i;
            phi[(j - next.1) as usize] = c.clone();
        }
        let even = next.1 % 2 == 0;
        let phi = Poly::new(phi);
        let (Ok(p32), Ok(q32)) = (u32::try_from(p), u32::try_from(q)) else { return Low::Unknown(TOO_HIGH.into()) };
        // 値の符号は φ(c)·c^{next.1}
        let sign_at = |c: &Rat| num::sign(&phi.eval(c)) * if even { 1 } else { num::sign(c) };
        let curve = |c: Rat| Low::Below(vec![monomial(Rat::ONE, p32), monomial(c, q32)]);
        // y の奇数乗が残る端では、c = 0 をまたいで符号が変わる
        if !even {
            let tiny = (0..200u32).flat_map(|k| [1, -1].map(|s| small(s) / small(2).pow(k as isize))).find(|c| sign_at(c) < 0);
            return tiny.map_or_else(|| Low::Unknown(TOO_HIGH.into()), curve);
        }
        let Ok(found) = roots::isolate(&phi, budget) else { return Low::Unknown("時間内に根を分けられませんでした".into()) };
        for c in between(&found) {
            if sign_at(&c) < 0 {
                return curve(c);
            }
        }
        if !found.is_empty() {
            let exact = poly::rational_roots(&phi, budget).unwrap_or_default();
            if exact.len() < found.len() {
                unsure = Some("最初の項が 0 に触れる向きの係数が無理数なので、その先を調べられません".into());
            }
            for c0 in exact.iter().filter(|c| !c.is_zero()) {
                match nearer(&points, &open, (p, q, w), c0) {
                    None => unsure = Some("計算が大きくなりすぎました".into()),
                    Some(next) => match half(&next, budget, depth + 1) {
                        Low::Below(c) => {
                            let (s, y1) = (&c[0], &c[1]);
                            return Low::Below(vec![s.pow(p32), s.pow(q32).mul(&y1.add(&Poly::constant(c0.clone())))]);
                        }
                        Low::Above { strict: s } => strict &= s,
                        Low::Unknown(w) => unsure = Some(w),
                    },
                }
            }
        }
        from = next;
        if from.1 == 0 {
            break;
        }
    }
    if from.1 > 0 {
        // y で割り切れる: y = 0 の上で 0。y の側の符号は、いちばん低い y のべき
        let c = points.iter().find(|p| (p.0, p.1) == from).map(|p| num::sign(&p.2)).unwrap_or(0);
        if from.1 % 2 == 1 || c < 0 {
            let steep = points.iter().map(|p| p.0).max().unwrap_or(0) + 1;
            let Ok(q) = u32::try_from(steep) else { return Low::Unknown(TOO_HIGH.into()) };
            if open.iter().any(|o| o.0 + steep * o.1 <= from.0 + steep * from.1) {
                return Low::Unknown(TOO_HIGH.into());
            }
            return Low::Below(vec![Poly::x(), monomial(small(if from.1 % 2 == 1 && c > 0 { -1 } else { 1 }), q)]);
        }
        if !open.is_empty() {
            return Low::Unknown(unsure.unwrap_or_else(|| TOO_HIGH.into()));
        }
        strict = false;
    }
    match unsure {
        Some(w) => Low::Unknown(w),
        None => Low::Above { strict },
    }
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a.max(1) } else { gcd(b, a % b) }
}

/// 根の間と外の、簡単な有理数（0 は除く。0 も境目に数える）
fn between(found: &[roots::Interval]) -> Vec<Rat> {
    let mut walls: Vec<(Rat, Rat)> = found.iter().map(|r| (r.lo.clone(), r.hi.clone())).collect();
    if !walls.iter().any(|(l, h)| *l <= Rat::ZERO && *h >= Rat::ZERO) {
        walls.push((Rat::ZERO, Rat::ZERO));
    }
    walls.sort();
    let mut out = vec![simple(walls[0].0.clone() - small(2), walls[0].0.clone())];
    for w in walls.windows(2) {
        out.push(if w[0].1 < w[1].0 { simple(w[0].1.clone(), w[1].0.clone()) } else { w[0].1.clone() });
    }
    let last = walls[walls.len() - 1].1.clone();
    out.push(simple(last.clone(), last + small(2)));
    // 0 をまたぐ区間の中の 0
    out.retain(|c| !c.is_zero());
    out
}

/// 開区間 (a, b) の中の、分母の小さい有理数
fn simple(a: Rat, b: Rat) -> Rat {
    for d in 1..=64 {
        let step = small(d);
        let k = (a.clone() * step.clone()).floor() + Int::ONE;
        let v = Rat::from(k) / step;
        if v > a && v < b && !v.is_zero() {
            return v;
        }
    }
    (a + b) / small(2)
}

/// $s=s_1^p,\ y=s_1^q(c_0+y_1)$ と置いて、$s_1^w$ で割る
fn nearer(points: &[(u64, u64, Rat)], open: &[(u64, u64)], (p, q, w): (u64, u64, u64), c0: &Rat) -> Option<Half> {
    let mut out = MPoly::zero(2);
    for (i, j, c) in points {
        let s = u32::try_from(p * i + q * j - w).ok()?;
        // (c0 + y1)^j
        let mut binom = c.clone() * c0.clone().pow(isize::try_from(*j).ok()?);
        for k in 0..=*j {
            let key = vec![s, u32::try_from(k).ok()?];
            let v = out.t.entry(key).or_insert(Rat::ZERO);
            *v += binom.clone();
            binom = binom * small((*j - k) as i64) / small(k as i64 + 1) / c0.clone();
        }
    }
    out.t.retain(|_, c| !c.is_zero());
    Some(Half { p: out, open: open.iter().map(|o| (p * o.0 + q * o.1 - w, 0)).collect() })
}

// ---------------------------------------------------------------- 3 文字以上

fn space(g: &Germ, budget: &Budget) -> Low {
    let n = g.p.n;
    // 各文字だけの、いちばん低いべき
    let pure: Vec<Option<(u32, Rat)>> = (0..n)
        .map(|i| g.p.t.iter().filter(|(e, _)| e.iter().enumerate().all(|(j, a)| (j == i) == (*a > 0))).map(|(e, c)| (e[i], c.clone())).min_by_key(|p| p.0))
        .collect();
    for (i, f) in pure.iter().enumerate() {
        if let Some((k, c)) = f {
            if k % 2 == 1 || num::sign(c) < 0 {
                let s = if k % 2 == 1 && num::sign(c) > 0 { -1 } else { 1 };
                let curve: Curve = (0..n).map(|j| if i == j { monomial(small(s), 1) } else { Poly::zero() }).collect();
                if leading(g, &curve).is_some() {
                    return Low::Below(curve);
                }
            }
        }
    }
    if g.known.is_none() && g.p.t.iter().all(|(e, c)| num::sign(c) > 0 && e.iter().all(|a| a % 2 == 0)) {
        return Low::Above { strict: pure.iter().all(Option::is_some) };
    }
    if let Some(powers) = pure.iter().cloned().collect::<Option<Vec<_>>>() {
        // |x^β| ≤ Σ (β_i/a_i) x_i^{a_i}（Σ β_i/a_i = 1）。1 より大きければ、近くでいくらでも小さい
        let mut left: Vec<Rat> = powers.iter().map(|p| p.1.clone()).collect();
        let mut fits = g.known.is_none_or(|k| powers.iter().all(|p| p.0 <= k));
        for (e, c) in &g.p.t {
            let weight = e.iter().zip(&powers).fold(Rat::ZERO, |a, (b, p)| a + small(i64::from(*b)) / small(i64::from(p.0)));
            if e.iter().filter(|a| **a > 0).count() < 2 || weight > Rat::ONE || num::sign(c) > 0 && e.iter().all(|a| a % 2 == 0) {
                continue;
            }
            if weight < Rat::ONE {
                fits = false;
                break;
            }
            let size = if num::sign(c) < 0 { -c.clone() } else { c.clone() };
            for (i, b) in e.iter().enumerate() {
                left[i] -= size.clone() * small(i64::from(*b)) / small(i64::from(powers[i].0));
            }
        }
        if fits && left.iter().all(|c| num::sign(c) > 0) {
            return Low::Above { strict: true };
        }
    }
    // 負になる曲線 x_i = c_i t^{p_i} を探す
    let shapes: Vec<Vec<u32>> = if n <= 4 { (0..3usize.pow(n as u32)).map(|k| (0..n).map(|i| (k / 3usize.pow(i as u32) % 3) as u32 + 1).collect()).collect() } else { vec![vec![1; n]] };
    let mut shapes: Vec<Vec<u32>> = shapes.into_iter().filter(|s| s.contains(&1)).collect();
    shapes.sort_by_key(|s: &Vec<u32>| s.iter().sum::<u32>());
    let to = if n <= 3 { 3 } else { 2 };
    for v in directions(n, to) {
        for shape in &shapes {
            if crate::exact::exhausted() || budget.charge(g.p.len() as u64).is_err() {
                return Low::Unknown("時間内に決まりませんでした".into());
            }
            let mut sums: std::collections::BTreeMap<u32, Rat> = Default::default();
            for (e, c) in &g.p.t {
                let w = e.iter().zip(shape).map(|(a, p)| a * p).sum();
                let term = e.iter().zip(&v).fold(c.clone(), |acc, (a, x)| acc * small(*x).pow(*a as isize));
                *sums.entry(w).or_insert(Rat::ZERO) += term;
            }
            if sums.into_iter().find(|(_, c)| !c.is_zero()).is_some_and(|(_, c)| num::sign(&c) < 0) {
                let curve: Curve = v.iter().zip(shape).map(|(c, p)| monomial(small(*c), *p)).collect();
                if leading(g, &curve).is_some() {
                    return Low::Below(curve);
                }
            }
        }
    }
    Low::Unknown("負になる曲線は見つかりませんでしたが、近くのすべての点で 0 以上とも示せませんでした".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn germ(t: &[(&[u32], i64)], known: Option<u32>) -> Germ {
        let mut p = MPoly::zero(t[0].0.len());
        for (e, c) in t {
            p.t.insert(e.to_vec(), small(*c));
        }
        Germ { p, known }
    }

    fn low(t: &[(&[u32], i64)]) -> Low {
        lowest(&germ(t, None), &Budget::unlimited())
    }

    /// 曲線の上で負になる所は、確かめてから返す
    fn below(t: &[(&[u32], i64)]) -> Curve {
        match low(t) {
            Low::Below(c) => c,
            l => panic!("{t:?}: {l:?}"),
        }
    }

    const STRICT: Low = Low::Above { strict: true };
    const WEAK: Low = Low::Above { strict: false };

    #[test]
    fn two_letters() {
        assert_eq!(low(&[(&[4, 0], 1), (&[0, 4], 1)]), STRICT);
        assert_eq!(low(&[(&[2, 0], 1), (&[0, 4], 1)]), STRICT);
        below(&[(&[2, 0], 1), (&[0, 4], -1)]);
        below(&[(&[2, 0], 1), (&[0, 3], 1)]);
        below(&[(&[3, 0], 1), (&[1, 2], -3)]);
        // (y − x²)(y − 3x²): y = 2x² の上で −x⁴
        let c = below(&[(&[0, 2], 1), (&[2, 1], -4), (&[4, 0], 3)]);
        assert_eq!((c[0].clone(), c[1].clone()), (Poly::x(), monomial(small(2), 2)));
        // (y − x²)(y − 3x²) + 2x⁴ = (y − 2x²)² + x⁴
        assert_eq!(low(&[(&[0, 2], 1), (&[2, 1], -4), (&[4, 0], 5)]), STRICT);
        // (y − x²)²・(y² − 2x²)²・(x² + y⁴)²
        assert_eq!(low(&[(&[0, 2], 1), (&[2, 1], -2), (&[4, 0], 1)]), WEAK);
        assert_eq!(low(&[(&[0, 4], 1), (&[2, 2], -4), (&[4, 0], 4)]), WEAK);
        assert_eq!(low(&[(&[4, 0], 1), (&[2, 4], 2), (&[0, 8], 1)]), STRICT);
        // x²y²・x²y² + x⁶・x⁴ − 3x²y² + y⁴
        assert_eq!(low(&[(&[2, 2], 1)]), WEAK);
        assert_eq!(low(&[(&[2, 2], 1), (&[6, 0], 1)]), WEAK);
        below(&[(&[4, 0], 1), (&[2, 2], -3), (&[0, 4], 1)]);
        assert_eq!(low(&[(&[4, 0], 1), (&[2, 2], -1), (&[0, 4], 1)]), STRICT);
        // (x² − y²)² + x⁵ は負になり、+ x⁶ なら正
        let square: Vec<(&[u32], i64)> = vec![(&[4, 0], 1), (&[2, 2], -2), (&[0, 4], 1)];
        below(&[square.clone(), vec![(&[5, 0][..], 1)]].concat());
        assert_eq!(low(&[square, vec![(&[6, 0][..], 1)]].concat()), STRICT);
        // (y − x²)² − x⁷・(y − x²)² + x⁸
        let bent: Vec<(&[u32], i64)> = vec![(&[0, 2], 1), (&[2, 1], -2), (&[4, 0], 1)];
        below(&[bent.clone(), vec![(&[7, 0][..], -1)]].concat());
        assert_eq!(low(&[bent, vec![(&[8, 0][..], 1)]].concat()), STRICT);
        // y⁴ − x³y²・(y² − x³)² + x⁷ は x<0 で x⁷ が負でも y⁴ + 2|x|³y² + x⁶ が勝つ
        below(&[(&[0, 4], 1), (&[3, 2], -1)]);
        assert_eq!(low(&[(&[0, 4], 1), (&[3, 2], -2), (&[6, 0], 1), (&[7, 0], 1)]), STRICT);
        below(&[(&[0, 4], 1), (&[3, 2], -2), (&[6, 0], 1), (&[7, 0], -1)]);
    }

    #[test]
    fn more_letters() {
        assert_eq!(low(&[(&[2, 0, 0], 1), (&[0, 2, 0], 1), (&[0, 0, 4], 1)]), STRICT);
        below(&[(&[2, 0, 0], 1), (&[0, 2, 0], 1), (&[0, 0, 3], 1)]);
        below(&[(&[2, 0, 0], 1), (&[0, 2, 0], 1), (&[0, 0, 4], -1)]);
        // x² + (y − z²)(y − 3z²)
        below(&[(&[2, 0, 0], 1), (&[0, 2, 0], 1), (&[0, 1, 2], -4), (&[0, 0, 4], 3)]);
        assert_eq!(low(&[(&[4, 0, 0], 1), (&[0, 4, 0], 1), (&[0, 0, 4], 1), (&[1, 1, 2], -1)]), STRICT);
        below(&[(&[4, 0, 0], 1), (&[0, 4, 0], 1), (&[0, 0, 4], 1), (&[1, 1, 2], -4)]);
        assert_eq!(low(&[(&[2, 0, 0], 1), (&[0, 2, 0], 1)]), WEAK);
        // xy + yz + zx
        below(&[(&[1, 1, 0], 1), (&[0, 1, 1], 1), (&[1, 0, 1], 1)]);
    }

    /// 残りの項が決めるかもしれないときは、決めない
    #[test]
    fn unknown_rest() {
        let b = Budget::unlimited();
        assert!(matches!(lowest(&germ(&[(&[2, 0], 1)], Some(5)), &b), Low::Unknown(_)));
        assert_eq!(lowest(&germ(&[(&[2, 0], 1), (&[0, 4], 1)], Some(5)), &b), STRICT);
        assert!(matches!(lowest(&germ(&[(&[2, 0], 1), (&[0, 4], -1)], Some(5)), &b), Low::Below(_)));
        assert!(matches!(lowest(&germ(&[(&[2, 2], 1)], Some(6)), &b), Low::Unknown(_)));
        assert!(matches!(lowest(&germ(&[(&[4, 0], 1), (&[2, 2], -2), (&[0, 4], 1)], Some(4)), &b), Low::Unknown(_)));
    }
}
