//! ペル方程式 $\exists x,y\ x^2-dy^2=N$（d は平方でない正の整数）。
//!
//! $\sqrt d$ の連分数は周期を持ち、その周期の終わりの近似分数 $\frac pq$ が $p^2-dq^2=\pm1$ を満たす。だから
//!
//! - $N=1$: 解はいつもある（最小の解は連分数から）
//! - ほかの N: 最小の解 $(u,v)$ を何度か掛けると、どの解も $0\le y\le\sqrt{\frac{|N|(u\pm1)}{2d}}$ の範囲に来るので、その範囲を全部調べる
//!   （$N>0$ なら −、$N<0$ なら ＋）
//!
//! 最小の解の文 $\min\{x\in\mathbb N\mid\exists y\in\mathbb N\ x^2-dy^2=N\}=c$ も同じ範囲を調べて決める（[`least`]）。
//!
//! 自然数を動く文でも、解に $(u,v)$ を掛けていけば x も y も正になるので、あるかどうかは整数のときと同じ

use crate::eval::Params;
use crate::exact::num::{exact_root, Int};
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

pub(super) const WHY: &str = "√d の連分数の周期から、x² − d y² = 1 の最小の解を求めて確かめた";
/// 調べる y の数の目安
const MOST: i64 = 3_000_000;

/// 2 つの文字の 2 次式 $ax^2+by^2+c$ の係数（ほかの項があれば None）
fn read(e: &Expr, x: &str, y: &str, params: &Params) -> Option<[i128; 3]> {
    let add = |a: [i128; 3], b: [i128; 3], s: i128| Some([a[0].checked_add(b[0].checked_mul(s)?)?, a[1].checked_add(b[1].checked_mul(s)?)?, a[2].checked_add(b[2].checked_mul(s)?)?]);
    let fixed = |e: &Expr| !e.uses_var(x) && !e.uses_var(y);
    if fixed(e) {
        return super::residues::exact(e, params).filter(|q| q.1 == 1).map(|q| [0, 0, q.0]);
    }
    match e {
        Expr::Neg(a) => add([0; 3], read(a, x, y, params)?, -1),
        Expr::Bin(BinOp::Add, a, b) => add(read(a, x, y, params)?, read(b, x, y, params)?, 1),
        Expr::Bin(BinOp::Sub, a, b) => add(read(a, x, y, params)?, read(b, x, y, params)?, -1),
        Expr::Bin(BinOp::Mul, a, b) if fixed(a) => add([0; 3], read(b, x, y, params)?, super::residues::exact(a, params).filter(|q| q.1 == 1)?.0),
        Expr::Bin(BinOp::Pow, a, k) if **k == Expr::Num(2.0) => match &**a {
            Expr::Var(v) if v == x => Some([1, 0, 0]),
            Expr::Var(v) if v == y => Some([0, 1, 0]),
            _ => None,
        },
        _ => None,
    }
}

/// $u^2-dv^2=1$ の最小の解
fn first(d: i64) -> Option<(Int, Int)> {
    let a0 = i64::try_from(root(&Int::from(d))).ok()?;
    let (mut m, mut q, mut a) = (0i64, 1i64, a0);
    let (mut p0, mut p1) = (Int::ONE, Int::from(a0));
    let (mut q0, mut q1) = (Int::ZERO, Int::ONE);
    let big = Int::from(d);
    for _ in 0..200_000 {
        if &p1 * &p1 - &big * &q1 * &q1 == Int::ONE {
            return Some((p1, q1));
        }
        m = a * q - m;
        q = (d - m * m) / q;
        a = (a0 + m) / q;
        let (p, r) = (Int::from(a) * &p1 + &p0, Int::from(a) * &q1 + &q0);
        (p0, p1, q0, q1) = (p1, p, q1, r);
    }
    None
}

/// $\lfloor\sqrt n\rfloor$
fn root(n: &Int) -> Int {
    if *n < Int::from(2) {
        return n.clone();
    }
    // ニュートン法。根より大きい数から始めると、下がっていって根で止まる
    let mut x = Int::ONE << (n.to_string().len() * 2 + 1);
    loop {
        let y = (&x + n / &x) / Int::from(2);
        if y >= x {
            return x;
        }
        x = y;
    }
}

/// 範囲が整数の全体か自然数なら、自然数か
fn natural(s: Option<&SetE>) -> Option<bool> {
    match s? {
        SetE::Numbers('ℤ') => Some(false),
        SetE::Numbers('ℕ') => Some(true),
        _ => None,
    }
}

pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    let Formula::Quant { exists: true, var: x, range: r, body } = f else { return None };
    let Formula::Quant { exists: true, var: y, range: s, body } = &**body else { return None };
    let positive = (natural(r.as_deref())?, natural(s.as_deref())?);
    let Formula::Chain(c) = &**body else { return None };
    let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let mut k = read(&crate::diff::sub(l.clone(), r.clone()), x, y, params)?;
    if k[0] < 0 {
        k = k.map(|v| -v);
    }
    // y² − d x² の向きなら、x と y を入れ替える
    let (turned, d) = match k {
        [1, b, _] if b < 0 => (false, -b),
        [a, -1, _] if a > 0 => (true, a),
        _ => return None,
    };
    let n = if turned { k[2] } else { -k[2] };
    let d = i64::try_from(d).ok().filter(|d| *d < 1 << 40)?;
    if exact_root(&Int::from(d), 2).is_some() || n == 0 {
        return None;
    }
    let (u, v) = first(d)?;
    let show = |a: Int, b: Int| {
        let (a, b) = if turned { (b, a) } else { (a, b) };
        Some((true, vec![(x.clone(), format!("= {a}")), (y.clone(), format!("= {b}"))]))
    };
    if n == 1 {
        return show(u, v);
    }
    let size = Int::from(i64::try_from(n.abs()).ok()?);
    let off = if n > 0 { &u - Int::ONE } else { &u + Int::ONE };
    let last = i64::try_from(root(&(&size * off / (Int::from(2) * Int::from(d))))).ok().filter(|l| *l <= MOST)? + 1;
    let n = Int::from(i64::try_from(n).ok()?);
    for b in 0..=last {
        let b = Int::from(b);
        let square = Int::from(d) * &b * &b + &n;
        if square < Int::ZERO {
            continue;
        }
        let a = root(&square);
        if &a * &a != square {
            continue;
        }
        let (mut a, mut b) = (a, b);
        // どちらも正の解に
        if (positive.0 || positive.1) && (a == Int::ZERO || b == Int::ZERO) {
            (a, b) = (&u * &a + Int::from(d) * &v * &b, &v * &a + &u * &b);
        }
        return show(a, b);
    }
    Some((false, Vec::new()))
}

/// どちらも正の、最小の解（x が最小の解は、y も最小）。解が無ければ `Some(None)`
fn smallest(d: i64, n: i64) -> Option<Option<(Int, Int)>> {
    let (u, v) = first(d)?;
    if n == 1 {
        return Some(Some((u, v)));
    }
    let (size, n, big) = (Int::from(n.abs()), Int::from(n), Int::from(d));
    let off = if n > Int::ZERO { &u - Int::ONE } else { &u + Int::ONE };
    let last = i64::try_from(root(&(&size * off / (Int::from(2) * &big)))).ok().filter(|l| *l <= MOST)? + 1;
    let mut best: Option<(Int, Int)> = None;
    for b in 0..=last {
        let b = Int::from(b);
        let square = &big * &b * &b + &n;
        if square < Int::ZERO {
            continue;
        }
        let a = root(&square);
        if &a * &a != square {
            continue;
        }
        // 0 のある解の類は、(u, v) を 1 回掛けたものが、正の解の最小
        let at = if a == Int::ZERO || b == Int::ZERO { (&u * &a + &big * &v * &b, &v * &a + &u * &b) } else { (a, b) };
        if best.as_ref().is_none_or(|o| at.0 < o.0) {
            best = Some(at);
        }
    }
    Some(best)
}

/// $\min\{x\in\mathbb N\mid\exists y\in\mathbb N\ x^2-dy^2=N\}=c$ の真偽
pub(super) fn least(set: &SetE, goal: &Expr, params: &Params) -> Option<bool> {
    let SetE::Builder { point: Expr::Var(x), cond } = set else { return None };
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let own = parts.iter().position(|p| matches!(p, Formula::In(Expr::Var(n), SetE::Numbers('ℕ')) if n == x))?;
    parts.remove(own);
    let [Formula::Quant { exists: true, var: y, range: Some(r), body }] = parts.as_slice() else { return None };
    let Formula::Chain(c) = &**body else { return None };
    let ([l, right], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    matches!(**r, SetE::Numbers('ℕ')).then_some(())?;
    let mut k = read(&crate::diff::sub(l.clone(), right.clone()), x, y, params)?;
    if k[0] < 0 {
        k = k.map(|v| -v);
    }
    let (turned, d) = match k {
        [1, b, _] if b < 0 => (false, -b),
        [a, -1, _] if a > 0 => (true, a),
        _ => return None,
    };
    let n = i64::try_from(if turned { k[2] } else { -k[2] }).ok().filter(|n| *n != 0)?;
    let d = i64::try_from(d).ok().filter(|d| *d < 1 << 40)?;
    if exact_root(&Int::from(d), 2).is_some() {
        return None;
    }
    let goal = super::residues::exact(goal, params)?;
    let found = smallest(d, n)?.map(|(a, b)| if turned { b } else { a });
    Some(goal.1 == 1 && found == Some(Int::from(goal.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_square_roots() {
        for n in 0..2_000i64 {
            let r = root(&Int::from(n));
            assert!(&r * &r <= Int::from(n) && (&r + Int::ONE) * (&r + Int::ONE) > Int::from(n), "{n}: {r}");
        }
        assert_eq!(root(&(Int::from(10).pow(40) - Int::ONE)), Int::from(10).pow(20) - Int::ONE);
    }

    #[test]
    fn smallest_positive_solutions() {
        let at = |d, n| smallest(d, n).unwrap().map(|(a, b)| (a.to_string(), b.to_string()));
        let two = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        assert_eq!(at(3, 1), two("2", "1"));
        assert_eq!(at(61, 1), two("1766319049", "226153980"));
        assert_eq!(at(2, -1), two("1", "1"));
        // x² − 2y² = 4 の最小は (6, 4)、x² − 2y² = 7 は (3, 1)
        assert_eq!(at(2, 4), two("6", "4"));
        assert_eq!(at(2, 7), two("3", "1"));
        assert_eq!(at(3, -1), None);
        // 小さい d・N を、1 つずつ探した答えと比べる
        for d in [2i64, 3, 5, 6, 7, 8, 10] {
            for n in (-12i64..=12).filter(|n| *n != 0) {
                let slow = (1..400i64).find_map(|b| (1..1300i64).find(|a| a * a - d * b * b == n).map(|a| (a.to_string(), b.to_string())));
                assert_eq!(at(d, n), slow, "{d} {n}");
            }
        }
    }

    fn truth(text: &str) -> Option<(bool, String)> {
        let f = crate::parser::parse_formula(text, &[]).unwrap_or_else(|e| panic!("{text}: {}", e.message));
        decide(&f, &Params::new()).map(|d| (d.0, d.1.into_iter().map(|p| p.1).collect::<String>()))
    }

    #[test]
    fn least_solutions() {
        let row = |t: &str| truth(&format!("@exists(x∈ℕ) @exists(y∈ℕ) {t}"));
        assert_eq!(row("x^(2)-61y^(2)=1"), Some((true, "= 1766319049= 226153980".into())));
        assert_eq!(row("x^(2)-2y^(2)=1"), Some((true, "= 3= 2".into())));
        assert_eq!(row("x^(2)-3y^(2)=-1"), Some((false, String::new())));
        assert_eq!(row("x^(2)-5y^(2)=-1"), Some((true, "= 2= 1".into())));
        assert_eq!(row("x^(2)-7y^(2)=2"), Some((true, "= 3= 1".into())));
        assert_eq!(row("x^(2)-7y^(2)=3"), Some((false, String::new())));
        // y の側が正のとき・平方の d は、この道の相手でない
        assert_eq!(row("3x^(2)-y^(2)=-1"), Some((true, "= 1= 2".into())));
        assert_eq!(row("x^(2)-4y^(2)=1"), None);
        assert_eq!(row("x^(2)+3y^(2)=7"), None);
    }
}
