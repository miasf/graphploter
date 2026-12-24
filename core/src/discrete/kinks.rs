//! 折れ目・とびのある関数（$|x-1|$・$\max(x,2)$・場合分け）を、式が 1 つで書ける区間に分ける（文書 41 の CG9）。
//!
//! 分数階の積分は $f=f_0+\sum_k[x\ge c_k](f_k-f_{k-1})$ と書けば、はじめから・$c_k$ から始まる積分の和になる。1 つずつは滑らかな式なので、
//! べきと指数はそのまま厳密に、ほかは求積の桁が落ちずに計算できる。折れ目の場所が 2 次までの方程式で決まらないもの（$|\sin x|$）は分けない

use super::{call1, num, put, value};
use crate::diff::{div, mul, neg, sub};
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::Expr;

/// 区間の数の上限
const MOST: usize = 16;

/// 区間 1 つ: 始まりの点（式と値）と、そこからの式
#[derive(Debug, Clone)]
pub(super) struct Part {
    pub from: Expr,
    pub at: f64,
    pub f: Expr,
}

/// 折れる節の、符号で形が変わる式
fn margins(e: &Expr) -> Option<Vec<Expr>> {
    match e {
        Expr::Call(Func::Abs | Func::Sign | Func::Heaviside, a) if a.len() == 1 => Some(a.clone()),
        Expr::Call(Func::Max | Func::Min, a) if a.len() > 1 => {
            Some(a.iter().enumerate().flat_map(|(i, p)| a[i + 1..].iter().map(move |q| sub(p.clone(), q.clone()))).collect())
        }
        Expr::Call(Func::Piece, a) => Some(cases(a)?.into_iter().flat_map(|(m, _, _)| m).collect()),
        _ => None,
    }
}

type Case = (Vec<Expr>, u64, Expr);

/// 場合分けの引数を、条件（≥ 0 か > 0）・印・値に
fn cases(a: &[Expr]) -> Option<Vec<Case>> {
    let (mut out, mut i) = (Vec::new(), 0);
    while i < a.len() {
        let (Expr::Num(k), Expr::Num(bits)) = (a.get(i)?, a.get(i + 1)?) else { return None };
        let end = i + 2 + *k as usize;
        out.push((a.get(i + 2..end)?.to_vec(), *bits as u64, a.get(end)?.clone()));
        i = end + 1;
    }
    Some(out)
}

/// 折れる節のうち、条件の中にはもう折れる節が無いもの
fn first(e: &Expr, var: &str) -> Option<Expr> {
    if !e.uses_var(var) {
        return None;
    }
    if let Some(m) = margins(e) {
        let inside = m.iter().find_map(|m| first(m, var));
        if inside.is_some() {
            return inside;
        }
        if m.iter().any(|m| m.uses_var(var)) {
            return Some(e.clone());
        }
    }
    match e {
        Expr::Neg(a) => first(a, var),
        Expr::Bin(_, a, b) => first(a, var).or_else(|| first(b, var)),
        Expr::Call(_, a) => a.iter().find_map(|a| first(a, var)),
        _ => None,
    }
}

/// 折れる節の、点 `p` のそばでの式
fn settled(x: &mut Expander, e: &Expr, var: &str, p: f64) -> Option<Expr> {
    let Expr::Call(f, a) = e else { return None };
    let mut at = |e: &Expr| value(x, &put(e, var, &Expr::Num(p)));
    Some(match f {
        Func::Abs => if at(&a[0])? >= 0.0 { a[0].clone() } else { neg(a[0].clone()) },
        Func::Sign => num(f64::from(at(&a[0])?.partial_cmp(&0.0)? as i32)),
        Func::Heaviside => match at(&a[0])? {
            v if v > 0.0 => num(1.0),
            v if v < 0.0 => num(0.0),
            _ => return None,
        },
        Func::Max | Func::Min => {
            let up = *f == Func::Max;
            let mut best: Option<(f64, &Expr)> = None;
            for e in a {
                let v = at(e)?;
                if best.is_none_or(|(b, _)| if up { v > b } else { v < b }) {
                    best = Some((v, e));
                }
            }
            best?.1.clone()
        }
        Func::Piece => {
            for (m, bits, v) in cases(a)? {
                let mut holds = true;
                for (j, m) in m.iter().enumerate() {
                    let m = at(m)?;
                    holds &= if bits >> j & 1 == 1 { m > 0.0 } else { m >= 0.0 };
                }
                if holds {
                    return Some(v);
                }
            }
            return None;
        }
        _ => return None,
    })
}

/// 2 次までの式の、実の根（式と値）。もっと高い次数・多項式でないものは None
fn roots(x: &mut Expander, e: &Expr, var: &str) -> Option<Vec<(Expr, f64)>> {
    if !e.uses_var(var) {
        return Some(Vec::new());
    }
    let mut c = super::fractional::taylor(e, var, &num(0.0))?;
    let mut v = c.iter().map(|c| value(x, c)).collect::<Option<Vec<f64>>>()?;
    while v.last() == Some(&0.0) {
        v.pop();
        c.pop();
    }
    let found = match c.as_slice() {
        [] | [_] => Vec::new(),
        [b, m] => vec![div(neg(b.clone()), m.clone())],
        [c0, b, a] => {
            let under = sub(mul(b.clone(), b.clone()), mul(num(4.0), mul(a.clone(), c0.clone())));
            if value(x, &under)? <= 0.0 {
                Vec::new()
            } else {
                let root = call1(Func::Sqrt, under);
                let half = |s: Expr| div(sub(s, b.clone()), mul(num(2.0), a.clone()));
                vec![half(root.clone()), half(neg(root))]
            }
        }
        _ => return None,
    };
    found.into_iter().map(|e| value(x, &e).map(|v| (e, v))).collect()
}

/// `f` を、始まりの点 `a` から右の区間に分ける。折れ目が無ければ 1 つ。場所を決められない折れ目があれば None
pub(super) fn parts(x: &mut Expander, f: &Expr, var: &str, a: &Expr, a_value: f64) -> Option<Vec<Part>> {
    let mut out = vec![Part { from: a.clone(), at: a_value, f: f.clone() }];
    let mut k = 0;
    // 分けるたびに折れる節が 1 つ減る
    for _ in 0..200 {
        let Some(p) = out.get(k).cloned() else {
            // となりと同じ式の区間は、まとめる
            out.dedup_by(|b, a| a.f == b.f);
            return Some(out);
        };
        let Some(node) = first(&p.f, var) else {
            k += 1;
            continue;
        };
        let end = out.get(k + 1).map_or(f64::INFINITY, |n| n.at);
        let near = |u: f64, v: f64| (u - v).abs() <= 1e-12 * u.abs().max(1.0);
        let mut cuts = vec![(p.from.clone(), p.at)];
        for m in margins(&node)? {
            for (e, v) in roots(x, &m, var)? {
                if v > p.at && !cuts.iter().any(|c| near(c.1, v)) && v < end && !near(v, end) {
                    cuts.push((e, v));
                }
            }
        }
        cuts.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut new = Vec::new();
        for (i, (from, at)) in cuts.iter().enumerate() {
            let next = cuts.get(i + 1).map_or(end, |c| c.1);
            let inner = if next.is_finite() { f64::midpoint(*at, next) } else { at + at.abs().max(1.0) };
            let own = settled(x, &node, var, inner)?;
            let f = p.f.rewrite(&|e| (*e == node).then(|| own.clone()));
            new.push(Part { from: from.clone(), at: *at, f });
        }
        out.splice(k..=k, new);
        if out.len() > MOST {
            return None;
        }
    }
    None
}

/// $x\ge c$ のときだけの値（ほかでは 0）
pub(super) fn after(var: &str, c: &Expr, e: Expr, exact: bool) -> Expr {
    let zero = || num(0.0);
    if exact {
        let case = |args: Vec<Expr>| Expr::Op { op: "case".into(), args };
        let from = Expr::Op { op: "rel:≥".into(), args: vec![Expr::Var(var.into()), c.clone()] };
        return Expr::Op { op: "cases".into(), args: vec![case(vec![e, from]), case(vec![zero()])] };
    }
    Expr::Call(Func::Piece, vec![num(1.0), zero(), sub(Expr::Var(var.into()), c.clone()), e, zero(), zero(), zero()])
}
