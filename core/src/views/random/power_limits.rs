//! 数の行列のべきの極限 $\lim_{n\to\infty}P^n$ を、分数のまま求める（推移の行列の行き着く先・定常分布）。
//!
//! 極限があるのは、固有値 1 が半単純（$\ker(P-I)\cap\operatorname{im}(P-I)=0$）で、ほかの固有値の大きさがどれも 1 より小さいとき。
//! そのとき極限は、$\operatorname{im}(P-I)$ に沿った $\ker(P-I)$ への射影 $L=U(V^{\mathsf T}U)^{-1}V^{\mathsf T}$
//! （$U$・$V$ は $\ker(P-I)$・$\ker(P-I)^{\mathsf T}$ の基底）。ほかの固有値は、$(P-L)^{2^k}$ の大きさが $\frac12$ より小さくなることで確かめる
//! （$P^n=L+(P-L)^n$ なので、小さくなれば 0 に近づく）。確かめられなければ、何も直さない（今までの道が答える）。
//!
//! 直すのは、極限の成分 $\lim_{n\to\infty}(P^n)_{1,2}$ と、極限を比べる等式だけ。極限だけの行は、今までどおり数値の行列

use super::given::region;
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::views::{matching, split_outside};

pub(in crate::views) type Matrix = Vec<Vec<Rat>>;

/// 行列の文 `⟦a,b;c,d⟧` の、分数の成分
fn read(text: &str, params: &Params) -> Option<Matrix> {
    let inner = text.trim().strip_prefix('⟦')?.strip_suffix('⟧')?;
    let rows: Matrix = split_outside(inner, ';')?
        .iter()
        .map(|r| split_outside(&r.text, ',')?.iter().map(|a| region::sum(&crate::parser::parse(&a.text).ok()?, params)?.rational()).collect())
        .collect::<Option<_>>()?;
    (rows.iter().all(|r| r.len() == rows.len())).then_some(rows)
}

fn times(a: &Matrix, b: &Matrix) -> Matrix {
    a.iter().map(|r| (0..b[0].len()).map(|j| r.iter().zip(b).fold(Rat::ZERO, |s, (x, row)| s + &(x * &row[j]))).collect()).collect()
}

fn turned(a: &Matrix) -> Matrix {
    (0..a[0].len()).map(|j| a.iter().map(|r| r[j].clone()).collect()).collect()
}

/// 掃き出した形と、先頭の列
fn reduced(mut a: Matrix) -> (Matrix, Vec<usize>) {
    let (mut row, mut heads) = (0, Vec::new());
    for j in 0..a[0].len() {
        let Some(p) = (row..a.len()).find(|i| !a[*i][j].is_zero()) else { continue };
        a.swap(row, p);
        let d = a[row][j].clone();
        a[row].iter_mut().for_each(|v| *v = &*v / &d);
        let own = a[row].clone();
        for (i, r) in a.iter_mut().enumerate() {
            if i != row && !r[j].is_zero() {
                let c = r[j].clone();
                r.iter_mut().zip(&own).for_each(|(v, o)| *v = &*v - &(&c * o));
            }
        }
        heads.push(j);
        row += 1;
        if row == a.len() {
            break;
        }
    }
    (a, heads)
}

/// 核の基底（1 本ずつの行）
fn kernel(a: &Matrix) -> Matrix {
    let n = a[0].len();
    let (r, heads) = reduced(a.clone());
    (0..n)
        .filter(|j| !heads.contains(j))
        .map(|j| (0..n).map(|k| match heads.iter().position(|h| *h == k) {
            Some(i) => -r[i][j].clone(),
            None => if k == j { Rat::ONE } else { Rat::ZERO },
        }).collect())
        .collect()
}

pub(in crate::views) fn inverse(a: &Matrix) -> Option<Matrix> {
    let n = a.len();
    let wide = a.iter().enumerate().map(|(i, r)| r.iter().cloned().chain((0..n).map(|j| if i == j { Rat::ONE } else { Rat::ZERO })).collect()).collect();
    let (r, heads) = reduced(wide);
    (heads.len() == n && heads.iter().enumerate().all(|(i, h)| i == *h)).then(|| r.into_iter().map(|r| r[n..].to_vec()).collect())
}

/// $\lim P^n$（あると示せるときだけ）
fn limit(p: &Matrix) -> Option<Matrix> {
    let n = p.len();
    let off: Matrix = p.iter().enumerate().map(|(i, r)| r.iter().enumerate().map(|(j, v)| if i == j { v - &Rat::ONE } else { v.clone() }).collect()).collect();
    // 行に基底を並べた U・V
    let (u, v) = (kernel(&off), kernel(&turned(&off)));
    let whole: Matrix = if u.is_empty() {
        vec![vec![Rat::ZERO; n]; n]
    } else {
        let middle = inverse(&times(&v, &turned(&u)))?;
        times(&times(&turned(&u), &middle), &v)
    };
    let float = |r: &Rat| r.to_f64().value();
    let mut rest: Vec<Vec<f64>> = p.iter().zip(&whole).map(|(a, b)| a.iter().zip(b).map(|(x, y)| float(&(x - y))).collect()).collect();
    for _ in 0..60 {
        let size = rest.iter().map(|r| r.iter().map(|v| v.abs()).sum::<f64>()).fold(0.0, f64::max);
        if size < 0.5 {
            return Some(whole);
        }
        if !(size < 1e100) {
            return None;
        }
        rest = (0..n).map(|i| (0..n).map(|j| (0..n).map(|k| rest[i][k] * rest[k][j]).sum()).collect()).collect();
    }
    None
}

fn written(r: &Rat) -> String {
    let (a, b) = (r.numerator().to_string(), r.denominator().to_string());
    if b == "1" { a } else { format!("(({a})/({b}))") }
}

/// 負の数・整数は、前の式とつながらないように括弧で
fn alone(t: String) -> String {
    if t.starts_with('(') { t } else { format!("({t})") }
}

/// 行の中の `@lim(n,∞) P^(n)`（等式の側）と `@lim(n,∞) @submat(P^(n),i,j)` を、極限の行列・その成分に直した文と、使った行列の名前
pub(super) fn opened(text: &str, lines: &[String], params: &Params) -> Option<(String, String)> {
    let c: Vec<char> = text.chars().collect();
    let from = (0..c.len()).find(|k| "@lim(".chars().enumerate().all(|(j, x)| c.get(k + j) == Some(&x)))?;
    let end = matching(&c, from + 4)?;
    let head: String = c[from + 5..end].iter().collect();
    let (var, to) = head.split_once(',')?;
    if !matches!(to.replace(' ', "").as_str(), "∞" | "+∞") {
        return None;
    }
    let mut k = end + 1;
    while c.get(k) == Some(&' ') {
        k += 1;
    }
    let rest: String = c[k..].iter().collect();
    // 成分か、行列そのもの
    let entry = ["@submat(", "@falling("].into_iter().find(|h| rest.starts_with(h));
    let (inner, after, at) = match entry {
        Some(h) => {
            let close = matching(&c, k + h.chars().count() - 1)?;
            let args: Vec<String> = split_outside(&c[k + h.chars().count()..close].iter().collect::<String>(), ',')?.into_iter().map(|a| a.text).collect();
            let index: Vec<usize> = match args[1..].iter().map(|t| t.trim().parse().ok()).collect::<Option<Vec<usize>>>()?.as_slice() {
                [i, j] => vec![*i, *j],
                // (P^n)_{12} は 1 行 2 列（どちらも 1 桁のとき）
                [ij] if (11..=99).contains(ij) => vec![ij / 10, ij % 10],
                _ => return None,
            };
            (args[0].clone(), close + 1, Some(index))
        }
        None => {
            let stop = (k..c.len()).find(|j| c[*j] == '=').filter(|j| !matches!(c[j - 1], '<' | '>' | '!' | ':'))?;
            (c[k..stop].iter().collect(), stop, None)
        }
    };
    let (name, power) = inner.trim().split_once('^')?;
    let name = name.trim().trim_start_matches('(').trim_end_matches(')').trim();
    if power.trim().trim_start_matches('(').trim_end_matches(')').trim() != var.trim() {
        return None;
    }
    let body = lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| h.trim() == name).map(|p| p.1))?;
    let found = limit(&read(body, params)?)?;
    let new = match &at {
        Some(at) => alone(written(found.get(at[0].checked_sub(1)?)?.get(at[1].checked_sub(1)?)?)),
        None => format!("⟦{}⟧", found.iter().map(|r| r.iter().map(written).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";")),
    };
    Some((c[..from].iter().collect::<String>() + &new + &c[after..].iter().collect::<String>(), name.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(p: &str, row: &str) -> Option<String> {
        opened(row, &[format!("P={p}")], &Params::new()).map(|o| o.0)
    }

    #[test]
    fn limits_of_powers() {
        // 定常分布は (1/3, 2/3)
        let p = "⟦1/2,1/2;1/4,3/4⟧";
        assert_eq!(at(p, "@lim(n,∞) @submat(P^(n),1,2)").unwrap(), "((2)/(3))");
        assert_eq!(at(p, "@lim(n,∞) P^(n)= ⟦1,0;0,1⟧").unwrap(), "⟦((1)/(3)),((2)/(3));((1)/(3)),((2)/(3))⟧= ⟦1,0;0,1⟧");
        // 端で止まる酔歩: 真ん中から右の端へ 1/2
        assert_eq!(at("⟦1,0,0;1/2,0,1/2;0,0,1⟧", "@lim(n,∞) @submat(P^(n),2,3)").unwrap(), "((1)/(2))");
        // 縮む行列は 0。周期 2・ジョルダン形・大きくなる行列には極限が無い
        assert_eq!(at("⟦1/2,5;0,1/3⟧", "@lim(n,∞) @submat(P^(n),1,2)").unwrap(), "(0)");
        for p in ["⟦0,1;1,0⟧", "⟦1,1;0,1⟧", "⟦2,0;0,1⟧", "⟦-1,0;0,1⟧"] {
            assert_eq!(at(p, "@lim(n,∞) @submat(P^(n),1,2)"), None, "{p}");
        }
        // 極限だけの行はそのまま
        assert_eq!(at(p, "@lim(n,∞) P^(n)"), None);
    }
}
