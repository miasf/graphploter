//! 平面・空間の集合が連結か。条件の形から正確に言えるものだけ:
//!
//! - 2 次以下の式 1 つの条件 $p\ \square\ 0$: 平方完成で $\sum u_i^2-\sum v_j^2+c$ に直した、正・負の平方の個数と定数項だけで決まる。
//!   $u^2-v^2>1$・$=1$ は 2 つの部分、$u^2-v^2<1$・$x^2+y^2>1$ は 1 つ。1 次の項が残れば（放物線・半平面）1 つ
//! - 凸な条件（半正定値の 2 次式 ≤ 数・1 次式）の「かつ」: 凸集合なので連結

use crate::exact::mpoly::MPoly;
use crate::exact::num::{sign, Rat};
use crate::logic::{components, Lit, Op};
use crate::parser::{Expr, SetE};
use crate::views::setmath::shape;

/// 平方完成した 2 次式
struct Normal {
    /// 正の平方・負の平方の個数
    plus: usize,
    minus: usize,
    /// 平方の無い方向に、1 次の項が残るか
    slope: bool,
    constant: Rat,
}

fn normal(p: &MPoly) -> Option<Normal> {
    let n = p.n;
    let mut a = vec![vec![Rat::ZERO; n]; n];
    let mut b = vec![Rat::ZERO; n];
    let mut constant = Rat::ZERO;
    let half = Rat::ONE / Rat::from(2);
    for (e, c) in &p.t {
        let at: Vec<usize> = e.iter().enumerate().flat_map(|(i, k)| std::iter::repeat_n(i, *k as usize)).collect();
        match at.as_slice() {
            [] => constant = c.clone(),
            [i] => b[*i] = c.clone(),
            [i, j] if i == j => a[*i][*i] = c.clone(),
            [i, j] => {
                a[*i][*j] = c.clone() * &half;
                a[*j][*i] = a[*i][*j].clone();
            }
            _ => return None,
        }
    }
    let mut left: Vec<usize> = (0..n).collect();
    let (mut plus, mut minus) = (0, 0);
    loop {
        if let Some(i) = left.iter().copied().find(|&i| !a[i][i].is_zero()) {
            let d = a[i][i].clone();
            if sign(&d) > 0 { plus += 1 } else { minus += 1 }
            left.retain(|k| *k != i);
            for &j in &left {
                for &k in &left {
                    let cut = a[i][j].clone() * &a[i][k] / &d;
                    a[j][k] -= cut;
                }
                let cut = a[i][j].clone() * &b[i] / &d;
                b[j] -= cut;
            }
            constant -= b[i].clone() * &b[i] / (Rat::from(4) * d);
            continue;
        }
        // 平方の無い積 xy は、x = x′ + y と置いて平方を作る
        let pair = left.iter().flat_map(|&i| left.iter().map(move |&j| (i, j))).find(|&(i, j)| i != j && !a[i][j].is_zero());
        let Some((i, j)) = pair else { break };
        for k in 0..n {
            let v = a[i][k].clone();
            a[j][k] += v;
        }
        for row in a.iter_mut() {
            let v = row[i].clone();
            row[j] += v;
        }
        let v = b[i].clone();
        b[j] += v;
    }
    Some(Normal { plus, minus, slope: left.iter().any(|&i| !b[i].is_zero()), constant })
}

/// $\sum_{i\le p}u_i^2-\sum_{j\le q}v_j^2>c$（`shut` なら $\ge$）のつながった部分の個数
fn beyond(p: usize, c: &Rat, shut: bool) -> usize {
    match (p, sign(c)) {
        (_, -1) => 1,
        (0, 0) => usize::from(shut),
        (0, _) => 0,
        (_, 0) if shut => 1,
        (1, _) => 2,
        _ => 1,
    }
}

/// 条件 $p\ \square\ 0$ の集合の、つながった部分の個数
fn pieces(f: &Normal, op: Op) -> usize {
    let turned = -f.constant.clone();
    // p < 0 は −p > 0
    let below = |shut| if f.slope { 1 } else { beyond(f.minus, &f.constant, shut) };
    let above = |shut| if f.slope { 1 } else { beyond(f.plus, &turned, shut) };
    match op {
        Op::Lt => below(false),
        Op::Le => below(true),
        Op::Ne => below(false) + above(false),
        Op::Eq if f.slope || f.constant.is_zero() => 1,
        Op::Eq => match if sign(&turned) > 0 { f.plus } else { f.minus } {
            1 => 2,
            0 => 0,
            _ => 1,
        },
    }
}

/// 連結か、と理由。条件の形から言えなければ None
pub(super) fn judged(set: &SetE) -> Option<(bool, String)> {
    let mut set = set.clone();
    for _ in 0..16 {
        let SetE::Named(n) = &set else { break };
        crate::expand::note_used(n);
        set = crate::expand::set_def(n)?;
    }
    let SetE::Builder { point, cond } = &set else { return None };
    let vars: Vec<String> = components(point).iter().map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect::<Option<_>>()?;
    if vars.len() < 2 {
        return None;
    }
    // ≠ のある条件は、図形の道では読まない
    let clauses = shape::clauses(cond, &vars).or_else(|| crate::logic::clauses(cond, &vars, &crate::expand::set_def).ok())?;
    // p ≠ 0 は「p < 0 または p > 0」の 2 つに分かれて届く
    let turned = |l: &Lit| crate::judge::polynomial_of(&crate::diff::sub(l.l.clone(), l.r.clone()), &vars);
    if let [a, b] = clauses.as_slice() {
        let ([a], [b]) = (a.as_slice(), b.as_slice()) else { return None };
        let (p, q) = (turned(a)?, turned(b)?);
        if a.op != Op::Lt || b.op != Op::Lt || p.neg().t != q.t {
            return None;
        }
        let k = pieces(&normal(&p)?, Op::Ne);
        return (k > 1).then(|| (false, format!("2 次以下の式の条件を平方完成すると、離れた {k} つの部分に分かれる形です")));
    }
    let [all] = clauses.as_slice() else { return None };
    let forms = all
        .iter()
        .map(|l: &Lit| {
            let d = crate::diff::sub(l.l.clone(), l.r.clone());
            crate::judge::polynomial_of(&d, &vars).and_then(|p| normal(&p)).map(|f| (f, l.op))
        })
        .collect::<Option<Vec<_>>>()?;
    if let [(f, op)] = forms.as_slice() {
        let k = pieces(f, *op);
        return Some(match k {
            0 => (true, "空集合です".into()),
            1 => (true, "2 次以下の式の条件を平方完成すると、つながった 1 つの部分になる形です".into()),
            k => (false, format!("2 次以下の式の条件を平方完成すると、離れた {k} つの部分に分かれる形です")),
        });
    }
    let convex = |(f, op): &(Normal, Op)| match op {
        Op::Lt | Op::Le => f.minus == 0,
        Op::Eq => f.plus + f.minus == 0,
        Op::Ne => false,
    };
    forms.iter().all(convex).then(|| (true, "凸な条件の共通部分なので凸集合で、どの 2 点も線分で結べます".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_of_a_quadratic_condition() {
        let names = ["x", "y", "z"].map(String::from);
        let count = |e: &str, n: usize, op: Op| pieces(&normal(&crate::judge::polynomial_of(&crate::parser::parse(e).unwrap(), &names[..n]).unwrap()).unwrap(), op);
        // 式 < 0 の個数
        for (e, n, want) in [
            ("1-(x^2-y^2)", 2, 2),
            ("x^2-y^2-1", 2, 1),
            ("1-x*y", 2, 2),
            ("x*y-1", 2, 1),
            ("x*y", 2, 2),
            ("1-x^2-y^2", 2, 1),
            ("x^2+y^2-1", 2, 1),
            ("x^2+y^2+1", 2, 0),
            ("1-x^2", 2, 2),
            ("x^2-y", 2, 1),
            ("x^2+y^2-z^2+1", 3, 2),
            ("x^2+y^2-z^2-1", 3, 1),
            ("z^2-x^2-y^2+1", 3, 1),
            ("x^2+2x+y^2-3", 2, 1),
        ] {
            assert_eq!(count(e, n, Op::Lt), want, "{e} < 0");
        }
        for (e, n, want) in [("x^2-y^2-1", 2, 2), ("x^2-y^2", 2, 1), ("x^2+y^2-1", 2, 1), ("x^2+y^2+1", 2, 0), ("x^2+y^2-z^2-1", 3, 1), ("x^2+y^2-z^2+1", 3, 2), ("x^2-1", 2, 2), ("x+y", 2, 1)] {
            assert_eq!(count(e, n, Op::Eq), want, "{e} = 0");
        }
        assert_eq!(count("x^2+y^2-1", 2, Op::Ne), 2);
        assert_eq!(count("x^2-y^2", 2, Op::Ne), 4);
        assert_eq!(count("x^2-y^2", 2, Op::Le), 1);
    }
}
