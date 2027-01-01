//! 省いた「どの定数でも」を補ってよくない名前のある ∀・∃ の文。
//!
//! - 決めていない関数: $\forall x\forall y\forall t\ F((1-t)x+ty)\le(1-t)F(x)+tF(y)$ の $F$・$\forall x,y\ \Delta u(x,y)=0$ の $u$。
//!   定数 $F$ と $x$ の積と読むと、どの関数でも凸・連続・調和になってしまう
//! - 決めていない行列: $\exists\lambda\,\exists v\in\mathbb R^2\ (v\ne0\land Av=\lambda v)$ の $A$。数と読むと、どの $A$ にも固有値がある
//!
//! $h(a+b)=ha+hb$ のように、括弧の付かない使い方もある名前は、今までどおり定数と読む

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::Tok;

const FUNCTIONS: [&str; 10] = ["f", "g", "h", "F", "G", "H", "phi", "psi", "Phi", "Psi"];

/// 文 `s` の、そういう名前（無ければ None）
pub(super) fn first(s: &Scan, params: &Params) -> Option<String> {
    let free = |n: &str| !params.contains_key(n) && !crate::expand::is_defined(n);
    let all = 0..s.len_tokens();
    let name = |k: usize| match s.tok(k) {
        Some(Tok::Var(n)) if free(n) => Some(n.as_str()),
        _ => None,
    };
    let calls = |k: usize| s.tok(k + 1) == Some(&Tok::LParen);
    // 括弧の中が $(x,y)$ のように 2 つ以上なら、名前によらず関数
    let pair = |k: usize| {
        s.close(k + 1).is_some_and(|end| {
            let mut depth = 0;
            (k + 2..end).any(|j| {
                match s.tok(j) {
                    Some(Tok::LParen) => depth += 1,
                    Some(Tok::RParen) => depth -= 1,
                    _ => {}
                }
                depth == 0 && s.tok(j) == Some(&Tok::Comma)
            })
        })
    };
    let always = |n: &str| all.clone().all(|j| name(j) != Some(n) || calls(j));
    // 組を動く文字 $v\in\mathbb R^2$（画面からは $[-\infty,\infty]\times[-\infty,\infty]$）
    let tuples: Vec<&str> = all
        .clone()
        .filter_map(|k| match (s.tok(k), s.tok(k + 1)) {
            (Some(Tok::Var(v)), Some(Tok::Sym('∈'))) => {
                let end = (k + 2..s.len_tokens()).find(|j| s.tok(*j) == Some(&Tok::RParen))?;
                (k + 2..end).any(|j| s.tok(j) == Some(&Tok::Cross) || s.tok(j) == Some(&Tok::Sym('ℝ')) && s.tok(j + 1) == Some(&Tok::Caret)).then_some(v.as_str())
            }
            _ => None,
        })
        .collect();
    let found = all.clone().find(|k| {
        name(*k).is_some_and(|n| {
            let function = calls(*k) && (pair(*k) || FUNCTIONS.contains(&n) && always(n));
            let matrix = n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) && matches!(s.tok(k + 1), Some(Tok::Var(v)) if tuples.contains(&v.as_str()));
            function || matrix
        })
    });
    found.and_then(name).map(String::from)
}
