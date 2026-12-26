//! 整数の番号が混ざった 1 次式の範囲から、番号の範囲を決める（[`super::discrete`]）。
//!
//! 斜めの格子 $\{m+n\omega\mid\lvert m+n\omega\rvert\le2\}$・$\{m(1+i)+n(1-i)\mid\cdots\}$ の条件には、番号が $m-\frac n2$・$m+n$ のように混ざった形でしか出てこない。
//! 番号を 1 つずつ見ても（ほかの番号がまだ全部の整数を動くので）範囲が決まらない。混ざった 1 次式を 1 つの文字とみなして範囲を決め、
//! 1 次式が番号の数だけ独立なら、連立して番号の範囲に戻す

use super::fraction::{Node, Range};
use crate::parser::BinOp;

/// 混ざった 1 次式 $\sum_kc_kv_k+c$
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Form {
    coefs: Vec<f64>,
    constant: f64,
}

/// 文字が無いか
fn constant(e: &Node) -> bool {
    match e {
        Node::Number(_) | Node::Real(_) => true,
        Node::Var(_) | Node::Other => false,
        Node::Neg(a) => constant(a),
        Node::Bin(_, a, b) => constant(a) && constant(b),
        Node::Call(_, args) => args.iter().all(constant),
    }
}

/// 式が番号の 1 次式なら、その係数
fn linear(e: &Node, n: usize) -> Option<Form> {
    let scale = |f: Form, k: f64| Form { coefs: f.coefs.iter().map(|c| c * k).collect(), constant: f.constant * k };
    let number = |v: f64| Form { coefs: vec![0.0; n], constant: v };
    let fixed = |f: &Form| f.coefs.iter().all(|c| *c == 0.0);
    // 文字の無い式（√3/2 など）は、その値
    if !matches!(e, Node::Number(_) | Node::Real(_)) && constant(e) {
        let (lo, hi) = e.range(&[]);
        return (lo.is_finite() && hi.is_finite()).then(|| number(0.5 * (lo + hi)));
    }
    match e {
        Node::Number(q) => Some(number(q.to_f64())),
        Node::Real(v) => Some(number(*v)),
        Node::Var(k) if *k < n => {
            let mut f = number(0.0);
            f.coefs[*k] = 1.0;
            Some(f)
        }
        Node::Neg(a) => Some(scale(linear(a, n)?, -1.0)),
        Node::Bin(op, a, b) => {
            let (a, b) = (linear(a, n)?, linear(b, n)?);
            match op {
                BinOp::Add | BinOp::Sub => {
                    let b = if *op == BinOp::Sub { scale(b, -1.0) } else { b };
                    Some(Form { coefs: a.coefs.iter().zip(&b.coefs).map(|(p, q)| p + q).collect(), constant: a.constant + b.constant })
                }
                BinOp::Mul if fixed(&a) => Some(scale(b, a.constant)),
                BinOp::Mul if fixed(&b) => Some(scale(a, b.constant)),
                BinOp::Div if fixed(&b) && b.constant != 0.0 => Some(scale(a, 1.0 / b.constant)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 番号が 2 つ以上混ざった 1 次式の、いちばん大きいまとまりを、`n` 番目からの文字に替えた式
pub(super) fn grouped(e: &Node, n: usize, forms: &mut Vec<Form>) -> Node {
    if let Some(f) = linear(e, n) {
        if f.coefs.iter().filter(|c| **c != 0.0).count() < 2 || !f.coefs.iter().chain([&f.constant]).all(|c| c.is_finite()) {
            return e.clone();
        }
        let k = forms.iter().position(|g| *g == f).unwrap_or_else(|| {
            forms.push(f);
            forms.len() - 1
        });
        return Node::Var(n + k);
    }
    let mut go = |a: &Node| grouped(a, n, forms);
    match e {
        Node::Neg(a) => Node::Neg(Box::new(go(a))),
        Node::Bin(op, a, b) => {
            let a = Box::new(go(a));
            Node::Bin(*op, a, Box::new(go(b)))
        }
        Node::Call(f, args) => Node::Call(*f, args.iter().map(go).collect()),
        e => e.clone(),
    }
}

/// 丸めの分だけ外へ
fn padded((lo, hi): Range) -> Range {
    (lo - 1e-9 * (1.0 + lo.abs()), hi + 1e-9 * (1.0 + hi.abs()))
}

fn scaled((lo, hi): Range, c: f64) -> Range {
    if c == 0.0 {
        (0.0, 0.0)
    } else if c > 0.0 {
        (c * lo, c * hi)
    } else {
        (c * hi, c * lo)
    }
}

impl Form {
    /// 番号の範囲から分かる、式の範囲
    pub(super) fn range(&self, at: &[Range]) -> Range {
        let (mut lo, mut hi) = (self.constant, self.constant);
        for (c, r) in self.coefs.iter().zip(at).filter(|(c, _)| **c != 0.0) {
            let s = scaled(*r, *c);
            lo += s.0;
            hi += s.1;
        }
        padded((lo, hi))
    }
}

/// 範囲の決まった 1 次式から、範囲の決まっていない番号 `open` の範囲を連立して求める。1 次式が足りなければ None
pub(super) fn solved(forms: &[Form], ranges: &[Range], at: &[Range], open: &[usize]) -> Option<Vec<Range>> {
    let finite = |r: &Range| r.0.is_finite() && r.1.is_finite();
    let k = open.len();
    // 行: 決まっていない番号の係数 | どの 1 次式を何倍したか
    let usable: Vec<usize> = (0..forms.len()).filter(|&j| finite(&ranges[j])).collect();
    let mut rows: Vec<(Vec<f64>, Vec<f64>)> = usable
        .iter()
        .enumerate()
        .map(|(i, &j)| (open.iter().map(|&v| forms[j].coefs[v]).collect(), (0..usable.len()).map(|l| f64::from(u8::from(l == i))).collect()))
        .collect();
    for col in 0..k {
        let best = (col..rows.len()).max_by(|&a, &b| rows[a].0[col].abs().total_cmp(&rows[b].0[col].abs()))?;
        let size = rows[best].0.iter().fold(0.0f64, |m, c| m.max(c.abs()));
        if rows[best].0[col].abs() <= 1e-9 * size.max(1e-300) {
            return None;
        }
        rows.swap(col, best);
        let (p, by) = (rows[col].clone(), 1.0 / rows[col].0[col]);
        for (i, row) in rows.iter_mut().enumerate() {
            let f = if i == col { 0.0 } else { row.0[col] * by };
            if i == col {
                row.0.iter_mut().chain(row.1.iter_mut()).for_each(|c| *c *= by);
            } else {
                row.0.iter_mut().zip(&p.0).chain(row.1.iter_mut().zip(&p.1)).for_each(|(c, q)| *c -= f * q);
            }
        }
    }
    // 1 次式から、範囲の決まっている番号と定数を引いた残りの範囲
    let rest: Vec<Range> = usable
        .iter()
        .map(|&j| {
            let mut r = (ranges[j].0 - forms[j].constant, ranges[j].1 - forms[j].constant);
            for (v, c) in forms[j].coefs.iter().enumerate().filter(|(v, c)| **c != 0.0 && !open.contains(v)) {
                let s = scaled(at[v], -*c);
                r = (r.0 + s.0, r.1 + s.1);
            }
            r
        })
        .collect();
    let out: Vec<Range> = (0..k)
        .map(|i| {
            let r = rows[i].1.iter().zip(&rest).fold((0.0, 0.0), |s: Range, (c, r)| {
                let t = scaled(*r, *c);
                (s.0 + t.0, s.1 + t.1)
            });
            let r = padded(r);
            (r.0.ceil(), r.1.floor())
        })
        .collect();
    out.iter().all(finite).then_some(out)
}
