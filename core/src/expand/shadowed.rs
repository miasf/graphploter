//! スライダーと同じ名前の、∫・Σ・微分・点での値の変数。
//!
//! 展開の途中で「数とスライダーだけの式」は、桁を保つために先に数にする（ベクトルの長さ・内積・跡・和）。スライダー $s=0.5$ があるときの
//! $\int_0^1\lVert(s,1)\rVert\,ds$ の中の $s$ は動く変数なので、数にしてはいけない（前は長さが $\sqrt{0.5^2+1}$ に固まり、
//! 積分も $\frac d{ds}\lVert r(s)\rVert$ も違う値になっていた）。展開器は、ここで見つけた名前を中身の間だけ覚える
//! （`Expander::shadows`）。範囲・点の側に書いた同じ文字 $\int_0^sf(s)\,ds$ は、今までどおりスライダーの値

use crate::eval::Params;
use crate::parser::{binds, Expr};

/// 端が微分の文字の積の積分 $\frac d{dt}\prod_0^t(I+A(s)\,ds)=A(t)\prod_0^t(I+A(s)\,ds)$。積の積分は端が数のときだけ計算できるので、
/// 文字のまま微分できない。t の今の値での導関数を、この式で（前は、値を先に数にして 0 と微分していた）
pub(super) fn moving_end(e: &Expr, params: &Params) -> Option<Expr> {
    use crate::views::product_integral as product;
    let Expr::Binder { op, var, args, body } = e else { return None };
    if op != "diff" || !args.is_empty() || !params.contains_key(var) {
        return None;
    }
    let (kind, s, lo, hi, inside) = match &**body {
        Expr::Op { op, args } if product::is_name(op) => match args.as_slice() {
            [Expr::Var(s), lo, hi, inside] => (op, s, lo, hi, inside),
            _ => return None,
        },
        Expr::Binder { op, var: s, args, body } if product::is_name(op) => match args.as_slice() {
            [lo, hi] => (op, s, lo, hi, &**body),
            _ => return None,
        },
        _ => return None,
    };
    if *hi != Expr::Var(var.clone()) || lo.uses_var(var) || inside.uses_var(var) && s != var {
        return None;
    }
    let a = product::generator(kind, inside, params).ok()?;
    let now = a.substitute(&|n| (n == s).then(|| Expr::Var(var.clone())));
    Some(Expr::Bin(crate::parser::BinOp::Mul, Box::new(now), body.clone()))
}

/// 式 `e` の変数のうち、スライダーと同じ名前でまだ覚えていないものと、範囲・点の側の同じ文字をスライダーの値にした式
pub(super) fn of(e: &Expr, params: &Params, known: &[String]) -> Option<(Vec<String>, Expr)> {
    if params.is_empty() {
        return None;
    }
    let same = |n: &String| params.contains_key(n) && !known.contains(n);
    // スライダーの値は実数のときだけ（複素数のスライダーは、書いたまま）
    let outer = |a: &Expr, names: &[String]| {
        a.substitute(&|v| {
            let c = params.get(v).filter(|c| c.im == 0.0 && names.iter().any(|n| n == v))?;
            super::note_param(v);
            Some(Expr::Num(c.re))
        })
    };
    match e {
        Expr::Binder { op, var, args, body } if same(var) => {
            let names = vec![var.clone()];
            let args = if binds(op) { args.iter().map(|a| outer(a, &names)).collect() } else { args.clone() };
            Some((names, Expr::Binder { op: op.clone(), var: var.clone(), args, body: body.clone() }))
        }
        // 点での値 @at(式, s, 2)
        Expr::Op { op, args } if op == "at" && args.len() >= 3 => {
            let mut names: Vec<String> = Vec::new();
            for pair in args[1..].chunks(2) {
                pair[0].collect_vars(&mut names);
            }
            names.retain(same);
            if names.is_empty() {
                return None;
            }
            let args = args.iter().enumerate().map(|(k, a)| if k > 0 && k % 2 == 0 { outer(a, &names) } else { a.clone() }).collect();
            Some((names, Expr::Op { op: op.clone(), args }))
        }
        // 領域の積分 @intset((s, t), 条件…, 中身) の、点の文字
        Expr::Op { op, args } if op == "intset" => {
            let mut names: Vec<String> = Vec::new();
            match args.first()? {
                Expr::Var(n) => names.push(n.clone()),
                Expr::Tuple(v) => {
                    for x in v {
                        let Expr::Var(n) = x else { return None };
                        names.push(n.clone());
                    }
                }
                _ => return None,
            }
            names.retain(same);
            (!names.is_empty()).then(|| (names, e.clone()))
        }
        _ => None,
    }
}
