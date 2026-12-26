//! 有限の環・体の元を動く和と積 $\sum_{x\in\mathbb F_4}x$・$\prod_{x\in\mathbb F_9^\times}x$・$\sum_{x\in K,\,x\ne0}x^{-1}$（文書 44）。
//!
//! 定義のまま、元を 1 つずつ入れて、環の中で足す・掛ける。元の個数が素数の冪 $q=p^n$ の体 $\mathbb F_q$ は、$\mathbb F_p[\alpha]/(f)$
//! （$f$ はいちばん小さい既約な $n$ 次式。[`galois`]）で計算する。既約な式のどれを選んでも同じ体になるので、$\mathbb F_p$ に入る値は選び方に依らない。

use std::rc::Rc;

use super::eval::{whole, Cx, Env, Res, Stop, Subset, Val};
use super::ring::{digits, factor, is_prime, Kind, Ring};
use super::syntax::Node;

/// 体の元に使う、利用者の文に出てこない文字
const LETTER: &str = "α";
/// 作る体の元の個数の上限
const MOST: u64 = 1 << 20;

/// 元が $q=p^n$ 個（$n\ge2$）の体。$q$ が素数の冪でなければ None
pub(super) fn galois(q: u64) -> Option<Ring> {
    if !(4..=MOST).contains(&q) {
        return None;
    }
    let p = (2..).take_while(|d| d * d <= q).find(|d| q % d == 0).filter(|p| is_prime(*p))?;
    let mut n = 0;
    let mut rest = q;
    while rest % p == 0 {
        rest /= p;
        n += 1;
    }
    if rest != 1 {
        return None;
    }
    // αⁿ + (n − 1 次以下) を小さい順に
    let f = (0..q).map(|low| { let mut f = digits(low, p); f.resize(n, 0); f.push(1); f }).find(|f| factor(f, p, 1 << 40).is_some_and(|v| v.len() == 1 && v[0].1 == 1))?;
    Ring::poly(p, &f, LETTER).map(|r| Ring { field: true, ..r })
}

/// 𝔽_q を作った式の説明（$\mathbb F_q$ と書いた体だけ）
pub(super) fn built(r: &Ring) -> Option<String> {
    if !r.field || !matches!(r.kind, Kind::Poly { .. }) {
        return None;
    }
    let base = Ring { field: false, ..r.clone() };
    Some(format!("{} は {} として計算しています（割る既約な式のどれを選んでも、同じ体になる）", r.name(), base.name()))
}

/// 和・積の答えの文: 素体の元なら数で（$-1$ も）
pub(super) fn told(r: &Ring, a: u64) -> Option<String> {
    let Kind::Poly { p, .. } = &r.kind else { return None };
    Some(match a {
        1 if *p == 2 => "1（標数 2 なので −1 = 1）".into(),
        a if a + 1 == *p => format!("−1（= {a}）"),
        a if a < *p => a.to_string(),
        _ => return None,
    })
}

/// 動く文字の組と、その範囲
struct Run {
    names: Vec<String>,
    pair: bool,
    over: Subset,
}

fn letters(n: &Node, vars: &[String]) -> Option<(Vec<String>, bool)> {
    let one = |n: &Node| match n {
        Node::Name(v) if vars.contains(v) => Some(v.clone()),
        _ => None,
    };
    match n {
        Node::Paren(v) if v.len() > 1 => v.iter().map(one).collect::<Option<Vec<_>>>().map(|v| (v, true)),
        n => one(n).map(|v| (vec![v], false)),
    }
}

/// 動く範囲の集合。$\mathbb F_q$（$q$ は素数の冪）は、和・積の範囲でだけ読む
fn range(cx: &Cx, n: &Node, env: &mut Env) -> Res<Subset> {
    let field = |n: &Node, env: &mut Env| -> Res<Option<Rc<Ring>>> {
        let Node::Field(q) = n else { return Ok(None) };
        let Ok(q) = u64::try_from(cx.integer(q, env)?) else { return Ok(None) };
        if q < 2 || is_prime(q) {
            return Ok(None);
        }
        match galois(q) {
            Some(r) => Ok(Some(Rc::new(r))),
            None if q > MOST => Err(Stop::Say(format!("元が {q} 個の体は、大きすぎて 1 つずつ足せません"))),
            None => Err(Stop::Say(format!("元がちょうど {q} 個の体はありません（有限の体の元の個数は、素数の冪 pⁿ だけ。{q} で割った余りの環は ℤ/{q}ℤ と書いてください）"))),
        }
    };
    match n {
        Node::Units(a) => {
            if let Some(r) = field(a, env)? {
                let all = whole(&r, 1)?;
                return Ok(Subset { members: Rc::new(all.members.iter().copied().filter(|a| *a != 0).collect()), ..all });
            }
        }
        Node::Pow(a, k) => {
            if let Some(r) = field(a, env)? {
                let k = u32::try_from(cx.integer(k, env)?).ok().filter(|k| (1..=3).contains(k)).ok_or(Stop::Not)?;
                return whole(&r, k);
            }
        }
        n => {
            if let Some(r) = field(n, env)? {
                return whole(&r, 1);
            }
        }
    }
    match cx.eval(n, env)? {
        Val::Ring(r) => whole(&r, 1),
        Val::Set(s) => Ok(s),
        _ => Err(Stop::Not),
    }
}

/// `@sumset(x; x∈K, 条件) 中身`
pub(super) fn fold(cx: &Cx, sum: bool, vars: &[String], conds: &[Node], body: &Node, env: &mut Env) -> Res<Val> {
    let (mut runs, mut filters): (Vec<Run>, Vec<&Node>) = (Vec::new(), Vec::new());
    // x, y ∈ K の、∈ の前に並んだ文字
    let mut waiting: Vec<String> = Vec::new();
    for c in conds {
        match c {
            Node::Rel(sides, signs) if signs.as_slice() == ['∈'] && letters(&sides[0], vars).is_some_and(|(v, _)| !runs.iter().any(|r| r.names.iter().any(|n| v.contains(n)))) => {
                let (names, pair) = letters(&sides[0], vars).ok_or(Stop::Not)?;
                let over = range(cx, &sides[1], env)?;
                if over.arity as usize != if pair { names.len() } else { 1 } {
                    return Err(Stop::Not);
                }
                for n in waiting.drain(..) {
                    runs.push(Run { names: vec![n], pair: false, over: over.clone() });
                }
                runs.push(Run { names, pair, over });
            }
            Node::Name(v) if vars.contains(v) => waiting.push(v.clone()),
            c => filters.push(c),
        }
    }
    let covered = |v: &String| runs.iter().any(|r| r.names.contains(v));
    let Some(ring) = runs.first().map(|r| r.over.ring.clone()).filter(|_| waiting.is_empty() && vars.iter().all(covered)) else { return Err(Stop::Not) };
    if runs.iter().any(|r| *r.over.ring != *ring) {
        return Err(Stop::Say("和・積の文字は、同じ環の中を動かしてください".into()));
    }
    let mut total = if sum { 0 } else { ring.one() };
    let from = env.len();
    let done = step(cx, &runs, &filters, body, env, &mut |v| {
        let a = match v {
            Val::Int(k) => ring.int(k),
            Val::El(r, a) if *r == *ring => a,
            _ => return Err(Stop::Not),
        };
        total = if sum { ring.add(total, a) } else { ring.mul(total, a) };
        Ok(())
    });
    env.truncate(from);
    match done {
        Err(Stop::Not) if matches!(ring.kind, Kind::Poly { .. }) => Err(Stop::Say(format!("{} の元を動く{}の中身は、その体の中の計算（和・差・積・商・整数の累乗）で書いてください", ring.name(), if sum { "和" } else { "積" }))),
        Err(e) => Err(e),
        Ok(()) => {
            cx.touched.set(true);
            if let Some(how) = built(&ring) {
                let mut why = cx.reasons.borrow_mut();
                if !why.contains(&how) {
                    why.push(how);
                }
            }
            Ok(Val::El(ring, total))
        }
    }
}

fn step(cx: &Cx, runs: &[Run], filters: &[&Node], body: &Node, env: &mut Env, add: &mut dyn FnMut(Val) -> Res<()>) -> Res<()> {
    let Some((run, rest)) = runs.split_first() else {
        for f in filters {
            if !cx.truth(f, env)? {
                return Ok(());
            }
        }
        return add(cx.eval(body, env)?);
    };
    for code in run.over.members.iter() {
        let from = env.len();
        if run.pair {
            for (n, a) in run.names.iter().zip(run.over.parts(*code)) {
                env.push((n.clone(), Val::El(Rc::new((*run.over.ring).clone()), a)));
            }
        } else {
            env.push((run.names[0].clone(), run.over.value(*code)));
        }
        let r = step(cx, rest, filters, body, env, add);
        env.truncate(from);
        r?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_with_prime_power_order() {
        for (q, name) in [(4, "𝔽₂[α]/(α² + α + 1)"), (8, "𝔽₂[α]/(α³ + α + 1)"), (9, "𝔽₃[α]/(α² + 1)")] {
            let r = galois(q).unwrap();
            assert_eq!((r.order, r.non_unit()), (q, None));
            assert_eq!(Ring { field: false, ..r }.name(), name);
        }
        for q in [1, 2, 3, 5, 6, 12, 36] {
            assert!(galois(q).is_none(), "{q}");
        }
    }
}
