//! 無限の和の中の無限の和 $\sum_{m\ge a}\sum_{n\ge b}t(m,n)$ のうち、中の和が等比級数になるもの（$\sum_{n\ge2}\sum_{k\ge2}\frac1{n^k}=1$）。
//!
//! 1. 中の和の公比 $r(m)$ が $m$ の有理関数なら、$\lvert r(m)\rvert<1$ が全部の $m$ で成り立つかを、多項式 $q(m)=d^2-n^2$ の符号で決める
//!    （根の上限より先は最高次の係数の符号、手前は 1 つずつ）。成り立たない $m$ は、その番号の中の和を別に求める（発散すれば全体も発散）
//! 2. 中の和を $m$ の式にして、外側の和を [`super::infinite_sum`] で求める
//! 3. 書いた順で中の和が求まらず（$\sum_k\sum_n\frac1{n^k}$ の中はゼータ関数）、順番を替えれば求まるとき: 項がどれも 0 以上なら
//!    替えてよい（トネリの定理。発散も同じ）。符号が変わるなら、絶対値の和が有限の値を持つときだけ（フビニの定理）

use super::assume::{self, Assumptions, Sign};
use super::infinite_sum::{has, infinite_sum, split_geometric, symbolic_sum};
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::term::{add, mul, neg, pow, Term};
use super::Stop;

fn nf(msg: &str) -> Stop {
    Stop::NotFound(msg.to_string())
}

/// 添字と下の端
#[derive(Clone, Copy)]
pub(crate) struct Index<'a> {
    pub name: &'a str,
    pub from: &'a Int,
}

/// 別に求める番号の数の上限
const MAX_APART: usize = 200;

/// 全部の整数 $m\ge a$ で $q(m)>0$ か。成り立たない番号を小さい順に返す（多すぎるか、限りなく続けば None）
fn failures(q: &Poly, a: &Int) -> Option<Vec<Int>> {
    if q.is_zero() || num::sign(&q.lc()) < 0 {
        return None;
    }
    // コーシーの根の上限
    let mut bound = Rat::ZERO;
    for c in &q.0 {
        let r = c.clone() / q.lc();
        let r = if num::sign(&r) < 0 { -r } else { r };
        if r > bound {
            bound = r;
        }
    }
    let top = (bound + Rat::ONE).ceil();
    let mut out = Vec::new();
    let mut m = a.clone();
    let mut steps = 0;
    while m <= top {
        if num::sign(&q.eval(&Rat::from(m.clone()))) <= 0 {
            out.push(m.clone());
        }
        steps += 1;
        if out.len() > MAX_APART || steps > 20_000 {
            return None;
        }
        m += Int::ONE;
    }
    Some(out)
}

/// 書いた順の和。中の和の公比が外の添字によるときだけ（ほかの形は、今までの道が答える）
fn in_order(t: &Term, outer: Index, inner: Index) -> Result<Term, Stop> {
    let (m, n) = (outer.name, inner.name);
    let (c, r, rest) = split_geometric(t, n);
    if !has(&r, m) || has(&rest, m) {
        return Err(nf("中の和が、公比の決まる等比級数ではありません"));
    }
    let (rn, rd) = poly::to_rational(&r, m).ok_or_else(|| nf("中の和の公比が、外側の添字の有理式ではありません"))?;
    let q = rd.mul(&rd).sub(&rn.mul(&rn));
    let apart = failures(&q, outer.from).ok_or_else(|| Stop::NotFound(format!("中の和の公比の大きさが 1 より小さくならない {m} が、限りなくあります")))?;
    // 公比の大きさが 1 以上の番号は、1 つずつ
    let mut parts = Vec::new();
    for k in &apart {
        let at = super::diff::subst_checked(t, m, &Term::Num(Rat::from(k.clone()))).map_err(|()| nf("項の値が決まらない番号があります"))?;
        parts.push(infinite_sum(&at, n, inner.from).map_err(|e| match e {
            Stop::NotExist(why) => Stop::NotExist(format!("{m} = {k} の中の和で、{why}")),
            e => e,
        })?);
    }
    // 残りの番号は、最後の別の番号より先だけにできる形で足す: 間の番号も 1 つずつ
    let from = match apart.last() {
        Some(last) => last + Int::ONE,
        None => outer.from.clone(),
    };
    let mut k = outer.from.clone();
    while k < from {
        if !apart.contains(&k) {
            let at = super::diff::subst_checked(t, m, &Term::Num(Rat::from(k.clone()))).map_err(|()| nf("項の値が決まらない番号があります"))?;
            parts.push(infinite_sum(&at, n, inner.from)?);
        }
        k += Int::ONE;
    }
    // 中の和の閉じた形（|r| < 1 は確かめてある）
    let closed = mul(vec![c, symbolic_sum(&mul(vec![pow(r, Term::Sym(n.into())), rest]), n, inner.from)?]);
    parts.push(infinite_sum(&closed, m, &from)?);
    Ok(add(parts))
}

/// 負の数の冪 $(-1)^k$ を外した、項の絶対値。0 以上と分からない因数があれば None
fn size(t: &Term, asm: &Assumptions) -> Option<Term> {
    let one = |f: &Term| -> Option<Term> {
        if matches!(assume::sign(f, asm), Sign::Pos | Sign::Zero | Sign::NonNeg) {
            return Some(f.clone());
        }
        match f {
            Term::Num(v) => Some(Term::Num(if num::sign(v) < 0 { -v.clone() } else { v.clone() })),
            Term::Pow(b, e) if b.as_rat().is_some_and(|v| num::sign(v) < 0) && assume::is_real(e, asm) => Some(pow(neg((**b).clone()), (**e).clone())),
            _ => None,
        }
    };
    match t {
        Term::Mul(v) => v.iter().map(one).collect::<Option<Vec<_>>>().map(mul),
        t => one(t),
    }
}

/// $\sum_{m\ge a}\sum_{n\ge b}t$。`asm` は両方の添字が整数で下の端以上という仮定
pub(crate) fn nested(t: &Term, outer: Index, inner: Index, asm: &Assumptions) -> Result<Term, Stop> {
    let why = match in_order(t, outer, inner) {
        Err(Stop::NotFound(why)) => why,
        r => return r,
    };
    let absolute = size(t, asm).ok_or(Stop::NotFound(why))?;
    let turned = in_order(&absolute, inner, outer);
    if absolute == *t {
        return turned;
    }
    match turned {
        // 絶対値の和が有限なので、順番を替えても同じ
        Ok(_) => in_order(t, inner, outer),
        Err(Stop::NotExist(_)) => Err(nf("絶対収束しないので、足す順番を替えられません")),
        e => e,
    }
}
