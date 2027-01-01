//! 条件 $Ex=d,\ x\ge0$ の下の 1 次式 $c\cdot x$ の最小（分数で正確に。文字が 8 個くらいまでの小さな問題）。[`super::any_sets`] が使う。
//!
//! 最小は、あれば頂点（0 でない成分が条件の数以下の点）で取る。下に限りなく小さくなるのは、$Er=0,\ r\ge0,\ \sum r=1$ の頂点 $r$ で $c\cdot r<0$ のとき

use crate::exact::num::Rat;

type Row = Vec<Rat>;

/// 最小の様子
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Least {
    /// 条件を満たす点が無い
    Empty,
    /// 最小と、それを取る点
    At(Rat, Row),
    /// 下に限りなく小さくなる。値が `goal` より小さい点
    Below(Row),
}

/// $Ex=d$ の、番号 `basis` の成分だけを使う解（1 通りに決まるときだけ）
fn solved(rows: &[Row], right: &[Rat], basis: &[usize], n: usize) -> Option<Row> {
    let mut m: Vec<Row> = rows.iter().zip(right).map(|(r, d)| basis.iter().map(|k| r[*k].clone()).chain([d.clone()]).collect()).collect();
    let k = basis.len();
    let mut at = 0;
    for c in 0..k {
        let p = (at..m.len()).find(|r| m[*r][c] != Rat::ZERO)?;
        m.swap(at, p);
        let d = m[at][c].clone();
        m[at].iter_mut().for_each(|v| *v = v.clone() / d.clone());
        let pivot = m[at].clone();
        for (j, r) in m.iter_mut().enumerate() {
            if j != at && r[c] != Rat::ZERO {
                let f = r[c].clone();
                r.iter_mut().zip(&pivot).for_each(|(v, p)| *v = v.clone() - f.clone() * p.clone());
            }
        }
        at += 1;
    }
    if m[at..].iter().any(|r| r[k] != Rat::ZERO) {
        return None;
    }
    let mut x = vec![Rat::ZERO; n];
    for (j, b) in basis.iter().enumerate() {
        x[*b] = m[j][k].clone();
    }
    x.iter().all(|v| *v >= Rat::ZERO).then_some(x)
}

/// 頂点の全部
fn corners(rows: &[Row], right: &[Rat], n: usize) -> Vec<Row> {
    let mut out = Vec::new();
    for mask in 0u32..1 << n {
        if mask.count_ones() as usize > rows.len() {
            continue;
        }
        let basis: Vec<usize> = (0..n).filter(|k| mask >> k & 1 == 1).collect();
        if let Some(x) = solved(rows, right, &basis, n) {
            out.push(x);
        }
    }
    out
}

fn dot(c: &[Rat], x: &[Rat]) -> Rat {
    c.iter().zip(x).fold(Rat::ZERO, |s, (a, b)| s + a.clone() * b.clone())
}

/// `goal` は、下に限りなく小さくなるとき、値をこれより小さくする
pub(super) fn least(rows: &[Row], right: &[Rat], c: &[Rat], goal: &Rat) -> Option<Least> {
    let n = c.len();
    if n > 18 || rows.len() > 6 {
        return None;
    }
    let points = corners(rows, right, n);
    let Some(best) = points.into_iter().map(|x| (dot(c, &x), x)).min_by(|a, b| a.0.cmp(&b.0)) else { return Some(Least::Empty) };
    // 端の無い向き
    let mut up: Vec<Row> = rows.to_vec();
    up.push(vec![Rat::ONE; n]);
    let mut d = vec![Rat::ZERO; rows.len()];
    d.push(Rat::ONE);
    if let Some((v, r)) = corners(&up, &d, n).into_iter().map(|r| (dot(c, &r), r)).filter(|p| p.0 < Rat::ZERO).min_by(|a, b| a.0.cmp(&b.0)) {
        // x + k r（k は整数）
        let mut k = Rat::ONE;
        while best.0.clone() + k.clone() * v.clone() >= *goal {
            k += Rat::ONE + k.clone();
        }
        return Some(Least::Below(best.1.iter().zip(&r).map(|(x, r)| x.clone() + k.clone() * r.clone()).collect()));
    }
    Some(Least::At(best.0, best.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rat(v: &[i64]) -> Row {
        v.iter().map(|v| Rat::from(*v)).collect()
    }

    /// x+y=3 の下の x の最小は 0、x−y の最小は −3。条件が無ければ −x は限りなく小さい
    #[test]
    fn small_problems() {
        let rows = vec![rat(&[1, 1])];
        assert!(matches!(least(&rows, &rat(&[3]), &rat(&[1, 0]), &Rat::ZERO), Some(Least::At(v, _)) if v == Rat::ZERO));
        assert!(matches!(least(&rows, &rat(&[3]), &rat(&[1, -1]), &Rat::ZERO), Some(Least::At(v, _)) if v == Rat::from(-3)));
        assert!(matches!(least(&[], &[], &rat(&[-1, 2]), &Rat::ZERO), Some(Least::Below(x)) if dot(&rat(&[-1, 2]), &x) < Rat::ZERO));
        assert!(matches!(least(&rows, &rat(&[-1]), &rat(&[1, 0]), &Rat::ZERO), Some(Least::Empty)));
    }
}
