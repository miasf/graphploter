//! 「$T\colon V\to W$ は線型写像」の下の等式 $T(au+bv)=aT(u)+bT(v)$。
//!
//! 両辺を「数の式 × $T(u)$」の和に直し、同じ $T(u)$ の係数を比べる。係数は、値をいくつか入れて比べる（1 つでも違えば偽。
//! その値で $V=W=\mathbb R$、$T(x)=x$ とすると反例になる）。$T(u)T(v)$ のようにベクトルどうしを掛けた文は、反例だけを探す

use std::collections::BTreeMap;

use super::{words, Page};
use crate::parser::{BinOp, Expr};

/// 変数の値
type At = BTreeMap<String, f64>;

/// 文字の値（どの 2 つの組にも、同じ関係が残らないように）
fn sample(names: &[String], step: usize) -> At {
    const V: [f64; 9] = [2.0, 3.0, 5.0, -1.0, 7.0, 4.0, -2.0, 6.0, 1.0];
    names.iter().enumerate().map(|(k, n)| (n.clone(), V[(k * (step + 1) + step * 2) % V.len()])).collect()
}

/// 数としての値（$T(x)=x$ と置く）
fn value(e: &Expr, f: &str, at: &At) -> Option<f64> {
    Some(match e {
        Expr::Num(v) => *v,
        Expr::Var(v) => *at.get(v)?,
        Expr::Neg(a) => -value(a, f, at)?,
        Expr::Bin(op, a, b) => {
            let (x, y) = (value(a, f, at)?, value(b, f, at)?);
            match op {
                BinOp::Add => x + y,
                BinOp::Sub => x - y,
                BinOp::Mul => x * y,
                BinOp::Div => (y != 0.0).then(|| x / y)?,
                BinOp::Pow => x.powf(y),
            }
        }
        Expr::Apply { name, primes: 0, args } if name == f && args.len() == 1 => value(&args[0], f, at)?,
        _ => return None,
    })
}

/// ベクトルの 1 次式: ベクトルの文字（写した後は `T`）ごとの係数
fn combination(e: &Expr, f: &str, vectors: &[String], at: &At) -> Option<BTreeMap<(bool, String), f64>> {
    let scalar = |e: &Expr| -> Option<f64> {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        (!names.iter().any(|n| vectors.contains(n) || n == f)).then(|| value(e, f, at)).flatten()
    };
    let sum = |a: &Expr, b: &Expr, s: f64| {
        let mut x = combination(a, f, vectors, at)?;
        for (k, c) in combination(b, f, vectors, at)? {
            *x.entry(k).or_insert(0.0) += s * c;
        }
        Some(x)
    };
    let scaled = |v: BTreeMap<(bool, String), f64>, c: f64| v.into_iter().map(|(k, x)| (k, c * x)).collect::<BTreeMap<_, _>>();
    match e {
        // 零ベクトル
        Expr::Num(v) if *v == 0.0 => Some(BTreeMap::new()),
        Expr::Var(v) if v == "vec_0" => Some(BTreeMap::new()),
        Expr::Var(v) if vectors.contains(v) => Some(BTreeMap::from([((false, v.clone()), 1.0)])),
        Expr::Neg(a) => Some(scaled(combination(a, f, vectors, at)?, -1.0)),
        Expr::Bin(BinOp::Add, a, b) => sum(a, b, 1.0),
        Expr::Bin(BinOp::Sub, a, b) => sum(a, b, -1.0),
        Expr::Bin(BinOp::Mul, a, b) => match (scalar(a), scalar(b)) {
            (Some(c), None) => Some(scaled(combination(b, f, vectors, at)?, c)),
            (None, Some(c)) => Some(scaled(combination(a, f, vectors, at)?, c)),
            _ => None,
        },
        Expr::Bin(BinOp::Div, a, b) => Some(scaled(combination(a, f, vectors, at)?, 1.0 / scalar(b).filter(|c| *c != 0.0)?)),
        Expr::Apply { name, primes: 0, args } if name == f && args.len() == 1 => {
            let inner = combination(&args[0], f, vectors, at)?;
            inner.into_iter().map(|((mapped, n), c)| (!mapped).then_some(((true, n), c))).collect()
        }
        _ => None,
    }
}

/// $T(\cdot)$ の中に出てくる文字のうち、係数でないもの: 括弧の中の各項の終わりの文字
fn arguments(e: &Expr, f: &str, out: &mut Vec<String>) {
    fn last(e: &Expr, out: &mut Vec<String>) {
        match e {
            Expr::Var(v) if !out.contains(v) => out.push(v.clone()),
            Expr::Neg(a) | Expr::Bin(BinOp::Div, a, _) => last(a, out),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
                last(a, out);
                last(b, out);
            }
            Expr::Bin(BinOp::Mul, _, b) => last(b, out),
            _ => {}
        }
    }
    let found = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        if let Expr::Apply { name, args, .. } = x {
            if name == f && args.len() == 1 {
                last(&args[0], &mut found.borrow_mut());
            }
        }
        None
    });
    for v in found.into_inner() {
        if !out.contains(&v) {
            out.push(v);
        }
    }
}

pub(super) fn read(p: &mut Page) {
    let Some(f) = words::linear(p) else { return };
    let w = crate::generic::body::written(&f);
    if !p.row.contains(&format!("{w}(")) && !p.row.contains(&format!("{f} (")) && !p.row.contains(&format!("{w} (")) || p.value(&f).is_some() || p.others().any(|l| l.split_once('=').is_some_and(|(h, _)| h.trim_start().starts_with(&w))) {
        return;
    }
    let Some((l, r)) = p.row.split_once('=').filter(|(_, r)| !r.contains('=')) else { return };
    let (Some(l), Some(r)) = (applied(l, &f), applied(r, &f)) else { return };
    // T(v)=0 は v が核に入る条件。線型性の恒等式として反例を探さない。T(0)=0 は引き続き調べる。
    let kernel = |a: &Expr, b: &Expr| {
        matches!(b, Expr::Num(0.0))
            && matches!(a, Expr::Apply { name, primes: 0, args } if *name == f && matches!(args.as_slice(), [Expr::Var(v)] if v != "vec_0"))
    };
    if kernel(&l, &r) || kernel(&r, &l) {
        return;
    }
    let (mut names, mut vectors) = (Vec::new(), Vec::new());
    for e in [&l, &r] {
        e.collect_vars(&mut names);
        arguments(e, &f, &mut vectors);
    }
    names.retain(|n| *n != f && n != "vec_0");
    names.sort();
    names.dedup();
    vectors.extend(names.iter().filter(|n| words::vector(p, n) && !vectors.contains(n)).cloned().collect::<Vec<_>>());
    let shown = crate::expand::screen_name(&f);
    let same = (0..5).map(|k| {
        let at = sample(&names, k);
        let (a, b) = (combination(&l, &f, &vectors, &at)?, combination(&r, &f, &vectors, &at)?);
        let keys: std::collections::BTreeSet<_> = a.keys().chain(b.keys()).cloned().collect();
        Some(keys.iter().all(|k| (a.get(k).unwrap_or(&0.0) - b.get(k).unwrap_or(&0.0)).abs() < 1e-9))
    }).collect::<Option<Vec<bool>>>();
    if same.is_some_and(|s| s.iter().all(|s| *s)) {
        p.answer(format!("成り立つ（真）。{shown} は線型写像なので、{shown}(au + bv) = a{shown}(u) + b{shown}(v) でそろえると、両辺は同じです"));
        return;
    }
    // 反例: V = W = ℝ、T(x) = x
    for k in 0..5 {
        let at = sample(&names, k);
        if let (Some(a), Some(b)) = (value(&l, &f, &at), value(&r, &f, &at)) {
            if (a - b).abs() > 1e-9 {
                let with = at.iter().map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、");
                p.answer(format!("成り立たない（偽）。反例: V = W = ℝ、{shown}(x) = x で、{with} のとき、左辺 {a}・右辺 {b}"));
                return;
            }
        }
    }
}

/// 写像の値 `T(…)` を、関数の呼び出しとして読んだ式
fn applied(text: &str, f: &str) -> Option<Expr> {
    // 名前の積 T·(u+v) と読まないように、関数の名前と知らせて読む
    let e = crate::parser::parse_with(text, &[f.to_string()]).ok()?;
    let out = e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Mul, a, b) if matches!(&**a, Expr::Var(v) if v == f) => Some(Expr::Apply { name: f.to_string(), primes: 0, args: vec![(**b).clone()] }),
        _ => None,
    });
    let mut names = Vec::new();
    out.collect_vars(&mut names);
    (!names.iter().any(|n| n == f)).then_some(out)
}
