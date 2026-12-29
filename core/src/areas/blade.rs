//! 2 つの平行体の内積 $\langle a_1\wedge\dots\wedge a_k,\ b_1\wedge\dots\wedge b_k\rangle=\sum_I\det A_I\det B_I$ の値。
//!
//! 定義のとおり、行の組 $I$ ごとの小行列式を掛けて足す。両側が同じ平行体なら 2 乗の和なので、丸めても負にならない（$\det(A^{\mathsf T}A)$ は、
//! ほとんど平行な 2 本で桁が消えて負になり、$\sqrt{\ }$ の値が無くなる）。組の数が多すぎるときだけ、$\det(A^{\mathsf T}B)$ で計算する

use crate::diff::{add, mul};
use crate::exact::matrix::EMat;
use crate::exact::simplify::{score, Prefer};
use crate::exact::term::{self, Term};
use crate::exact::{vanish, Stop};
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::parser::{BinOp, Expr};

/// 命令の名前
pub(crate) const NAME: &str = "blade";
/// 小行列式を 1 つずつ計算する組の数。これより多ければ、内積の行列式（同じ値）
const LISTED: usize = 3000;

/// 0〜n−1 から k 個を選ぶ組（辞書の順）
pub(crate) fn chosen(n: usize, k: usize) -> Vec<Vec<usize>> {
    if k > n {
        return Vec::new();
    }
    let (mut out, mut now) = (Vec::new(), (0..k).collect::<Vec<usize>>());
    loop {
        out.push(now.clone());
        let Some(at) = (0..k).rev().find(|&i| now[i] < n - k + i) else { return out };
        now[at] += 1;
        for j in at + 1..k {
            now[j] = now[j - 1] + 1;
        }
    }
}

/// 組の数が [`LISTED`] より多いか（桁があふれないように、途中でやめる）
fn many(n: usize, k: usize) -> bool {
    let mut c = 1usize;
    for i in 0..k.min(n - k) {
        c = c * (n - i) / (i + 1);
        if c > LISTED {
            return true;
        }
    }
    false
}

/// 引数の数と成分の数を確かめて、（次元, 次数）
fn sizes(args: usize, lengths: &[usize]) -> Result<(usize, usize), String> {
    if args < 2 || args % 2 == 1 {
        return Err("平行体を張るベクトルの数が、両側で違います".into());
    }
    let n = lengths[0];
    if lengths.iter().any(|l| *l != n) {
        return Err(format!("張るベクトルの成分の数がそろっていません（{}）", lengths[..if lengths[..args / 2] == lengths[args / 2..] { args / 2 } else { args }].iter().map(usize::to_string).collect::<Vec<_>>().join("・")));
    }
    Ok((n, args / 2))
}

const NOT_VECTORS: &str = "平行体の大きさは、成分の決まったベクトルで使えます";

/// 描く道・数の道の値
pub(crate) fn value(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let v = args
        .iter()
        .map(|a| match x.scalar(a)? {
            Expr::Tuple(items) => Ok(items),
            e @ Expr::Matrix { .. } => Mat::of(&e).filter(|m| m.cols == 1 || m.rows == 1).map(|m| m.items).ok_or_else(|| NOT_VECTORS.to_string()),
            _ => Err(NOT_VECTORS.to_string()),
        })
        .collect::<Result<Vec<Vec<Expr>>, String>>()?;
    let (n, k) = sizes(args.len(), &v.iter().map(Vec::len).collect::<Vec<_>>())?;
    let (a, b) = v.split_at(k);
    let zero = Expr::Num(0.0);
    if k > n {
        return Ok(Val::S(zero));
    }
    if many(n, k) {
        let items = a.iter().flat_map(|p| b.iter().map(move |q| p.iter().zip(q).fold(Expr::Num(0.0), |s, (p, q)| add(s, mul(p.clone(), q.clone()))))).collect();
        return Mat { rows: k, cols: k, items }.det().map(Val::S);
    }
    let minor = |v: &[Vec<Expr>], at: &[usize]| Mat { rows: k, cols: k, items: at.iter().flat_map(|i| v.iter().map(|c| c[*i].clone())).collect() }.det();
    let same = a == b;
    let mut out = zero;
    for at in chosen(n, k) {
        let p = minor(a, &at)?;
        let t = match &p {
            Expr::Num(v) if *v == 0.0 => continue,
            Expr::Num(v) if same => Expr::Num(v * v),
            _ if same => Expr::Bin(BinOp::Pow, Box::new(p), Box::new(Expr::Num(2.0))),
            _ => mul(p, minor(b, &at)?),
        };
        out = add(out, t);
    }
    Ok(Val::S(out))
}

/// 厳密値の道の値
pub(crate) fn exact(v: &[Term]) -> Result<Term, Stop> {
    let v = v.iter().map(|t| EMat::of_term(t).filter(|m| m.cols == 1 || m.rows == 1).map(|m| m.a)).collect::<Option<Vec<_>>>().ok_or_else(|| Stop::NotFound(NOT_VECTORS.into()))?;
    let (n, k) = sizes(v.len(), &v.iter().map(Vec::len).collect::<Vec<_>>()).map_err(Stop::NotFound)?;
    let (a, b) = v.split_at(k);
    if k > n {
        return Ok(Term::zero());
    }
    if many(n, k) {
        let items = a.iter().flat_map(|p| b.iter().map(move |q| term::add(p.iter().zip(q).map(|(p, q)| term::mul(vec![p.clone(), q.clone()])).collect()))).collect();
        return crate::exact::matrix::det(&EMat { rows: k, cols: k, a: items });
    }
    let minor = |v: &[Vec<Term>], at: &[usize]| crate::exact::matrix::det(&EMat { rows: k, cols: k, a: at.iter().flat_map(|i| v.iter().map(|c| c[*i].clone())).collect() });
    let same = a == b;
    let mut out = Vec::new();
    for at in chosen(n, k) {
        let p = minor(a, &at)?;
        if p.is_zero() {
            continue;
        }
        out.push(if same { term::pow(p, Term::int(2)) } else { term::mul(vec![p, minor(b, &at)?]) });
    }
    let whole = term::add(out);
    if !same || whole.is_number() {
        return Ok(whole);
    }
    // 文字のある式は、内積を 1 つずつ簡約した行列式 EG − F² のほうが短くまとまることがある
    // （$(\cos\theta\cos\phi,\cos\theta\sin\phi,\sin\theta\cos\phi,\sin\theta\sin\phi)$ は E = G = 1・F = 0）。値は同じ
    let easy = |t: &Term| vanish::simple(t, &Default::default());
    let items: Vec<Term> = a.iter().flat_map(|p| a.iter().map(move |q| term::add(p.iter().zip(q).map(|(p, q)| term::mul(vec![p.clone(), q.clone()])).collect()))).map(|t| easy(&t)).collect();
    let gram = easy(&crate::exact::matrix::det(&EMat { rows: k, cols: k, a: items })?);
    Ok(if score(&gram, Prefer::Any) < score(&whole, Prefer::Any) { gram } else { whole })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combinations_in_order() {
        assert_eq!(chosen(4, 2), [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]]);
        assert_eq!(chosen(3, 3), [[0, 1, 2]]);
        assert_eq!(chosen(2, 3), Vec::<Vec<usize>>::new());
        assert_eq!(chosen(5, 3).len(), 10);
        assert!(!many(6, 3) && many(100, 50) && many(80, 2));
    }

    /// 5 次元の 3 本: 小行列式の 2 乗の和と、内積の行列式が同じ
    #[test]
    fn minors_agree_with_the_gram_determinant() {
        let v: Vec<Term> = [[1, 0, 2, 0, 1], [0, 1, 1, 1, 0], [1, 1, 0, 0, 2]].iter().map(|v| Term::Tuple(v.iter().map(|x| Term::int(*x)).collect())).collect();
        let twice: Vec<Term> = v.iter().chain(&v).cloned().collect();
        // 内積の行列 (6,2,3; 2,3,1; 3,1,6) の行列式は 6·17 − 2·9 + 3·(−7) = 63
        assert_eq!(exact(&twice).unwrap(), Term::int(63));
    }
}
