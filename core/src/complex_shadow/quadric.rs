//! 2 次以下の正則な関係式 1 本 $F(Z)=Z^\top AZ+b\cdot Z+c=0$（$A$・$b$・$c$ は、共通の複素数の因子を除いて実数）の影。
//!
//! $Z=p+iq$ と置くと、$\operatorname{Re}F=f(p)-q^\top Aq$、$\operatorname{Im}F=(2Ap+b)\cdot q$（$f=F|_{\mathbb R^n}$）。
//! $p$ の上の解は、$g=Ap+\tfrac b2$ に垂直な平面の中の 2 次の図形 $q^\top Aq=f(p)$ なので、解があるのは
//!
//! - $f=0$（$q=0$）、または $f>0$ で $A$ が $g^\perp$ の上に正の値を持つ、または $f<0$ で負の値を持つとき
//! - $b$ が $A$ の像に無ければ（放物線の形）$g\ne0$ で、$g^\perp$ に核の向きを足して動けるので、$A$ の符号だけで決まる
//! - 像にあれば（中心 $p_0$）$f=Q+c'$、$Q=(p-p_0)^\top A(p-p_0)$。正の固有値が 2 つ以上なら $g^\perp$ の上にも必ず正の値があり、
//!   1 つだけなら $Q<0$ のとき。$g=0$（中心）は $g^\perp$ が全部なので別に見る
//! - 虚部への射影は、$p\leftrightarrow q$・$c'\to-c'$ の同じ形
//!
//! 虚部の大きさの条件 $\lVert q\rVert^2\le e$ は、$g^\perp$ の上の $\lVert q\rVert^2$ の最小値 $f/\lambda_{\max}$ との比べ合い。
//! 固有値を式にせず、$eA-fI$ を $g^\perp$ に制限した形の符号（$n\le3$ なら多項式）で書く

use super::pol::*;
use super::project::{project, Rel, Sys, Why, R};

/// $F$ の係数（実数にそろえたもの）
struct Form {
    a: Mat,
    b: Vec<K>,
    /// $f(p)=F(p)$（変数は 0..n）
    f: Pol,
}

/// 2 本の等式 $U=V=0$ が、2 次以下の実数の係数の正則な式（かその共役）1 本 $U+i\lambda V=0$ と同じか。
/// 等式は、順番も実数倍も自由に書いてある（$\operatorname{Im}$ の式を 2 で割った形など）ので、λ はコーシー・リーマンの式から決める
fn read(u: &Pol, v: &Pol, n: usize) -> Option<Form> {
    let ratio = |a: &Pol, b: &Pol| b.t.iter().next().and_then(|(e, k)| Some(div(a.t.get(e)?, k)));
    let by = (0..n).find_map(|j| ratio(&u.diff(j), &v.diff(n + j)).or_else(|| ratio(&u.diff(n + j).neg(), &v.diff(j))))?;
    let v = v.scale(&by);
    if !(0..n).all(|j| u.diff(j) == v.diff(n + j) && u.diff(n + j) == v.diff(j).neg()) {
        return None;
    }
    let flat = |p: &Pol| (n..2 * n).fold(p.clone(), |p, j| p.at(j, &zero()));
    let (u, v) = (flat(u), flat(&v));
    // 共通の因子 α + iβ の共役を掛ける
    let key = u.t.keys().chain(v.t.keys()).next_back()?;
    let get = |p: &Pol| p.t.get(key).cloned().unwrap_or_else(zero);
    let (alpha, beta) = (get(&u), get(&v));
    if u.scale(&beta) != v.scale(&alpha) {
        return None;
    }
    let f = u.scale(&alpha).add(&v.scale(&beta)).tidy();
    let (a, b, _) = f.quadratic(&(0..n).collect::<Vec<_>>())?;
    Some(Form { a, b, f })
}

/// 消す側の文字だけの条件 $C(q)\le e$
struct Limit {
    c: Mat,
    e: K,
    strict: bool,
}

/// $\sum_{ij}m_{ij}x_ix_j$（m は数）
fn form(m: &Mat, x: &[Pol], w: &Work) -> Result<Pol, Stop> {
    let mut out = Pol::zero(x[0].n);
    for (i, r) in m.iter().enumerate() {
        for (j, c) in r.iter().enumerate().filter(|(_, c)| !c.is_zero()) {
            out = out.add(&x[i].mul(&x[j], w)?.scale(c));
        }
    }
    Ok(out)
}

/// A = aI なら a
fn scalar(a: &Mat) -> Option<K> {
    let d = a[0][0].clone();
    let same = a.iter().enumerate().all(|(i, r)| r.iter().enumerate().all(|(j, v)| if i == j { *v == d } else { v.is_zero() }));
    (same && !d.is_zero()).then_some(d)
}

/// 影（残す文字の条件の和集合）。この形でなければ None。変数は、実部が 0..n、虚部が n..2n
pub(super) fn shadow(sys: &Sys, n: usize, of_real: bool, w: &Work) -> Result<Option<Vec<Sys>>, Why> {
    let (eqs, rest): (Sys, Sys) = sys.iter().cloned().partition(|r| r.1 == R::Eq);
    let [(u, _), (v, _)] = &eqs[..] else { return Ok(None) };
    let Some(Form { a, b, f }) = read(u, v, n) else { return Ok(None) };
    let (keep, gone): (Vec<usize>, Vec<usize>) = if of_real { ((0..n).collect(), (n..2 * n).collect()) } else { ((n..2 * n).collect(), (0..n).collect()) };
    let half = div(&int(1), &int(2));
    let center = solve(&a, &b.iter().map(|v| v.mul(&half).neg()).collect::<Vec<_>>());
    // A = aI なら、解の上で |q|² = f(p)/a（虚部への射影で中心が原点なら |p|² = |q|² − c′/a）。長さの条件は、残す文字だけの条件になる
    let mut rest = rest;
    if let (Some(k), Some(p0)) = (scalar(&a), &center) {
        if of_real || p0.iter().all(|v| v.is_zero()) {
            let size = |on: &[usize]| on.iter().fold(Pol::zero(2 * n), |s, i| {
                let mut e = vec![0; 2 * n];
                e[*i] = 2;
                s.add(&Pol { n: 2 * n, t: [(e, int(1))].into() })
            });
            let c = f.value(&[p0.clone(), vec![zero(); n]].concat());
            let (own, other) = (size(&gone), if of_real { f.scale(&div(&int(1), &k)) } else { size(&keep).sub(&Pol::constant(2 * n, div(&c, &k))) });
            for (p, _) in &mut rest {
                let mut e = vec![0; 2 * n];
                e[gone[0]] = 2;
                if let Some(by) = p.t.get(&e).cloned() {
                    let next = p.sub(&own.scale(&by)).add(&other.scale(&by));
                    if !gone.iter().any(|v| next.uses(*v)) {
                        *p = next;
                    }
                }
            }
        }
    }
    let (pure, own): (Sys, Sys) = rest.into_iter().partition(|r| !gone.iter().any(|v| r.0.uses(*v)));
    let mut limits = Vec::new();
    for (p, r) in &own {
        let Some((c, line, e)) = p.quadratic(&gone) else { return Ok(None) };
        if !matches!(r, R::Le | R::Lt) || line.iter().any(|x| !x.is_zero()) {
            return Ok(None);
        }
        let l = Limit { c, e: e.neg(), strict: *r == R::Lt };
        if l.e.sign() < i32::from(l.strict) {
            // q = 0 が入らない条件は、ここでは扱わない
            return Ok(None);
        }
        limits.push(l);
    }
    let x: Vec<Pol> = keep.iter().map(|i| Pol::var(2 * n, *i)).collect();
    let line = |c: &[K], k: K| c.iter().zip(&x).fold(Pol::constant(2 * n, k), |s, (c, x)| s.add(&x.scale(c)));
    // f と、g の成分。中心があれば、中心での f の値も
    let (f, g, at_center) = if of_real {
        let g: Vec<Pol> = a.iter().zip(&b).map(|(r, b)| line(r, b.mul(&half))).collect();
        let c = center.as_ref().map(|p| f.value(&[p.clone(), vec![zero(); n]].concat()));
        (f, g, c)
    } else {
        // q の上の解 p は (p−p₀)ᵀA(p−p₀) = qᵀAq − c′、(Aq)·(p−p₀) = 0
        let Some(p0) = &center else {
            if !limits.is_empty() {
                return Ok(None);
            }
            // 放物線の形: Aq ≠ 0 なら必ず解があり、Aq = 0 なら b·q = 0 のとき
            let rows: Vec<Pol> = a.iter().map(|r| line(r, zero())).collect();
            let mut parts: Vec<Sys> = rows.iter().map(|r| vec![(r.clone(), R::Ne)]).collect();
            parts.push(rows.into_iter().chain([line(&b, zero())]).map(|r| (r, R::Eq)).collect());
            return Ok(Some(joined(parts, &pure)));
        };
        if !limits.is_empty() && p0.iter().any(|v| !v.is_zero()) {
            return Ok(None);
        }
        let c = f.value(&[p0.clone(), vec![zero(); n]].concat()).neg();
        let f = form(&a, &x, w)?.add(&Pol::constant(2 * n, c.clone()));
        (f, a.iter().map(|r| line(r, zero())).collect(), Some(c))
    };
    let parts = match (&at_center, limits.is_empty()) {
        (Some(c), true) => central(&a, &f, &g, c),
        (None, true) => {
            let (pos, neg) = signature(&a);
            let mut parts = vec![vec![(f.clone(), R::Eq)]];
            if pos > 0 {
                parts.push(vec![(f.neg(), R::Lt)]);
            }
            if neg > 0 {
                parts.push(vec![(f, R::Lt)]);
            }
            parts
        }
        _ => {
            let Some(parts) = limited(&a, &f, &g, at_center.as_ref(), &limits, w)? else { return Ok(None) };
            parts
        }
    };
    Ok(Some(joined(parts, &pure)))
}

fn joined(parts: Vec<Sys>, pure: &Sys) -> Vec<Sys> {
    parts.into_iter().map(|p| p.into_iter().chain(pure.iter().cloned()).collect()).collect()
}

/// 中心のある形で、ほかの条件が無いとき: $Q=f-c$ の値の範囲と、中心（$g=0$）
fn central(a: &Mat, f: &Pol, g: &[Pol], c: &K) -> Vec<Sys> {
    let (pos, neg) = signature(a);
    let q = f.sub(&Pol::constant(f.n, c.clone()));
    let has = |v: &K| match v.add(c).sign() {
        0 => true,
        1 => pos >= 2 || pos == 1 && v.sign() < 0,
        _ => neg >= 2 || neg == 1 && v.sign() > 0,
    };
    // Q の値を 0 と −c で区切り、入る区切りのつながりを条件にする
    let mut cuts = vec![zero(), c.neg()];
    if c.sign() > 0 {
        cuts.reverse();
    }
    cuts.dedup();
    let mut cells: Vec<(bool, Option<K>)> = vec![(has(&cuts[0].sub(&int(1))), None)];
    for (k, v) in cuts.iter().enumerate() {
        cells.push((has(v), Some(v.clone())));
        let after = match cuts.get(k + 1) {
            Some(u) => u.add(v).mul(&div(&int(1), &int(2))),
            None => v.add(&int(1)),
        };
        cells.push((has(&after), None));
    }
    let mut parts: Vec<Sys> = Vec::new();
    let mut k = 0;
    while k < cells.len() {
        if !cells[k].0 {
            k += 1;
            continue;
        }
        let first = k;
        while k + 1 < cells.len() && cells[k + 1].0 {
            k += 1;
        }
        // 端が点の区切りなら含み、間の区切りなら、その隣の点を含まない
        let end = |at: usize, out: Option<usize>| match &cells[at].1 {
            Some(v) => Some((v.clone(), R::Le)),
            None => out.and_then(|o| cells.get(o)).and_then(|c| c.1.clone()).map(|v| (v, R::Lt)),
        };
        let mut sys = Sys::new();
        if let Some((v, r)) = end(first, first.checked_sub(1)) {
            sys.push((Pol::constant(f.n, v).sub(&q), r));
        }
        if let Some((v, r)) = end(k, Some(k + 1)) {
            sys.push((q.sub(&Pol::constant(f.n, v)), r));
        }
        parts.push(sys);
        k += 1;
    }
    if c.sign() > 0 && pos > 0 || c.sign() < 0 && neg > 0 {
        parts.push(g.iter().map(|g| (g.clone(), R::Eq)).collect());
    }
    parts
}

/// 虚部（消す側）の大きさの条件があるとき。式にできない形は None
fn limited(a: &Mat, f: &Pol, g: &[Pol], c: Option<&K>, limits: &[Limit], w: &Work) -> Result<Option<Vec<Sys>>, Why> {
    let n = a.len();
    let zero_at: Rel = (f.clone(), R::Eq);
    let ball = match limits {
        [l] => scalar(&l.c).filter(|k| k.sign() > 0).map(|k| (div(&l.e, &k), l.strict)),
        _ => None,
    };
    let less = |strict: bool| if strict { R::Lt } else { R::Le };
    let mut parts = vec![vec![zero_at]];
    // 中心の上の解は、全部の q の中の qᵀAq = c
    if let Some(c) = c {
        let there: Sys = g.iter().map(|g| (g.clone(), R::Eq)).collect();
        let found = match &ball {
            Some((e, strict)) if c.sign() != 0 => {
                // e·λ と c の比べ合い
                let s = int(i64::from(c.sign()));
                let m: Mat = a.iter().enumerate().map(|(i, r)| r.iter().enumerate().map(|(j, v)| {
                    let v = v.mul(e);
                    (if i == j { v.sub(c) } else { v }).mul(&s)
                }).collect()).collect();
                let (pos, neg) = signature(&m);
                if *strict { pos > 0 } else { neg < n }
            }
            Some(_) => true,
            None => {
                let q: Vec<usize> = (0..n).collect();
                let pol = |m: &Mat, k: &K| form(m, &q.iter().map(|i| Pol::var(n, *i)).collect::<Vec<_>>(), w).map(|p| p.sub(&Pol::constant(n, k.clone())));
                let mut sys: Sys = vec![(pol(a, c)?, R::Eq)];
                for l in limits {
                    sys.push((pol(&l.c, &l.e)?, less(l.strict)));
                }
                !project(&sys, &q, w)?.is_empty()
            }
        };
        if found {
            parts.push(there);
        }
    }
    match n {
        1 => {}
        // g ≠ 0 の上の解は q = ±√(f/h)·t、t = (−g₂, g₁)、h = tᵀAt
        2 => {
            let t = [g[1].neg(), g[0].clone()];
            let h = form(a, &t, w)?;
            for s in [1, -1] {
                let (h, f) = (h.scale(&int(s)), f.scale(&int(s)));
                let mut sys = vec![(f.neg(), R::Lt), (h.neg(), R::Lt)];
                for l in limits {
                    sys.push((f.mul(&form(&l.c, &t, w)?, w)?.sub(&h.scale(&l.e)), less(l.strict)));
                }
                parts.push(sys);
            }
        }
        // B = eA − fI を g⊥ に制限した 2 次の行列式と跡（|g|² 倍）
        3 => {
            let Some((e, strict)) = &ball else { return Ok(None) };
            let size = g.iter().try_fold(Pol::zero(f.n), |s, g| Ok::<_, Stop>(s.add(&g.mul(g, w)?)))?;
            for s in [1, -1] {
                let f = f.scale(&int(s));
                let b: Vec<Vec<Pol>> = a.iter().enumerate().map(|(i, r)| r.iter().enumerate().map(|(j, v)| {
                    let v = Pol::constant(f.n, v.mul(e).mul(&int(s)));
                    if i == j { v.sub(&f) } else { v }
                }).collect()).collect();
                let mut det = Pol::zero(f.n);
                let mut trace = Pol::zero(f.n);
                for i in 0..3 {
                    trace = trace.add(&b[i][i].mul(&size, w)?);
                    for j in 0..3 {
                        let gg = g[i].mul(&g[j], w)?;
                        trace = trace.sub(&gg.mul(&b[i][j], w)?);
                        // 余因子（対称なので、転置は要らない）
                        let (i1, i2, j1, j2) = ((i + 1) % 3, (i + 2) % 3, (j + 1) % 3, (j + 2) % 3);
                        let minor = b[i1][j1].mul(&b[i2][j2], w)?.sub(&b[i1][j2].mul(&b[i2][j1], w)?);
                        det = det.add(&gg.mul(&minor, w)?);
                    }
                }
                let on: Sys = vec![(f.neg(), R::Lt), (size.neg(), R::Lt)];
                parts.push(on.iter().cloned().chain([(det, less(*strict))]).collect());
                parts.push(on.into_iter().chain([(trace.neg(), less(*strict))]).collect());
            }
        }
        _ => return Ok(None),
    }
    Ok(Some(parts))
}
