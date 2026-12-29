//! 整数の 1 次の連立 $\exists x,k,l\in\mathbb Z\,(x=2+6k\land x=1+9l)$・$\exists x\in\mathbb Z\,(4x\equiv2\pmod6\land x\equiv1\pmod5)$ を解く（検算 qa9）。
//!
//! 合同 $u\equiv0\pmod m$ は、新しい文字を足して $u=mt$ に。係数の行列を、文字の整数の付け替え（行列式 $\pm1$ の列の操作）で下三角にすると、
//! 上から順に、割り切れるかだけで解があるかが決まる。解があれば 1 つ返す。解が無限個あっても、点を並べずに決まる

use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// $Ax=b$ の整数の解。`None` は桁あふれ、`Some(None)` は解が無い
fn solve(mut a: Vec<Vec<i128>>, b: &[i128], n: usize) -> Option<Option<Vec<i128>>> {
    // 列の操作を覚える: x = U y
    let mut u: Vec<Vec<i128>> = (0..n).map(|i| (0..n).map(|j| i128::from(i == j)).collect()).collect();
    let mut y = vec![0i128; n];
    let mut p = 0;
    for (r, want) in b.iter().enumerate() {
        // p 列目から右の、この行の数を、1 つを残して 0 に
        loop {
            let least = (p..n).filter(|j| a[r][*j] != 0).min_by_key(|j| a[r][*j].abs());
            let Some(k) = least else { break };
            a.iter_mut().chain(u.iter_mut()).for_each(|row| row.swap(p, k));
            let mut done = true;
            for j in p + 1..n {
                let q = a[r][j].div_euclid(a[r][p]);
                if q != 0 {
                    for row in a.iter_mut().chain(u.iter_mut()) {
                        row[j] = row[j].checked_sub(q.checked_mul(row[p])?)?;
                    }
                }
                done &= a[r][j] == 0;
            }
            if done {
                break;
            }
        }
        let known = (0..p).try_fold(0i128, |s, j| s.checked_add(a[r][j].checked_mul(y[j])?))?;
        let rest = want.checked_sub(known)?;
        if p < n && a[r][p] != 0 {
            if rest % a[r][p] != 0 {
                return Some(None);
            }
            y[p] = rest / a[r][p];
            p += 1;
        } else if rest != 0 {
            return Some(None);
        }
    }
    u.iter().map(|row| row.iter().zip(&y).try_fold(0i128, |s, (c, v)| s.checked_add(c.checked_mul(*v)?))).collect::<Option<Vec<_>>>().map(Some)
}

/// 整数を動かす 1 次の等式と合同だけの条件の、解の例（無ければ `Some(None)`）。ほかの条件があれば None
pub(super) fn decide(cond: &Formula, vars: &[String]) -> Option<Option<Vec<i128>>> {
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let params = crate::expand::sliders();
    let value = |n: &str| params.get(n).filter(|v| v.im == 0.0).map(|v| v.re);
    // 係数・法・定数
    let mut rows: Vec<(Vec<i128>, i128, i128)> = Vec::new();
    for f in &parts {
        match f {
            Formula::True => {}
            Formula::In(Expr::Var(v), SetE::Numbers('ℤ')) if vars.contains(v) => {}
            Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq) => {
                for w in c.exprs.windows(2) {
                    let (e, m) = match (&w[0], &w[1]) {
                        (Expr::Call(Func::Mod, a), Expr::Num(0.0)) | (Expr::Num(0.0), Expr::Call(Func::Mod, a)) if a.len() == 2 => {
                            let (c, m) = crate::integer_bounds::linear(&a[1], vars, &value)?;
                            if c.iter().any(|c| *c != 0) || m == 0 {
                                return None;
                            }
                            (a[0].clone(), m)
                        }
                        (l, r) => (Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone())), 0),
                    };
                    let e = crate::expand::expand(&e, &params).ok()?;
                    let (c, k) = crate::integer_bounds::linear(&e, vars, &value)?;
                    rows.push((c, m, k));
                }
            }
            _ => return None,
        }
    }
    if rows.is_empty() {
        return None;
    }
    let moved = rows.iter().filter(|r| r.1 != 0).count();
    let n = vars.len() + moved;
    let mut next = vars.len();
    let mut a = Vec::new();
    for (c, m, _) in &rows {
        let mut row = c.clone();
        row.resize(n, 0);
        if *m != 0 {
            row[next] = *m;
            next += 1;
        }
        a.push(row);
    }
    let b: Vec<i128> = rows.iter().map(|r| -r.2).collect();
    solve(a, &b, n).map(|p| p.map(|mut p| { p.truncate(vars.len()); p }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solved(a: &[&[i128]], b: &[i128]) -> bool {
        let n = a[0].len();
        match solve(a.iter().map(|r| r.to_vec()).collect(), b, n).unwrap() {
            Some(x) => {
                a.iter().zip(b).for_each(|(r, b)| assert_eq!(r.iter().zip(&x).map(|(p, q)| p * q).sum::<i128>(), *b, "{a:?} {x:?}"));
                true
            }
            None => false,
        }
    }

    #[test]
    fn integer_systems() {
        // x = 2 + 6k = 1 + 9l は gcd(6, 9) = 3 ∤ 1、x = 2 + 6k = 5 + 9l は 3 ∣ 3
        assert!(!solved(&[&[1, -6, 0], &[1, 0, -9]], &[2, 1]));
        assert!(solved(&[&[1, -6, 0], &[1, 0, -9]], &[2, 5]));
        // x + y = 5, x − y = 2 は 2x = 7
        assert!(!solved(&[&[1, 1], &[1, -1]], &[5, 2]));
        assert!(solved(&[&[1, 1], &[1, -1]], &[5, 3]));
        assert!(solved(&[&[6, 10, 15]], &[1]));
        assert!(!solved(&[&[6, 10, 14]], &[1]));
        // 同じ式が 2 つ・食い違う 2 つ
        assert!(solved(&[&[2, 4], &[1, 2]], &[6, 3]));
        assert!(!solved(&[&[2, 4], &[1, 2]], &[6, 4]));
        assert!(!solved(&[&[0, 0]], &[1]));
    }
}
