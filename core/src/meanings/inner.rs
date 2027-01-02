//! $u,v\in\mathbb R^n$・$\mathbb C^n$・「$V$ は内積空間」の $u,v\in V$ の下の、内積 $\langle u,v\rangle$ の文。
//!
//! 大きさ $n$ を決めていない文字は、どの内積空間のどの元でもと同じなので、宣言の行を外して
//! `textbook/inner_products.rs` に渡す。複素の内積は、先に 2 成分の複素ベクトルを入れて反例を探す
//! （数学の約束: 1 つ目について線型。物理の約束でも同じ答えになる文だけ、反例を言う）。

use std::collections::BTreeMap;

use num_complex::Complex64;

use super::{tight, Kind, Page};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{parse, BinOp, Constant, Expr};

type V = [Complex64; 2];

enum Value {
    Number(Complex64),
    Vector(V),
}

/// 式の値。`first` なら、内積は 1 つ目について線型
fn value(e: &Expr, at: &BTreeMap<String, V>, first: bool) -> Option<Value> {
    use Value::{Number, Vector};
    let number = |e: &Expr| match value(e, at, first)? {
        Number(c) => Some(c),
        Vector(_) => None,
    };
    let vector = |e: &Expr| match value(e, at, first)? {
        Vector(v) => Some(v),
        Number(_) => None,
    };
    let dot = |a: V, b: V| if first { a[0] * b[0].conj() + a[1] * b[1].conj() } else { a[0].conj() * b[0] + a[1].conj() * b[1] };
    Some(match e {
        Expr::Num(v) => Number(Complex64::new(*v, 0.0)),
        Expr::Const(Constant::I) => Number(Complex64::new(0.0, 1.0)),
        Expr::Var(n) => Vector(*at.get(n)?),
        Expr::Neg(a) => match value(a, at, first)? {
            Number(c) => Number(-c),
            Vector(v) => Vector(v.map(|c| -c)),
        },
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let s = if *op == BinOp::Add { 1.0 } else { -1.0 };
            match (value(a, at, first)?, value(b, at, first)?) {
                (Number(a), Number(b)) => Number(a + b * s),
                (Vector(a), Vector(b)) => Vector([a[0] + b[0] * s, a[1] + b[1] * s]),
                _ => return None,
            }
        }
        Expr::Bin(BinOp::Mul, a, b) => match (value(a, at, first)?, value(b, at, first)?) {
            (Number(a), Number(b)) => Number(a * b),
            (Number(c), Vector(v)) | (Vector(v), Number(c)) => Vector(v.map(|x| x * c)),
            _ => return None,
        },
        Expr::Bin(BinOp::Pow, a, k) => match &**k {
            Expr::Num(k) => Number(number(a)?.powf(*k)),
            _ => return None,
        },
        Expr::Call(Func::Conj, v) => Number(number(v.first()?)?.conj()),
        Expr::Call(Func::Abs, v) => match value(v.first()?, at, first)? {
            Number(c) => Number(Complex64::new(c.norm(), 0.0)),
            Vector(v) => Number(dot(v, v).sqrt()),
        },
        Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
            ("dot", [a, b]) => Number(dot(vector(a)?, vector(b)?)),
            ("norm", [a]) => Number(dot(vector(a)?, vector(a)?).sqrt()),
            _ => return None,
        },
        _ => return None,
    })
}

fn shown(c: Complex64) -> String {
    match (c.re, c.im) {
        (a, 0.0) => format!("{a}"),
        (0.0, 1.0) => "i".into(),
        (0.0, -1.0) => "−i".into(),
        (0.0, b) => format!("{b}i"),
        (a, b) => format!("{a} {} {}i", if b < 0.0 { "−" } else { "+" }, b.abs()),
    }
}

pub(super) fn read(p: &mut Page) {
    if !p.row.contains("@dot(") || p.row.contains(['⇒', '⇔', '∧', '∨', '×', '⟦', '⦃', '∈', '_', '\'']) {
        return;
    }
    let Some(s) = Scan::new(&p.row) else { return };
    let names = s.names();
    // どの文字も、大きさを決めていない空間のベクトルとして宣言してある
    let space = |l: &str| l.split_once('∈').map(|(_, r)| tight(r)).filter(|r| r == "ℝ^(n)" || r == "ℂ^(n)" || r.len() == 1 && r.starts_with(|c: char| c.is_ascii_uppercase()));
    let lines: Vec<usize> = (0..p.lines.len()).filter(|k| Some(*k) != p.own && space(&p.lines[*k]).is_some() && names.iter().any(|n| crate::generic::uses(&p.lines[*k], n))).collect();
    if names.is_empty() || lines.is_empty() || p.params.contains_key("n") || !names.iter().all(|n| p.kind(n) == Some(Kind::Vector) && matches!(n.as_str(), "x" | "y" | "z" | "u" | "v" | "w")) {
        return;
    }
    let real = lines.iter().all(|k| p.lines[*k].contains('ℝ'));
    if !real {
        if let Some((l, r)) = p.row.split_once('=').filter(|(l, r)| !r.contains('=') && !l.ends_with(['<', '>'])) {
            let (Ok(l), Ok(r)) = (parse(l), parse(r)) else { return };
            let c = |a: f64, b: f64| Complex64::new(a, b);
            let pool: [V; 4] = [[c(1.0, 0.0), c(0.0, 0.0)], [c(0.0, 1.0), c(0.0, 0.0)], [c(1.0, 0.0), c(1.0, 0.0)], [c(0.0, 1.0), c(1.0, 0.0)]];
            for step in 0..pool.len().pow(names.len().min(3) as u32) {
                let mut k = step;
                let at: BTreeMap<String, V> = names.iter().map(|n| {
                    let v = pool[k % pool.len()];
                    k /= pool.len();
                    (n.clone(), v)
                }).collect();
                let sides = [true, false].map(|first| match (value(&l, &at, first), value(&r, &at, first)) {
                    (Some(Value::Number(a)), Some(Value::Number(b))) => Some((a, b)),
                    _ => None,
                });
                let [Some((a, b)), Some((x, y))] = sides else { return };
                if (a - b).norm() > 1e-9 && (x - y).norm() > 1e-9 {
                    let with = at.iter().map(|(n, v)| format!("{n} = ({}, {})", shown(v[0]), shown(v[1]))).collect::<Vec<_>>().join("、");
                    p.answer(format!("成り立たない（偽）。反例: {with} のとき、左辺 {}・右辺 {}（複素の内積 ⟨u, v⟩ = Σ uₖ v̅ₖ）", shown(a), shown(b)));
                    return;
                }
            }
        }
        // 複素の値には大小が無い
        if p.row.contains(['<', '>', '≤', '≥']) && !p.row.contains("abs(") {
            return;
        }
    }
    for k in lines {
        p.lines[k].clear();
    }
}
