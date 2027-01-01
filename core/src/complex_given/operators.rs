//! 微分の作用素だけの等式 $\partial_{\bar z}=\frac12(\partial_x+i\partial_y)$・$\Delta=4\partial_z\partial_{\bar z}$。
//!
//! 定数係数の作用素は、$\partial_x,\partial_y$ を文字 $p,q$ と見た多項式と同じ計算になる（$\partial_z=\frac12(p-iq)$、$\partial_{\bar z}=\frac12(p+iq)$、$\Delta=p^2+q^2$）。
//! 等しいのは、多項式として等しいときだけ

use fieldnum::trees::CollectTree as _;
use crate::exact::num::Rat;
use crate::generic::Scan;
use crate::parser::{Constant, Expr, Tok};
use crate::textbook::chance::poly::{read, Frac, Poly};

/// 作用素だけの辺を、文字 p・q の式の文に。ほかのものがあれば None
fn symbols(side: &str, met: &mut bool) -> Option<String> {
    let s = Scan::new(side)?;
    let mut out = String::new();
    let mut k = 0;
    while let Some(tok) = s.tok(k) {
        match tok {
            Tok::Op(op) if op == "diff" => {
                let end = s.close(k + 1)?;
                let args = s.arguments(k + 1, end);
                let (v, times) = match args.as_slice() {
                    [v] => (v.as_str(), "1"),
                    [v, n] => (v.as_str(), n.as_str()),
                    _ => return None,
                };
                let sign = match v.trim_matches(['{', '}']) {
                    "x" => "p",
                    "y" => "q",
                    "z" => "((p-i*q)/2)",
                    "bar_z" => "((p+i*q)/2)",
                    _ => return None,
                };
                let times: u32 = times.parse().ok()?;
                out.push_str(&format!("*({sign}^{times})"));
                *met = true;
                k = end + 1;
                continue;
            }
            Tok::Var(n) if n == "Delta" => {
                out.push_str("*(p^2+q^2)");
                *met = true;
            }
            Tok::Var(_) => return None,
            _ => out.push_str(&s.chars(s.start(k), s.end(k))),
        }
        k += 1;
    }
    // 始め・括弧の始め・符号の後の「*」は要らない
    for head in ["(", "+", "-", "/", "*"] {
        while out.contains(&format!("{head}*")) {
            out = out.replace(&format!("{head}*"), head);
        }
    }
    Some(out.trim_start_matches('*').to_string())
}

/// 微分の段より先に読む（[`crate::derivatives`] の入口）
pub(crate) fn read_row(line: &str, _: &crate::textbook::Sheet, _: &mut Vec<String>) -> crate::textbook::Read {
    Ok(row(line.trim()).map(|(_, kind)| crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() })))
}

/// 行が作用素だけの等式なら、真か偽かと、答えの文
fn row(source: &str) -> Option<(bool, String)> {
    if !(source.contains("@diff(") && source.contains('z')) || source.contains(['<', '>', '⇒', '∈', '⦃']) {
        return None;
    }
    let (l, r) = source.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let mut met = [false; 2];
    let (l, r) = (symbols(l, &mut met[0])?, symbols(r, &mut met[1])?);
    if met != [true; 2] {
        return None;
    }
    let polynomial = |t: &str| {
        let e = crate::parser::parse(t).ok()?.rewrite(&|x| matches!(x, Expr::Const(Constant::I)).then(|| Expr::Var("#i".into())));
        read(&e, &|n| matches!(n, "p" | "q" | "#i").then(|| Frac::of(Poly::var(n))))
    };
    let d = polynomial(&l)?.sub(&polynomial(&r)?)?.0;
    // i² = −1
    let mut rest = Poly::num(Rat::ZERO);
    for (key, c) in &d.0 {
        let times = key.get("#i").copied().unwrap_or(0);
        let mut key = key.clone();
        key.remove("#i");
        if times % 2 == 1 {
            key.insert("#i".into(), 1);
        }
        let c = if times % 4 >= 2 { -c.clone() } else { c.clone() };
        rest = rest.add(&Poly([(key, c)].into_iter().collect_tree()));
    }
    Some(if rest.is_zero() {
        (true, "成り立つ（真）。どの滑らかな関数に作用させても同じ（∂_z = ½(∂_x − i∂_y)、∂_z̄ = ½(∂_x + i∂_y) として、作用素の多項式を比べました）".into())
    } else {
        (false, "成り立たない（偽）。作用させる関数によって違います（∂_z = ½(∂_x − i∂_y)、∂_z̄ = ½(∂_x + i∂_y) として、作用素の多項式を比べました）".into())
    })
}
