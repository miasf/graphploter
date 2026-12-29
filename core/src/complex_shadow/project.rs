//! 実数の多項式の関係の並びと、存在する文字（実部への射影では虚部、虚部への射影では実部）を消す計算。
//!
//! どの段も同値な書き換えだけを使う。使える段が無ければ「消せない」と答え、近い式で済ませない:
//!
//! 1. 積の形の等式 $v\,h=0$ は $v=0$ と $h=0$ に分ける
//! 2. 係数が数の 1 次の等式は、解いて代入する
//!    消す 2 文字が 1 つの複素数 $Z=a+ib$ で、等式 2 本が $Z$ の多項式 $\sum_kc_kZ^k=0$ の実部と虚部だけなら、代数学の基本定理で
//!    「$c_k\ne0$（$k\ge1$）がある」か「全部の $c_k=0$」に
//! 3. 消す文字を共有しない組は、別々に消す
//! 4. 係数が数の 1 次の不等式だけなら、下の端と上の端の組（フーリエ・モツキンの消去）
//! 5. 消す文字が長さの 2 乗 $\rho=\sum v^2$（か、正定値の 2 次形式）でしか出てこなければ、$\rho\ge0$ の 1 文字に
//! 6. 1 本だけの関係で、2 次の部分の係数が数なら、2 次式の値の範囲
//! 7. 先頭の係数が数の等式で、ほかの関係の次数を下げる（割り算の余り）
//! 8. 残す文字の無い組は、実数の解があるかだけ（[`super::ideal::exists`]）
//! 9. 係数が座標による 1 次の等式 $a\,v+r=0$ は、$a\ne0$（代入）と $a=r=0$ に
//! 10. 1 文字の 2 次の 1 本は判別式
//!
//! （$h$ が数とは限らない 1 次式・範囲が有限の影は [`crate::shadow`] が受け持つ。ここは範囲が無限の、係数が厳密な多項式だけ）

use super::pol::*;

/// 0 との関係
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum R {
    Eq,
    Ne,
    Le,
    Lt,
}

impl R {
    /// 符号が `sign` の値で成り立つか
    pub fn holds(self, sign: i32) -> bool {
        match self {
            R::Eq => sign == 0,
            R::Ne => sign != 0,
            R::Le => sign <= 0,
            R::Lt => sign < 0,
        }
    }
}

pub(super) type Rel = (Pol, R);
pub(super) type Sys = Vec<Rel>;

/// どの実数の点でも言えること
#[derive(Debug, Clone, Copy, PartialEq)]
enum Always {
    Positive,
    NonNegative,
    Unknown,
}

fn always(p: &Pol) -> Always {
    if p.is_zero() {
        return Always::NonNegative;
    }
    if p.t.iter().all(|(e, c)| e.iter().all(|k| k % 2 == 0) && c.sign() > 0) {
        return if p.t.contains_key(&vec![0; p.n]) { Always::Positive } else { Always::NonNegative };
    }
    let s: Vec<usize> = (0..p.n).filter(|i| p.uses(*i)).collect();
    let Some((a, b, c)) = p.quadratic(&s) else { return Always::Unknown };
    if signature(&a).1 > 0 {
        return Always::Unknown;
    }
    // 頂点の値。b が A の像に無ければ、下に限りが無い
    let half = div(&int(-1), &int(2));
    let Some(x) = solve(&a, &b.iter().map(|v| v.mul(&half)).collect::<Vec<_>>()) else { return Always::Unknown };
    match c.sub(&dot(&x, &apply(&a, &x))).sign() {
        1 => Always::Positive,
        0 => Always::NonNegative,
        _ => Always::Unknown,
    }
}

/// どの実数の点でも 0 以上と分かるか
pub(super) fn never_negative(p: &Pol) -> bool {
    always(p) != Always::Unknown
}

/// 1 本の関係を片付ける。Err(真か偽か) なら、もう決まった
fn settled((p, r): &Rel) -> Result<Rel, bool> {
    if let Some(c) = p.as_constant() {
        return Err(r.holds(c.sign()));
    }
    let p = p.tidy();
    match (always(&p), always(&p.neg())) {
        (Always::Positive, _) => Err(*r == R::Ne),
        (_, Always::Positive) => Err(*r != R::Eq),
        (Always::NonNegative, _) => match r {
            R::Lt => Err(false),
            R::Le => Ok((p, R::Eq)),
            _ => Ok((p, *r)),
        },
        (_, Always::NonNegative) => match r {
            R::Le => Err(true),
            R::Lt => Ok((p, R::Ne)),
            _ => Ok((p, *r)),
        },
        _ => Ok((p, *r)),
    }
}

/// 同じ点の集合の、短い書き方。空と分かれば None
pub(super) fn simplified(sys: &Sys) -> Option<Sys> {
    let mut out: Sys = Vec::new();
    for rel in sys {
        match settled(rel) {
            Err(false) => return None,
            Err(true) => {}
            Ok((mut p, r)) => {
                if matches!(r, R::Eq | R::Ne) {
                    // 先頭の係数を正に。$v^k=0$ は $v=0$
                    if p.t.values().next_back().is_some_and(|c| c.sign() < 0) {
                        p = p.neg();
                    }
                    let on: Vec<usize> = (0..p.n).filter(|i| p.uses(*i)).collect();
                    if let (1, [i]) = (p.t.len(), &on[..]) {
                        p = Pol::var(p.n, *i);
                    }
                }
                if !out.iter().any(|(q, s)| *q == p && *s == r) {
                    out.push((p, r));
                }
            }
        }
    }
    // 同じ式（か、符号だけが違う式）の、2 つの関係
    for k in 0..out.len() {
        let (p, r) = out[k].clone();
        let minus = p.neg();
        for j in (0..out.len()).filter(|j| *j != k) {
            let (q, s) = &out[j];
            let same = *q == p;
            if !same && *q != minus {
                continue;
            }
            let new = match (r, *s) {
                (R::Le, R::Le) if !same => R::Eq,
                (R::Lt, R::Lt | R::Le) if !same => return None,
                (R::Eq, R::Ne | R::Lt) => return None,
                (R::Eq, R::Le) => R::Eq,
                (R::Lt, R::Ne) => R::Lt,
                (R::Lt, R::Le) => R::Lt,
                (R::Le, R::Ne) => R::Lt,
                _ => continue,
            };
            out[k].1 = new;
            out.remove(j);
            return simplified(&out);
        }
    }
    out.sort_by_key(|r| r.1);
    Some(out)
}

/// 和集合の、同じ組・ほかに含まれる組・場合分けの名残をまとめる
pub(super) fn merged(parts: &[Sys]) -> Vec<Sys> {
    let mut out: Vec<Sys> = parts.iter().filter_map(simplified).collect();
    'again: loop {
        for i in 0..out.len() {
            for j in (0..out.len()).filter(|j| *j != i) {
                // j の条件が、全部 i からも出る: i ⊆ j
                let known = |b: &Rel| {
                    let minus = b.0.neg();
                    out[i].iter().any(|a| {
                        a.0 == b.0 && (a.1 == b.1 || matches!((a.1, b.1), (R::Lt | R::Eq, R::Le) | (R::Lt, R::Ne)))
                            || a.0 == minus && (a.1 == b.1 && matches!(a.1, R::Eq | R::Ne) || matches!((a.1, b.1), (R::Eq, R::Le) | (R::Lt, R::Ne)))
                    })
                };
                if out[j].iter().all(known) {
                    out.remove(i);
                    continue 'again;
                }
                // 1 つの条件だけが違い、合わせると広い 1 つになる（a = 0 と a ≠ 0、p < 0 と p = 0）
                let only = |a: &Sys, b: &Sys| a.iter().filter(|r| !b.contains(r)).cloned().collect::<Vec<Rel>>();
                let (a, b) = (only(&out[i], &out[j]), only(&out[j], &out[i]));
                let ([(p, r)], [(q, s)]) = (&a[..], &b[..]) else { continue };
                let (same, minus) = (p == q, *p == q.neg());
                let wide = match (r, s) {
                    (R::Eq, R::Ne) if same || minus => None,
                    (R::Lt, R::Eq) if same || minus => Some(R::Le),
                    (R::Le, R::Le | R::Lt) if minus => None,
                    (R::Lt, R::Lt) if minus => Some(R::Ne),
                    _ => continue,
                };
                let mut s: Sys = out[i].iter().filter(|x| **x != a[0]).cloned().collect();
                s.extend(wide.map(|r| (p.clone(), r)));
                let Some(s) = simplified(&s) else { continue };
                out[i] = s;
                out.remove(j);
                continue 'again;
            }
        }
        return out;
    }
}

/// 点（全部の変数の値）が関係を全部満たすか
pub(super) fn holds(sys: &Sys, v: &[K]) -> bool {
    sys.iter().all(|(p, r)| r.holds(p.value(v).sign()))
}

/// 決められなかった理由
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Why {
    /// 使える段が無い
    Shape,
    /// 仕事の量の上限
    Long,
}

impl From<Stop> for Why {
    fn from(_: Stop) -> Why {
        Why::Long
    }
}

/// $\{p\mid\exists v\ \text{sys}\}$ を、組の和集合で
pub(super) fn project(sys: &Sys, elim: &[usize], w: &Work) -> Result<Vec<Sys>, Why> {
    step(sys, elim, w, 0)
}

/// $u+i\lambda v$ が $Z=a+ib$（か $a-ib$）の多項式 $\sum_kc_kZ^k$ なら、根のある条件。$\lambda$ は等式の書き方の倍率
fn rooted(u: &Pol, v: &Pol, a: usize, b: usize) -> Option<Vec<Sys>> {
    let ratio = |p: &Pol, q: &Pol| q.t.iter().next().and_then(|(e, k)| Some(div(p.t.get(e)?, k)));
    let (ua, ub, va, vb) = (u.diff(a), u.diff(b), v.diff(a), v.diff(b));
    let by = ratio(&ua, &vb).or_else(|| ratio(&ub.neg(), &va))?;
    if ua != vb.scale(&by) || ub != va.scale(&by).neg() {
        return None;
    }
    // b = 0 の上の値が Σ c_k a^k。c_k = re + iλ im
    let flat = |p: &Pol| p.at(b, &zero()).coefs(a);
    let (re, im) = (flat(u), flat(v));
    let at = |c: &[Pol], k: usize| c.get(k).cloned().unwrap_or_else(|| Pol::zero(u.n));
    let most = re.len().max(im.len());
    let known = |p: &Pol| p.as_constant().is_some_and(|k| !k.is_zero());
    if (1..most).any(|k| known(&at(&re, k)) || known(&at(&im, k))) {
        return Some(vec![Vec::new()]);
    }
    let mut out: Vec<Sys> = (1..most).flat_map(|k| [at(&re, k), at(&im, k)]).filter(|p| !p.is_zero()).map(|p| vec![(p, R::Ne)]).collect();
    out.push((0..most).flat_map(|k| [at(&re, k), at(&im, k)]).filter(|p| !p.is_zero()).map(|p| (p, R::Eq)).collect());
    Some(out)
}

/// [`project`] の段の深さの上限。割り算と代入が互いに次数を上げ合う形は、ここで諦める
const DEEPEST: usize = 40;

fn step(sys: &Sys, elim: &[usize], w: &Work, depth: usize) -> Result<Vec<Sys>, Why> {
    if depth > DEEPEST {
        return Err(Why::Shape);
    }
    w.spend(sys.iter().map(|r| r.0.t.len()).sum::<usize>() + 1)?;
    let Some(sys) = simplified(sys) else { return Ok(Vec::new()) };
    let (moving, pure): (Sys, Sys) = sys.into_iter().partition(|r| elim.iter().any(|v| r.0.uses(*v)));
    if moving.is_empty() {
        return Ok(vec![pure]);
    }
    // 残す文字が数か 1 次式に決まっていれば、消す側の関係にも入れる（$q=0$ のときの $p^3-3pq^2=1$）
    for (p, _) in pure.iter().filter(|r| r.1 == R::Eq) {
        // いつも番号の大きい文字の式へ書き換えるので、必ず終わる
        let Some(v) = (0..p.n).find(|v| p.uses(*v)).filter(|v| p.deg_in(*v) == 1 && moving.iter().any(|r| r.0.uses(*v))) else { continue };
        let c = p.coefs(v);
        let Some(a) = c[1].as_constant() else { continue };
        let x = c[0].scale(&div(&int(-1), &a));
        let next = moving.iter().map(|(q, r)| Ok((q.put_in(v, &x, w)?, *r))).collect::<Result<Sys, Stop>>()?;
        return step(&pure.iter().cloned().chain(next).collect(), elim, w, depth + 1);
    }
    let with = |parts: Vec<Sys>| -> Vec<Sys> { parts.into_iter().map(|p| pure.iter().cloned().chain(p).collect()).collect() };
    let each = |parts: Vec<Sys>| -> Result<Vec<Sys>, Why> {
        let done = parts.iter().map(|p| step(p, elim, w, depth + 1)).collect::<Result<Vec<_>, _>>()?;
        Ok(with(done.concat()))
    };
    let equations = || moving.iter().enumerate().filter(|(_, r)| r.1 == R::Eq).map(|(k, r)| (k, &r.0));
    let rest = |k: usize| moving.iter().enumerate().filter(move |(j, _)| *j != k).map(|(_, r)| r);
    // 1
    for (k, p) in equations() {
        if let Some((v, m)) = (0..p.n).map(|v| (v, p.content_in(v))).find(|(_, m)| *m > 0) {
            // v = 0 だけになった式は、段 2 が解く
            if p.t.len() == 1 && p.deg_over(&(0..p.n).collect::<Vec<_>>()) == 1 {
                continue;
            }
            let part = |q: Pol| rest(k).cloned().chain([(q, R::Eq)]).collect::<Sys>();
            return each(vec![part(Pol::var(p.n, v)), part(p.divided(v, m))]);
        }
    }
    // 2
    for (k, p) in equations() {
        for v in elim.iter().filter(|v| p.deg_in(**v) == 1) {
            let c = p.coefs(*v);
            let Some(a) = c[1].as_constant() else { continue };
            let x = c[0].scale(&div(&int(-1), &a));
            let next = rest(k).map(|(q, r)| Ok((q.put_in(*v, &x, w)?, *r))).collect::<Result<Sys, Stop>>()?;
            return each(vec![next]);
        }
    }
    let used: Vec<usize> = elim.iter().copied().filter(|v| moving.iter().any(|r| r.0.uses(*v))).collect();
    // 複素数の 1 文字
    for (i, a) in used.iter().enumerate() {
        for b in &used[i + 1..] {
            let (own, other): (Sys, Sys) = moving.iter().cloned().partition(|r| r.0.uses(*a) || r.0.uses(*b));
            let [(u, R::Eq), (v, R::Eq)] = &own[..] else { continue };
            let Some(parts) = rooted(u, v, *a, *b) else { continue };
            return each(parts.into_iter().map(|p| other.iter().cloned().chain(p).collect()).collect());
        }
    }
    // 3
    let mut group = vec![used[0]];
    while let Some(v) = used.iter().find(|v| !group.contains(v) && moving.iter().any(|r| r.0.uses(**v) && group.iter().any(|g| r.0.uses(*g)))) {
        group.push(*v);
    }
    if group.len() < used.len() {
        let (a, b): (Sys, Sys) = moving.into_iter().partition(|r| group.iter().any(|v| r.0.uses(*v)));
        let (a, b) = (step(&a, elim, w, depth + 1)?, step(&b, elim, w, depth + 1)?);
        return Ok(with(a.iter().flat_map(|x| b.iter().map(|y| x.iter().chain(y).cloned().collect())).collect()));
    }
    // 4
    if moving.iter().all(|r| matches!(r.1, R::Le | R::Lt)) {
        for v in &used {
            let ends: Option<Vec<(K, Pol, R)>> = moving
                .iter()
                .filter(|r| r.0.uses(*v))
                .map(|(p, r)| {
                    let c = p.coefs(*v);
                    let [low, a] = &c[..] else { return None };
                    Some((a.as_constant()?, low.clone(), *r))
                })
                .collect();
            let Some(ends) = ends else { continue };
            let mut next: Sys = moving.iter().filter(|r| !r.0.uses(*v)).cloned().collect();
            for (a, r, s) in ends.iter().filter(|e| e.0.sign() > 0) {
                for (b, t, u) in ends.iter().filter(|e| e.0.sign() < 0) {
                    // −t/b ≤ v ≤ −r/a（b < 0 < a）は、a t − b r ≤ 0
                    let strict = *s == R::Lt || *u == R::Lt;
                    next.push((t.scale(a).sub(&r.scale(b)), if strict { R::Lt } else { R::Le }));
                }
            }
            return each(vec![next]);
        }
    }
    // 5
    if let Some(next) = radial(&moving, &used, w)? {
        return each(vec![next]);
    }
    // 6
    if let [(p, r)] = &moving[..] {
        if let Some(parts) = one_quadratic(p, *r, &used, w)? {
            return Ok(with(parts));
        }
    }
    // 7
    for (k, p) in equations() {
        for v in &used {
            let d = p.deg_in(*v);
            let c = p.coefs(*v);
            let Some(lead) = c[d].as_constant().filter(|_| d >= 2) else { continue };
            if !rest(k).any(|(q, _)| q.deg_in(*v) >= d) {
                continue;
            }
            let mut next: Sys = vec![(p.clone(), R::Eq)];
            for (q, r) in rest(k) {
                let mut q = q.clone();
                while q.deg_in(*v) >= d {
                    let m = q.deg_in(*v);
                    let mut up = vec![0; q.n];
                    up[*v] = (m - d) as u16;
                    let mut by = Pol::zero(q.n);
                    by.put(up, div(&int(1), &lead));
                    q = q.sub(&q.coefs(*v)[m].mul(&by, w)?.mul(p, w)?);
                }
                next.push((q, *r));
            }
            return each(vec![next]);
        }
    }
    // 8
    let n = moving[0].0.n;
    if (0..n).all(|i| used.contains(&i) || !moving.iter().any(|r| r.0.uses(i))) {
        if !moving.iter().all(|r| r.0.rational()) {
            return Err(Why::Shape);
        }
        let small: Sys = moving.iter().map(|(p, r)| (p.renumber(used.len(), &|i| used.iter().position(|u| *u == i).unwrap_or(0)), *r)).collect();
        return Ok(match super::ideal::exists(&small, w)? {
            super::ideal::Exists::Yes(_) => with(vec![Vec::new()]),
            super::ideal::Exists::No => Vec::new(),
        });
    }
    // 9
    for (k, p) in equations() {
        for v in used.iter().filter(|v| p.deg_in(**v) == 1) {
            let c = p.coefs(*v);
            if used.iter().any(|u| c[1].uses(*u)) {
                continue;
            }
            let (a, r) = (c[1].clone(), c[0].neg());
            let mut on: Sys = vec![(a.clone(), R::Ne)];
            for (q, s) in rest(k) {
                // v = r/a を入れ、a の偶数乗を掛ける
                let cs = q.coefs(*v);
                let m = (cs.len() - 1).div_ceil(2) * 2;
                let mut sum = Pol::zero(q.n);
                for (i, c) in cs.iter().enumerate() {
                    sum = sum.add(&c.mul(&r.pow(i as u32, w)?, w)?.mul(&a.pow((m - i) as u32, w)?, w)?);
                }
                on.push((sum, *s));
            }
            let off: Sys = rest(k).cloned().chain([(a, R::Eq), (r, R::Eq)]).collect();
            return each(vec![on, off]);
        }
    }
    // 10
    if let ([(p, r)], [v]) = (&moving[..], &used[..]) {
        if p.deg_in(*v) == 2 && *r != R::Ne {
            let [c, b, a] = <[Pol; 3]>::try_from(p.coefs(*v)).map_err(|_| Why::Shape)?;
            let minus = a.mul(&c, w)?.scale(&int(4)).sub(&b.mul(&b, w)?);
            let mut parts = vec![vec![(a.clone(), R::Eq), (b.clone(), R::Ne)], vec![(a.clone(), R::Eq), (b, R::Eq), (c, *r)]];
            if *r == R::Eq {
                parts.push(vec![(a, R::Ne), (minus, R::Le)]);
            } else {
                parts.push(vec![(a.clone(), R::Lt)]);
                parts.push(vec![(a.neg(), R::Lt), (minus, *r)]);
            }
            return Ok(with(parts));
        }
    }
    Err(Why::Shape)
}

/// 段 5: 消す文字が、1 つの正定値の 2 次形式 N(v) の 1 次式でしか出てこなければ、N を 1 文字（`used[0]`）にして N ≥ 0 を足す
fn radial(moving: &Sys, used: &[usize], w: &Work) -> Result<Option<Sys>, Stop> {
    let n = moving[0].0.n;
    // 項の指数を、消す文字の分と残りに分ける
    let split = |e: &Vec<u16>, own: bool| -> Vec<u16> { e.iter().enumerate().map(|(i, k)| if used.contains(&i) == own { *k } else { 0 }).collect() };
    let mut form: Option<Pol> = None;
    let mut next: Sys = Vec::new();
    for (p, r) in moving {
        let (mut square, mut rest) = (Pol::zero(n), Pol::zero(n));
        for (e, c) in &p.t {
            match split(e, true).iter().sum::<u16>() {
                0 => rest.put(e.clone(), c.clone()),
                2 => square.put(e.clone(), c.clone()),
                _ => return Ok(None),
            }
        }
        if form.is_none() {
            // 座標の単項式 1 つに掛かっている、数の係数の 2 次形式を取り出す
            let Some(key) = square.t.keys().next().map(|e| split(e, false)) else { return Ok(None) };
            let mut f = Pol::zero(n);
            square.t.iter().filter(|(e, _)| split(e, false) == key).for_each(|(e, c)| f.put(split(e, true), c.clone()));
            let Some((a, ..)) = f.quadratic(used) else { return Ok(None) };
            form = Some(match signature(&a) {
                (p, 0) if p == used.len() => f,
                (0, m) if m == used.len() => f.neg(),
                _ => return Ok(None),
            });
        }
        // square = a(p)·f
        let Some(f) = &form else { return Ok(None) };
        let Some((lead, unit)) = f.t.iter().next() else { return Ok(None) };
        let mut a = Pol::zero(n);
        square.t.iter().filter(|(e, _)| split(e, true) == *lead).for_each(|(e, c)| a.put(split(e, false), div(c, unit)));
        if a.mul(f, w)? != square {
            return Ok(None);
        }
        next.push((a.mul(&Pol::var(n, used[0]), w)?.add(&rest), *r));
    }
    next.push((Pol::var(n, used[0]).neg(), R::Le));
    Ok(Some(next))
}

/// 段 6: $v^\top Mv+d(p)\cdot v+f(p)$ の値の範囲（M は数）
fn one_quadratic(p: &Pol, r: R, used: &[usize], w: &Work) -> Result<Option<Vec<Sys>>, Stop> {
    if p.deg_over(used) > 2 || r == R::Ne {
        return Ok(None);
    }
    let (n, m) = (p.n, used.len());
    let (mut quad, mut d, mut f) = (Pol::zero(n), vec![Pol::zero(n); m], Pol::zero(n));
    for (e, c) in &p.t {
        let on: Vec<usize> = (0..m).filter(|k| e[used[*k]] > 0).collect();
        match (on.iter().map(|k| e[used[*k]]).sum::<u16>(), &on[..]) {
            (0, _) => f.put(e.clone(), c.clone()),
            (1, [i]) => {
                let mut e = e.clone();
                e[used[*i]] = 0;
                d[*i].put(e, c.clone());
            }
            _ => quad.put(e.clone(), c.clone()),
        }
    }
    let Some((mut a, ..)) = quad.quadratic(used) else { return Ok(None) };
    let (pos, neg) = signature(&a);
    if neg > 0 {
        if r != R::Eq || pos > 0 {
            // 下に限りが無い（等式なら、上にも限りが無い）
            return Ok(Some(vec![Vec::new()]));
        }
        // 負の等式は、符号を変えて
        a.iter_mut().flatten().for_each(|x| *x = x.neg());
        d.iter_mut().for_each(|x| *x = x.neg());
        f = f.neg();
    }
    // 核の向きに傾いていれば、どの値も取る
    let tilts: Vec<Pol> = kernel(&a, m).iter().map(|k| k.iter().zip(&d).fold(Pol::zero(n), |s, (c, d)| s.add(&d.scale(c)))).collect();
    let mut parts: Vec<Sys> = tilts.iter().map(|t| vec![(t.clone(), R::Ne)]).collect();
    // 頂点の値 f − ¼ dᵀM⁺d
    let (_, cols) = reduced(a.clone(), m);
    let block: Mat = cols.iter().map(|i| cols.iter().map(|j| a[*i][*j].clone()).collect()).collect();
    let quarter = div(&int(-1), &int(4));
    for (j, cj) in cols.iter().enumerate() {
        let unit: Vec<K> = (0..cols.len()).map(|i| int(i64::from(i == j))).collect();
        let x = solve(&block, &unit).ok_or(Stop)?;
        for (i, ci) in cols.iter().enumerate() {
            f = f.add(&d[*ci].mul(&d[*cj], w)?.scale(&x[i].mul(&quarter)));
        }
    }
    // 値の全体は、2 次の部分があれば [頂点の値, ∞)、無ければ 1 点
    let r = if r == R::Eq && !cols.is_empty() { R::Le } else { r };
    parts.push(tilts.into_iter().map(|t| (t, R::Eq)).chain([(f, r)]).collect());
    Ok(Some(parts))
}
