//! 「$(X,d)$ は距離空間」の下の、距離の 1 次の等式・不等式 $d(x,z)\le d(x,y)+d(y,z)$・$|d(x,z)-d(y,z)|\le d(x,y)$ と、
//! $d(x,y)=0\iff x=y$。
//!
//! 点の文字が $n$ 個の主張は、$n$ 点の擬距離（同じ点に 2 つの文字を置いたものも）の全部で調べればよい。擬距離の全体は錐で、
//! その端の半直線は、$n\le4$ なら「2 つの組に分け、別の組の点どうしだけ離す」もの、$n=5$ ならそれと完全 2 部グラフ $K_{2,3}$ の距離である
//! （$n\le5$ の距離の錐の、よく知られた結果）。1 次の不等式は、端の半直線の全部で成り立つときだけ、どの距離でも成り立つ。6 個以上は答えない

use std::collections::BTreeMap;

use super::fraction::Q;
use super::{name_of, said, tight, Page, Told};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel};

type Pair = (String, String);

/// 距離の 1 次式
#[derive(Clone, Debug, Default)]
struct Sum {
    parts: BTreeMap<Pair, Q>,
    fixed: Option<Q>,
}

impl Sum {
    fn number(q: Q) -> Sum {
        Sum { parts: BTreeMap::new(), fixed: Some(q) }
    }

    fn constant(&self) -> Q {
        self.fixed.unwrap_or(Q::ZERO)
    }

    fn plus(mut self, o: &Sum, k: Q) -> Option<Sum> {
        for (p, v) in &o.parts {
            let now = self.parts.get(p).copied().unwrap_or(Q::ZERO).add(v.mul(k)?)?;
            self.parts.insert(p.clone(), now);
        }
        self.fixed = Some(self.constant().add(o.constant().mul(k)?)?);
        self.parts.retain(|_, v| !v.is_zero());
        Some(self)
    }
}

/// 「(X,d) は距離空間」の、距離の名前
fn distance(line: &str) -> Option<String> {
    let (who, word) = said(line)?;
    let inner = tight(who);
    let (_, d) = inner.strip_prefix('(')?.strip_suffix(')')?.split_once(',')?;
    (word.ends_with("距離空間") && !word.contains('擬')).then(|| name_of(d))?
}

/// 点の文字
fn point(e: &Expr) -> Option<String> {
    if let Expr::Var(n) = e { Some(n.clone()) } else { None }
}

fn linear(e: &Expr, d: &str) -> Option<Sum> {
    Some(match e {
        Expr::Num(v) => Sum::number(Q::of(*v)?),
        Expr::Neg(a) => Sum::default().plus(&linear(a, d)?, Q::ONE.neg())?,
        Expr::Bin(BinOp::Add, a, b) => linear(a, d)?.plus(&linear(b, d)?, Q::ONE)?,
        Expr::Bin(BinOp::Sub, a, b) => linear(a, d)?.plus(&linear(b, d)?, Q::ONE.neg())?,
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (linear(a, d)?, linear(b, d)?);
            let (k, s) = if a.parts.is_empty() { (a.constant(), b) } else if b.parts.is_empty() { (b.constant(), a) } else { return None };
            Sum::default().plus(&s, k)?
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let b = linear(b, d)?;
            if !b.parts.is_empty() || b.constant().is_zero() {
                return None;
            }
            Sum::default().plus(&linear(a, d)?, Q::ONE.over(b.constant())?)?
        }
        Expr::Apply { name, primes: 0, args } if name == d => {
            let [x, y] = args.as_slice() else { return None };
            let (x, y) = (point(x)?, point(y)?);
            let mut s = Sum::number(Q::ZERO);
            if x != y {
                s.parts.insert(if x < y { (x, y) } else { (y, x) }, Q::ONE);
            }
            s
        }
        _ => return None,
    })
}

/// 点 `n` 個の擬距離の錐の、端の半直線（組の距離の表）
fn rays(n: usize) -> Vec<Vec<Vec<i128>>> {
    let table = |f: &dyn Fn(usize, usize) -> i128| (0..n).map(|a| (0..n).map(|b| if a == b { 0 } else { f(a, b) }).collect()).collect::<Vec<Vec<i128>>>();
    // 点 0 のある側を 0 にした、組分け
    let mut out: Vec<_> = (1u32..1 << (n - 1)).map(|m| table(&|a, b| i128::from((m << 1 >> a ^ m << 1 >> b) & 1))).collect();
    if n == 5 {
        for m in (0u32..32).filter(|m| m.count_ones() == 2) {
            out.push(table(&|a, b| if (m >> a ^ m >> b) & 1 == 1 { 1 } else { 2 }));
        }
    }
    out
}

/// 成り立たない距離の例
fn example(points: &[String], ray: &[Vec<i128>], scale: i128) -> String {
    let name = |n: &String| crate::expand::screen_name(n);
    let same: Vec<String> = (0..points.len()).flat_map(|a| (a + 1..points.len()).map(move |b| (a, b))).filter(|&(a, b)| ray[a][b] == 0).map(|(a, b)| format!("{} = {}", name(&points[a]), name(&points[b]))).collect();
    let far: Vec<String> = (0..points.len()).flat_map(|a| (a + 1..points.len()).map(move |b| (a, b))).filter(|&(a, b)| ray[a][b] != 0).map(|(a, b)| format!("d({}, {}) = {}", name(&points[a]), name(&points[b]), ray[a][b] * scale)).collect();
    same.into_iter().chain(far).collect::<Vec<_>>().join("、")
}

/// $s\ge0$（`strict` なら $s>0$）が、どの距離でも成り立つか。成り立たなければ、その例
fn holds(s: &Sum, strict: bool, points: &[String]) -> Option<Result<(), String>> {
    let c = s.constant();
    let all_same = || format!("{} が全部同じ点のとき", points.iter().map(|p| crate::expand::screen_name(p)).collect::<Vec<_>>().join("・"));
    if c.sign() < 0 || strict && c.is_zero() {
        return Some(Err(all_same()));
    }
    if points.len() < 2 {
        return Some(Ok(()));
    }
    for ray in rays(points.len()) {
        let mut v = Q::ZERO;
        for ((x, y), k) in &s.parts {
            let at = |n: &String| points.iter().position(|p| p == n);
            v = v.add(k.mul(Q::new(ray[at(x)?][at(y)?], 1)?)?)?;
        }
        if v.sign() < 0 {
            return Some(Err(example(points, &ray, c.over(v.neg())?.past())));
        }
    }
    Some(Ok(()))
}

/// 1 つの関係
fn link(a: &Expr, rel: Rel, b: &Expr, d: &str, points: &[String]) -> Option<Result<(), String>> {
    let (small, big, strict) = match rel {
        Rel::Le => (a, b, false),
        Rel::Lt => (a, b, true),
        Rel::Ge => (b, a, false),
        Rel::Gt => (b, a, true),
        Rel::Eq => {
            let gap = linear(b, d)?.plus(&linear(a, d)?, Q::ONE.neg())?;
            let back = Sum::default().plus(&gap, Q::ONE.neg())?;
            let one = holds(&gap, false, points)?;
            return if one.is_err() { Some(one) } else { holds(&back, false, points) };
        }
    };
    let big = linear(big, d)?;
    // |s| ≤ t は、s ≤ t と −s ≤ t
    let (small, both) = if let Expr::Call(Func::Abs, v) = small { (linear(v.first()?, d)?, true) } else { (linear(small, d)?, false) };
    let first = holds(&big.clone().plus(&small, Q::ONE.neg())?, strict, points)?;
    if first.is_err() || !both {
        return Some(first);
    }
    holds(&big.plus(&small, Q::ONE)?, strict, points)
}

/// $d(x,y)=0$・$x=y$・$x\ne y$・$d(x,y)>0$ を、「2 点が同じ」（真）かその否定（偽）に
fn same(f: &Formula, d: &str, pair: &mut Option<Pair>) -> Option<bool> {
    let mut two = |x: String, y: String| {
        let p = if x < y { (x, y) } else { (y, x) };
        (p.0 != p.1 && pair.as_ref().is_none_or(|q| *q == p)).then(|| *pair = Some(p))
    };
    let apart = |e: &Expr| if let Expr::Apply { name, primes: 0, args } = e { (name == d && args.len() == 2).then(|| Some((point(&args[0])?, point(&args[1])?)))? } else { None };
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    match f {
        Formula::Chain(c) => {
            let ([a, b], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
            if let (Some((x, y)), true) = (apart(a), zero(b)) {
                two(x, y)?;
                return match rel {
                    Rel::Eq | Rel::Le => Some(true),
                    Rel::Gt => Some(false),
                    _ => None,
                };
            }
            two(point(a)?, point(b)?)?;
            (*rel == Rel::Eq).then_some(true)
        }
        Formula::Ne(a, b) => {
            let (x, y) = if let (Some(p), true) = (apart(a), zero(b)) { p } else { (point(a)?, point(b)?) };
            two(x, y)?;
            Some(false)
        }
        _ => None,
    }
}

pub(super) fn read(own: &str, page: &Page) -> Option<Told> {
    let d = page.lines.iter().find_map(|l| distance(l))?;
    let t = tight(own);
    if page.settled(&d) || !t.contains(&format!("{d}(")) || t.contains(['⦃', '⟦', '∈', ';', '\'', '→', 'は']) {
        return None;
    }
    let notes = vec![format!("上の行を条件に、どの距離空間でもと読みました")];
    let yes = |why: &str| Some(Told { kind: format!("成り立つ（真）。{why}"), notes: notes.clone() });
    let no = |at: String| Some(Told { kind: format!("成り立たない（偽）。反例: {at}"), notes: notes.clone() });
    match crate::parser::parse_formula(own, std::slice::from_ref(&d)).ok()? {
        Formula::Chain(c) => {
            let mut points: Vec<String> = Vec::new();
            let mut known = true;
            c.exprs.iter().for_each(|e| {
                e.rewrite(&|_| None);
                let mut all = Vec::new();
                e.collect_vars(&mut all);
                all.into_iter().filter(|n| *n != d).for_each(|n| if !points.contains(&n) { points.push(n) });
            });
            known &= points.len() <= 5 && !points.iter().any(|p| page.decided(p));
            if !known || points.is_empty() {
                return None;
            }
            for (k, rel) in c.rels.iter().enumerate() {
                if let Err(at) = link(&c.exprs[k], *rel, &c.exprs[k + 1], &d, &points)? {
                    return no(at);
                }
            }
            yes("距離の決まり（0 以上・対称・三角不等式）から出ます")
        }
        Formula::Implies(a, b) => {
            let mut pair = None;
            let (a, b) = (same(&a, &d, &mut pair)?, same(&b, &d, &mut pair)?);
            let (x, y) = pair.map(|p| (crate::expand::screen_name(&p.0), crate::expand::screen_name(&p.1)))?;
            if a == b { yes("距離が 0 になるのは、同じ点のときだけです") } else { no(if a { format!("{x} = {y}") } else { format!("{x} ≠ {y}、d({x}, {y}) = 1") }) }
        }
        Formula::Iff(a, b) => {
            let mut pair = None;
            let (a, b) = (same(&a, &d, &mut pair)?, same(&b, &d, &mut pair)?);
            let (x, y) = pair.map(|p| (crate::expand::screen_name(&p.0), crate::expand::screen_name(&p.1)))?;
            if a == b { yes("距離が 0 になるのは、同じ点のときだけです") } else { no(format!("{x} = {y}")) }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(t: &str) -> Option<bool> {
        let params = crate::eval::Params::new();
        let page = Page { lines: vec!["(X,d) は距離空間"], params: &params };
        read(t, &page).map(|t| t.kind.starts_with("成り立つ（真）"))
    }

    #[test]
    fn distances() {
        for t in ["d(x,z)<=d(x,y)+d(y,z)", "d(x,y)=d(y,x)", "d(x,y)>=0", "d(x,x)=0", "abs(d(x,z)-d(y,z))<=d(x,y)", "abs(d(x,y)-d(z,w))<=d(x,z)+d(y,w)", "2d(p,q)<=d(p,r)+d(r,q)+d(p,s)+d(s,q)", "d(a,c)<=d(a,b)+d(b,c)+1", "d(x,y)=0⇔x=y", "x≠y⇒d(x,y)>0"] {
            assert_eq!(told(t), Some(true), "{t}");
        }
        for t in ["d(x,z)=d(x,y)+d(y,z)", "d(x,z)>=d(x,y)+d(y,z)", "d(x,y)>0", "d(x,z)<d(x,y)+d(y,z)", "d(x,y)<=1", "abs(d(x,y)-d(z,w))<=d(x,z)", "d(x,y)=0⇔x≠y", "x=y⇒d(x,y)>0", "d(a,b)+d(c,x)<=d(a,c)+d(b,x)"] {
            assert_eq!(told(t), Some(false), "{t}");
        }
        for t in ["d(x,y)^(2)<=d(x,z)", "d(x,y)<=r", "y=x^(2)", "abs(d(x,y))>=1"] {
            assert_eq!(told(t), None, "{t}");
        }
    }

    /// 5 点の端の半直線は、どれも三角不等式を満たす
    #[test]
    fn rays_are_distances() {
        for n in 2..=5 {
            for r in rays(n) {
                assert!((0..n).all(|a| (0..n).all(|b| (0..n).all(|c| r[a][b] <= r[a][c] + r[c][b]))));
            }
        }
        assert_eq!(rays(5).len(), 25);
    }
}
