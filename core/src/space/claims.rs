//! 空間を動く文 $\forall v\in V\,(P\Rightarrow Q)$ の真偽（文書 37 の LN9）。
//!
//! 一般の元の座標を文字にして、否定 $P\land\lnot Q$ を「等式の並びと $\ne$ の並び」の「または」に開き、1 つずつ、満たす元があるかを決める（[`solve`]）:
//! 1. 1 次の等式で文字を消す
//! 2. 2 次形式が（半）正定値なら、$x^{\mathsf T}Qx=0$ を $Qx=0$ に（$\langle v,v\rangle=0$ なら $v=0$）
//! 3. 等式が無くなれば、$\ne$ の式が 0 の多項式でないかを見る（0 でない多項式は、整数のどこかで 0 でない）
//! 4. 1 次に直らない等式が残れば、小さい整数の元を探す。見つからなくても「真」とは言わない（同じ式の倍・累乗のときだけ、無いと言える）
//!
//! $\mathbb F_p$ の上では、元の数が少なければ全部調べる

use fieldnum::trees::CollectTree as _;
use fieldnum::multilinear::{Mono, Poly, Rat};

use super::element::{Env, Halt, Reader, COORD};
use super::{say, Field, BIG};

/// 小さい整数で探す元の数・𝔽ₚ で全部調べる元の数の上限
const TRIES: usize = 20_000;
/// 否定を開いた「または」の数の上限
const CASES: usize = 256;

#[derive(Debug, Clone, PartialEq)]
enum Claim {
    Same(String, String, bool),
    And(Vec<Claim>),
    Or(Vec<Claim>),
    Not(Box<Claim>),
}

/// `⇒`・`∧` などのある文か
pub(super) fn logical(body: &str) -> bool {
    body.contains(['⇒', '∧', '∨', '⇔', '≠', '¬'])
}

fn cut(t: &str, by: char) -> Option<Vec<String>> {
    crate::views::split_outside(t, by).map(|v| v.into_iter().map(|a| a.text.trim().to_string()).collect::<Vec<_>>()).filter(|v| v.len() > 1)
}

fn read(t: &str) -> Result<Claim, String> {
    let t = t.trim();
    if t.contains(['<', '>', '≤', '≥', '∈', '∉', '⊆', '∣']) {
        return Err("空間を動く ∀ の文は、いまは等式（=・≠）と ⇒・∧・∨・⇔ だけを調べられます".into());
    }
    let not = |c: Claim| Claim::Not(Box::new(c));
    if let Some(v) = cut(t, '⇔') {
        let [a, b] = v.as_slice() else { return Err("⇔ は 1 つだけ書いてください".into()) };
        let (a, b) = (read(a)?, read(b)?);
        return Ok(Claim::And(vec![Claim::Or(vec![not(a.clone()), b.clone()]), Claim::Or(vec![not(b), a])]));
    }
    if let Some(v) = cut(t, '⇒') {
        // P ⇒ Q ⇒ R は P ⇒ (Q ⇒ R)
        let mut all = v.iter().map(|t| read(t)).collect::<Result<Vec<_>, _>>()?;
        let mut out = all.pop().ok_or("⇒ の右がありません")?;
        while let Some(p) = all.pop() {
            out = Claim::Or(vec![not(p), out]);
        }
        return Ok(out);
    }
    for (sign, or) in [('∨', true), ('∧', false)] {
        if let Some(v) = cut(t, sign) {
            let all = v.iter().map(|t| read(t)).collect::<Result<Vec<_>, _>>()?;
            return Ok(if or { Claim::Or(all) } else { Claim::And(all) });
        }
    }
    if let Some(rest) = t.strip_prefix('¬') {
        return Ok(not(read(rest)?));
    }
    if let Some(v) = cut(t, '≠') {
        let [a, b] = v.as_slice() else { return Err("≠ は 1 つだけ書いてください".into()) };
        return Ok(Claim::Same(a.clone(), b.clone(), false));
    }
    if let Some(v) = cut(t, '=') {
        return Ok(Claim::And(v.windows(2).map(|w| Claim::Same(w[0].clone(), w[1].clone(), true)).collect()));
    }
    if let Some(inner) = super::read::strip(t) {
        return read(&inner);
    }
    Err(format!("{} を、等式の文として読めません", super::plain(t)))
}

/// 等式（すべて 0）と、0 でない式
#[derive(Debug, Clone, Default)]
struct Case {
    zero: Vec<Poly>,
    nonzero: Vec<Poly>,
}

fn joined(a: &[Case], b: &[Case]) -> Result<Vec<Case>, String> {
    if a.len() * b.len() > CASES {
        return Err(BIG.into());
    }
    Ok(a.iter().flat_map(|x| b.iter().map(move |y| Case { zero: [x.zero.clone(), y.zero.clone()].concat(), nonzero: [x.nonzero.clone(), y.nonzero.clone()].concat() })).collect())
}

/// 文（`yes` が偽なら、その否定）が成り立つ場合の並び
fn cases(c: &Claim, yes: bool, r: &Reader, env: &Env, field: Field) -> Result<Vec<Case>, String> {
    Ok(match c {
        Claim::Not(c) => cases(c, !yes, r, env, field)?,
        Claim::And(v) | Claim::Or(v) => {
            let all = matches!(c, Claim::And(_)) == yes;
            let mut out = if all { vec![Case::default()] } else { Vec::new() };
            for c in v {
                let one = cases(c, yes, r, env, field)?;
                if all {
                    out = joined(&out, &one)?;
                } else {
                    out.extend(one);
                }
                if out.len() > CASES {
                    return Err(BIG.into());
                }
            }
            out
        }
        Claim::Same(a, b, equal) => {
            let gap = r.text(a, env).and_then(|x| x.plus(r.text(b, env)?, true)).map_err(Halt::text)?;
            // 多項式の変数・虚数単位は、係数ごとに
            let parts: Vec<Poly> = gap.items.iter().flat_map(|p| p.split(&|v| v < COORD).into_values()).map(|p| say::reduced(&p, field)).collect::<Option<_>>().ok_or(BIG)?;
            if *equal == yes { vec![Case { zero: parts, nonzero: Vec::new() }] } else { parts.into_iter().map(|p| Case { zero: Vec::new(), nonzero: vec![p] }).collect() }
        }
    })
}

/// 場合を満たす元があるか
#[derive(Debug, PartialEq)]
enum Found {
    /// 座標
    At(Vec<Rat>),
    None,
    Unknown,
}

fn degree(m: &Mono) -> u32 {
    m.iter().map(|v| v.1).sum()
}

/// 斉次の 2 次形式が（半）正定値・（半）負定値なら、$Qx=0$ の 1 次式の並び
fn definite(p: &Poly) -> Option<Vec<Poly>> {
    if p.0.is_empty() || p.0.keys().any(|m| degree(m) != 2) {
        return None;
    }
    let vars: Vec<u32> = p.vars().into_iter().collect();
    let n = vars.len();
    let at = |v: u32| vars.iter().position(|x| *x == v);
    let mut q = vec![Rat::ZERO; n * n];
    for (m, c) in &p.0 {
        match m.as_slice() {
            [(v, 2)] => q[at(*v)? * (n + 1)] = *c,
            [(u, 1), (v, 1)] => {
                let (i, j, half) = (at(*u)?, at(*v)?, c.mul(Rat::new(1, 2)?)?);
                (q[i * n + j], q[j * n + i]) = (half, half);
            }
            _ => return None,
        }
    }
    let rows: Vec<Poly> = (0..n)
        .map(|i| (0..n).try_fold(Poly::zero(), |s, j| s.add(&Poly::var(vars[j]).scale(q[i * n + j])?)))
        .collect::<Option<_>>()?;
    // 対称な掃き出し: 軸の符号がそろい、0 の軸の行はすべて 0
    let (mut a, mut sign) = (q, 0i128);
    let mut open: Vec<usize> = (0..n).collect();
    while let Some(k) = open.iter().copied().find(|k| !a[k * n + k].is_zero()) {
        let d = a[k * n + k];
        if sign != 0 && sign != d.n.signum() {
            return None;
        }
        sign = d.n.signum();
        open.retain(|x| *x != k);
        for &i in &open {
            let f = a[i * n + k].mul(d.inv()?)?;
            for &j in &open {
                a[i * n + j] = a[i * n + j].add(f.mul(a[k * n + j])?.neg())?;
            }
        }
    }
    open.iter().all(|i| open.iter().all(|j| a[i * n + j].is_zero())).then_some(rows)
}

fn put(p: &Poly, v: u32, by: &Poly) -> Option<Poly> {
    p.replace(&|x| (x == v).then(|| by.clone()))
}

/// 1 次の等式なら、消す文字と、その式
fn linear(p: &Poly, field: Field) -> Option<(u32, Poly)> {
    if p.0.keys().any(|m| degree(m) > 1) {
        return None;
    }
    let (m, c) = p.0.iter().find(|(m, _)| degree(m) == 1)?;
    let v = m[0].0;
    let rest = Poly(p.0.iter().filter(|(k, _)| *k != m).map(|(k, c)| (k.clone(), *c)).collect_tree());
    let by = field.reduce(c.neg().inv()?)?;
    Some((v, say::reduced(&rest.scale(by)?, field)?))
}

/// `a` が `b` の 0 でない定数倍か
fn multiple(a: &Poly, b: &Poly) -> bool {
    let Some((m, x)) = a.0.iter().next() else { return false };
    b.0.get(m).and_then(|y| x.mul(y.inv()?)).and_then(|c| b.scale(c)).is_some_and(|p| p == *a)
}

fn solve(case: &Case, count: usize, field: Field) -> Option<Found> {
    let (mut zero, mut nonzero) = (case.zero.clone(), case.nonzero.clone());
    let mut gone: Vec<(u32, Poly)> = Vec::new();
    loop {
        zero.retain(|p| !p.is_zero());
        if zero.iter().any(|p| p.number().is_some()) || nonzero.iter().any(Poly::is_zero) {
            return Some(Found::None);
        }
        if let Some((v, by)) = zero.iter().find_map(|p| linear(p, field)) {
            for p in zero.iter_mut().chain(nonzero.iter_mut()) {
                *p = say::reduced(&put(p, v, &by)?, field)?;
            }
            for g in &mut gone {
                g.1 = say::reduced(&put(&g.1, v, &by)?, field)?;
            }
            gone.push((v, by));
            continue;
        }
        // 実数の 2 次形式だけ（𝔽ₚ では、2 乗の和が 0 になる元がある）
        if let Some((k, rows)) = zero.iter().enumerate().find_map(|(k, p)| definite(p).map(|r| (k, r))).filter(|_| field.0.is_none()) {
            zero.swap_remove(k);
            zero.extend(rows);
            continue;
        }
        break;
    }
    let free: Vec<u32> = (0..count as u32).map(|k| COORD + k).filter(|v| !gone.iter().any(|g| g.0 == *v)).collect();
    let finish = |given: &dyn Fn(u32) -> Rat| -> Option<Vec<Rat>> {
        (0..count as u32)
            .map(|k| {
                let v = COORD + k;
                match gone.iter().find(|g| g.0 == v) {
                    None => Some(given(v)),
                    Some((_, p)) => field.reduce(p.replace(&|x| Some(Poly::constant(given(x))))?.number()?),
                }
            })
            .collect()
    };
    if field.0.is_none() && zero.is_empty() {
        // 0 でない多項式は、整数のどこかで 0 でない。文字を 1 つずつ決める
        let mut at: Vec<(u32, Rat)> = Vec::new();
        for v in &free {
            let k = (0..200).map(|k: i128| if k % 2 == 1 { k / 2 + 1 } else { -k / 2 }).find(|k| nonzero.iter().all(|p| put(p, *v, &Poly::constant(Rat::int(*k))).is_some_and(|p| !p.is_zero())))?;
            for p in &mut nonzero {
                *p = put(p, *v, &Poly::constant(Rat::int(k)))?;
            }
            at.push((*v, Rat::int(k)));
        }
        return finish(&|v| at.iter().find(|x| x.0 == v).map_or(Rat::ZERO, |x| x.1)).map(Found::At);
    }
    // 同じ式の倍・累乗は、0 でない所が無い（p² = 0 ⇒ p = 0）
    if nonzero.iter().any(|q| {
        let mut power = q.clone();
        (0..3).any(|_| {
            let same = zero.iter().any(|p| multiple(p, &power));
            if let Some(next) = power.mul(q).and_then(|p| say::reduced(&p, field)) {
                power = next;
            }
            same
        })
    }) {
        return Some(Found::None);
    }
    // 小さい整数（𝔽ₚ なら全部）の元
    let values: Vec<i128> = field.0.map_or(vec![0, 1, -1, 2, -2], |p| (0..i128::from(p).min(TRIES as i128 + 1)).collect());
    let mut used: Vec<u32> = zero.iter().chain(&nonzero).flat_map(|p| p.vars()).collect();
    used.sort_unstable();
    used.dedup();
    let total = u32::try_from(used.len()).ok().and_then(|n| values.len().checked_pow(n));
    let whole = field.0.is_some() && total.is_some_and(|n| n <= TRIES);
    for k in 0..total.unwrap_or(usize::MAX).min(TRIES) {
        let mut rest = k;
        let digits: Vec<i128> = used.iter().map(|_| { let d = values[rest % values.len()]; rest /= values.len(); d }).collect();
        let given = |v: u32| used.iter().position(|u| *u == v).map_or(Rat::ZERO, |j| Rat::int(digits[j]));
        let at = |p: &Poly| p.replace(&|x| Some(Poly::constant(given(x)))).and_then(|p| p.number()).and_then(|x| field.reduce(x));
        if zero.iter().map(at).all(|x| x.is_some_and(|x| x.is_zero())) && nonzero.iter().map(at).all(|x| x.is_some_and(|x| !x.is_zero())) {
            return finish(&given).map(Found::At);
        }
    }
    Some(if whole { Found::None } else { Found::Unknown })
}

/// 文の答え
pub(super) enum Truth {
    Yes,
    /// 反例の座標
    No(Vec<Rat>),
    Unknown,
}

pub(super) fn decide(body: &str, r: &Reader, env: &Env, count: usize, field: Field) -> Result<Truth, String> {
    let mut sure = true;
    for c in cases(&read(body)?, false, r, env, field)? {
        match solve(&c, count, field).ok_or(BIG)? {
            Found::At(v) => return Ok(Truth::No(v)),
            Found::None => {}
            Found::Unknown => sure = false,
        }
    }
    Ok(if sure { Truth::Yes } else { Truth::Unknown })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn x(k: u32) -> Poly {
        Poly::var(COORD + k)
    }

    fn sum(v: &[(i128, Poly)]) -> Poly {
        v.iter().fold(Poly::zero(), |s, (c, p)| s.add(&p.scale(Rat::int(*c)).unwrap()).unwrap())
    }

    #[test]
    fn squares_vanish_only_at_zero() {
        let sq = |k| x(k).mul(&x(k)).unwrap();
        let find = |zero: Vec<Poly>, nonzero: Vec<Poly>, field| solve(&Case { zero, nonzero }, 2, field).unwrap();
        let real = Field(None);
        // x² + 3y² = 0 なら x = 0
        assert_eq!(find(vec![sum(&[(1, sq(0)), (3, sq(1))])], vec![x(0)], real), Found::None);
        // x² − 4y² = 0 は (2, 1) など
        assert!(matches!(find(vec![sum(&[(1, sq(0)), (-4, sq(1))])], vec![x(0)], real), Found::At(_)));
        // (x − y)² = 0 は x = y だけを決める
        let square = sum(&[(1, sq(0)), (-2, x(0).mul(&x(1)).unwrap()), (1, sq(1))]);
        assert_eq!(find(vec![square.clone()], vec![sum(&[(1, x(0)), (-1, x(1))])], real), Found::None);
        assert!(matches!(find(vec![square], vec![x(0)], real), Found::At(_)));
        // 𝔽₂ では 1² + 1² = 0、𝔽₃ では無い
        let both = vec![sum(&[(1, sq(0)), (1, sq(1))])];
        assert!(matches!(find(both.clone(), vec![x(0)], Field(Some(2))), Found::At(_)));
        assert_eq!(find(both, vec![x(0)], Field(Some(3))), Found::None);
        // 1 次に直らない等式: x² = 2 は、小さい整数では見つからないだけ
        let two = sum(&[(1, sq(0)), (-2, Poly::constant(Rat::ONE))]);
        assert_eq!(find(vec![two], vec![x(1)], real), Found::Unknown);
    }
}
