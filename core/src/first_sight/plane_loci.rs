//! 絶対値・共役・実部・虚部のある、複素数 $z$ の等式 $\lvert z+1\rvert=2\lvert z-2\rvert$・$z\bar z=4$・$z+\bar z=2$ の表す図形。
//!
//! 解は平面の曲線なので、実数の解だけを並べると違う答えに見える。$z=x+iy$ と置いて両辺（絶対値だけの辺は両辺とも 2 乗して）を
//! $x,y$ の 2 次式に開き、$A(x^2+y^2)+Bx+Cy+D=0$ の形なら、円の中心と半径・直線の式を答える。
//! 係数が有理数でない式・ほかの形の曲線では、何も言わない

use crate::diff::{add, mul, sub};
use crate::exact::latex::{to_latex, Style};
use crate::exact::num::Rat;
use crate::exact::term::{self, Atom, Term};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// $z$ の式で、値が $z$ のほかの部分（共役・絶対値・実部・虚部）にもよるか
pub(crate) fn planar(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Call(Func::Abs | Func::Conj | Func::Re | Func::Im | Func::Arg, v) if v.iter().any(|a| a.uses_var("z"))));
        None
    });
    hit.get()
}

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

/// 実部と虚部（$z=x+iy$）
fn parts(e: &Expr) -> Option<[Expr; 2]> {
    let zero = || num(0.0);
    Some(match e {
        Expr::Num(_) => [e.clone(), zero()],
        Expr::Const(Constant::I) => [zero(), num(1.0)],
        Expr::Var(n) if n == "z" => [Expr::Var("x".into()), Expr::Var("y".into())],
        Expr::Neg(a) => parts(a)?.map(|p| sub(zero(), p)),
        Expr::Bin(BinOp::Add, a, b) => {
            let ([a, c], [b, d]) = (parts(a)?, parts(b)?);
            [add(a, b), add(c, d)]
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let ([a, c], [b, d]) = (parts(a)?, parts(b)?);
            [sub(a, b), sub(c, d)]
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let ([a, c], [b, d]) = (parts(a)?, parts(b)?);
            [sub(mul(a.clone(), b.clone()), mul(c.clone(), d.clone())), add(mul(a, d), mul(c, b))]
        }
        Expr::Bin(BinOp::Div, a, b) if matches!(**b, Expr::Num(v) if v != 0.0) => parts(a)?.map(|p| Expr::Bin(BinOp::Div, Box::new(p), b.clone())),
        // |u|²
        Expr::Bin(BinOp::Pow, a, k) if matches!((&**a, &**k), (Expr::Call(Func::Abs, _), Expr::Num(v)) if *v == 2.0) => {
            let Expr::Call(_, v) = &**a else { return None };
            [norm(v.first()?)?, zero()]
        }
        Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(v) if v == 2.0) => parts(&Expr::Bin(BinOp::Mul, a.clone(), a.clone()))?,
        Expr::Call(Func::Conj, v) => {
            let [a, b] = parts(v.first()?)?;
            [a, sub(zero(), b)]
        }
        Expr::Call(Func::Re, v) => [parts(v.first()?)?[0].clone(), zero()],
        Expr::Call(Func::Im, v) => [parts(v.first()?)?[1].clone(), zero()],
        _ => return None,
    })
}

/// $\lvert u\rvert^2$
fn norm(u: &Expr) -> Option<Expr> {
    let [a, b] = parts(u)?;
    Some(add(mul(a.clone(), a), mul(b.clone(), b)))
}

/// 0 以上の数と絶対値 1 つの積の 2 乗
fn square(e: &Expr) -> Option<Expr> {
    match e {
        Expr::Num(v) if *v >= 0.0 => Some(mul(e.clone(), e.clone())),
        Expr::Call(Func::Abs, v) => norm(v.first()?),
        Expr::Bin(BinOp::Mul, a, b) => Some(mul(square(a)?, square(b)?)),
        Expr::Bin(BinOp::Div, a, b) if matches!(**b, Expr::Num(v) if v > 0.0) => Some(Expr::Bin(BinOp::Div, Box::new(square(a)?), Box::new(square(b)?))),
        _ => None,
    }
}

/// 厳密な答えの LaTeX（円の中心と半径・直線の式）
pub(crate) fn locus(l: &Expr, r: &Expr) -> Option<String> {
    if !planar(l) && !planar(r) {
        return None;
    }
    let gaps = match (square(l), square(r)) {
        (Some(a), Some(b)) => vec![sub(a, b)],
        _ => {
            let ([a, c], [b, d]) = (parts(l)?, parts(r)?);
            vec![sub(a, b), sub(c, d)]
        }
    };
    let names = ["x".to_string(), "y".to_string()];
    let mut found = None;
    for g in gaps {
        let p = crate::judge::polynomial_of(&g, &names)?;
        if p.t.values().all(Rat::is_zero) {
            continue;
        }
        // 実部と虚部の両方に条件があれば、曲線ではない
        if found.replace(p).is_some() {
            return None;
        }
    }
    let p = found?;
    let of = |i: u32, j: u32| p.t.iter().find(|(m, _)| m.first().copied().unwrap_or(0) == i && m.get(1).copied().unwrap_or(0) == j).map_or(Rat::ZERO, |(_, c)| c.clone());
    if p.t.iter().any(|(m, c)| !c.is_zero() && m.iter().sum::<u32>() > 2) || !of(1, 1).is_zero() || of(2, 0) != of(0, 2) {
        return None;
    }
    let (a, b, c, d) = (of(2, 0), of(1, 0), of(0, 1), of(0, 0));
    let st = Style { decimal: false, input: false };
    let number = |t: &Term| to_latex(t, &st);
    if a.is_zero() {
        // 直線 bx+cy+d=0
        let over = |k: &Rat| number(&Term::Num(-(d.clone() / k.clone())));
        let latex = match (b.is_zero(), c.is_zero()) {
            (false, true) => format!("\\operatorname{{Re}}z={}", over(&b)),
            (true, false) => format!("\\operatorname{{Im}}z={}", over(&c)),
            (false, false) => {
                // y=px+q の形
                let slope = Term::Num(-(b.clone() / c.clone()));
                let line = term::add(vec![term::mul(vec![slope, Term::Sym("x".into())]), Term::Num(-(d.clone() / c.clone()))]);
                format!("y={}\\quad\\left(z=x+yi\\right)", number(&line))
            }
            _ => return None,
        };
        return Some(latex);
    }
    let half = |k: &Rat| -(k.clone() / (a.clone() * Rat::from(2)));
    let (p, q) = (half(&b), half(&c));
    let under = p.clone() * p.clone() + q.clone() * q.clone() - d / a;
    let center = term::add(vec![Term::Num(p), term::mul(vec![Term::Num(q), Term::Atom(Atom::I)])]);
    Some(match crate::exact::num::sign(&under) {
        1 => {
            let radius = term::pow(Term::Num(under), Term::rat(1, 2));
            format!("\\text{{中心 }}{},\\ \\text{{半径 }}{}", number(&center), number(&radius))
        }
        0 => format!("z={}", number(&center)),
        _ => "\\text{解はありません}".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn latex(line: &str) -> Option<String> {
        let (l, r) = line.split_once('=').unwrap();
        locus(&crate::parser::parse(l).unwrap(), &crate::parser::parse(r).unwrap())
    }

    #[test]
    fn circles_and_lines() {
        for (line, want) in [
            // |z+1|=2|z-2| ⇔ (x-3)²+y²=4
            ("abs(z+1)=2 abs(z-2)", "\\text{中心 }3,\\ \\text{半径 }2"),
            ("abs(z-1)=2", "\\text{中心 }1,\\ \\text{半径 }2"),
            ("z conj(z)=4", "\\text{中心 }0,\\ \\text{半径 }2"),
            ("abs(z)^(2)=z+conj(z)", "\\text{中心 }1,\\ \\text{半径 }1"),
            ("z+conj(z)=2", "\\operatorname{Re}z=1"),
            ("abs(z)=abs(z-4)", "\\operatorname{Re}z=2"),
            ("abs(z-i)=abs(z+i)", "\\operatorname{Im}z=0"),
            ("abs(z-3)=0", "z=3"),
        ] {
            assert_eq!(latex(line).as_deref(), Some(want), "{line}");
        }
        // |z-i|=2|z+i| ⇔ x²+(y+5/3)²=16/9
        let t = latex("abs(z-i)=2 abs(z+i)").unwrap();
        assert!(t.contains("\\frac{5}{3}") && t.contains("\\frac{4}{3}"), "{t}");
        // z だけの方程式・楕円・複素数の条件 2 つ
        for line in ["z^(2)=4", "abs(z-1)+abs(z+1)=4", "conj(z)=i"] {
            assert_eq!(latex(line), None, "{line}");
        }
    }
}
