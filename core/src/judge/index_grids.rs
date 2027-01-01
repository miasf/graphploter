//! 番号の文字が 2 つ以上ある、線形の漸化式の数列の等式: $F_{m+n}=F_{m-1}F_n+F_mF_{n+1}$・$a_ma_{n+1}-a_{m+1}a_n=\dots$。
//!
//! 両辺の差は、ほかの文字を止めるごとに、1 つの文字について階数 $B$ 以下の線形の漸化式を満たす（[`System::order`]）。
//! だから、文字ごとに続いた $B$ 個の番号の組を全部調べて 0 なら、文字を 1 つずつ動かしても、どこまでも 0。違う組があれば、それが反例

use super::recurring::{first, System};
use crate::eval::Params;
use crate::parser::{Expr, Formula, Rel};

pub(super) const WHY: &str = "定数係数の線形の漸化式を満たす数列の等式なので、番号の文字ごとに、続いた何項かの組が（分数の計算で）全部等しければ、その先のどの番号でも等しい";
/// 調べる組の数の上限
const GRID: usize = 4_000;
/// ほかの文字を止める番号。係数が 0 になる番号に当たっても、ほかの番号で階数が分かるように、いくつか
const HELD: [i64; 3] = [41, 42, 44];

fn put(e: &Expr, at: &[(String, i64)]) -> Expr {
    e.substitute(&|v| at.iter().find(|(n, _)| n == v).map(|(_, k)| Expr::Num(*k as f64)))
}

pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    let (mut heads, mut body) = (Vec::new(), f);
    while let Formula::Quant { exists: false, var, range, body: b } = body {
        heads.push((var.clone(), first(range.as_deref())?));
        body = b;
    }
    let Formula::Chain(c) = body else { return None };
    if heads.len() < 2 || heads.iter().any(|(n, _)| params.contains_key(n)) || c.exprs.len() < 2 || c.rels.iter().any(|r| *r != Rel::Eq) {
        return None;
    }
    let sides: Vec<Expr> = c.exprs.iter().map(super::induction::opened).collect();
    for w in sides.windows(2) {
        let s = System::new(&[&w[0], &w[1]], params)?;
        let (states, back) = s.states()?;
        let mut lists: Vec<Vec<i64>> = Vec::new();
        for (n, from) in &heads {
            let mut most = 0;
            for held in HELD {
                let at: Vec<(String, i64)> = heads.iter().filter(|(m, _)| m != n).enumerate().map(|(k, (m, _))| (m.clone(), held + 7 * k as i64)).collect();
                let (a, b) = (put(&w[0], &at), put(&w[1], &at));
                most = most.max(s.order(&a, n, states)? + s.order(&b, n, states)?);
            }
            let start = (*from).max(s.pinned() + 1 + back);
            lists.push((*from..start + most as i64 + 1).collect());
        }
        if lists.iter().try_fold(1usize, |p, l| p.checked_mul(l.len())).is_none_or(|n| n > GRID) {
            return None;
        }
        let size: usize = lists.iter().map(Vec::len).product();
        for code in 0..size {
            let mut c = code;
            let at: Vec<(String, i64)> = heads.iter().zip(&lists).map(|((n, _), l)| {
                let k = l[c % l.len()];
                c /= l.len();
                (n.clone(), k)
            }).collect();
            if s.value(&put(&w[0], &at), "", 0)? != s.value(&put(&w[1], &at), "", 0)? {
                return Some((false, at.into_iter().map(|(n, k)| (n, format!("= {k}"))).collect()));
            }
        }
    }
    Some((true, Vec::new()))
}
