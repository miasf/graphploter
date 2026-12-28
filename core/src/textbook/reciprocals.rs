//! 決めていない文字の逆数を決める行。収束半径の定義 $\frac1R=\limsup_{n\to\infty}\lvert a_n\rvert^{1/n}$ のように書いたとき、
//! その文字の値を決める行 $R=\frac1{\dots}$ と読む。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\frac1R=c$・$c=\frac1R$ | $R=\frac1c$ |
//! | $R^{-1}=c$ | $R=\frac1c$ |
//!
//! 文字をほかの行かスライダーで決めていれば、今までどおり等しいかの主張。座標の文字（$\frac1x=2$ など）は方程式のまま

use super::{known_names::given, Read, Sheet};
use crate::generic::body::Scan;
use crate::parser::{BinOp, Expr, Rel, Tok};

/// 図の座標として読む文字
const AXES: &[&str] = &["x", "y", "z", "w", "r", "theta", "phi", "t", "s"];

/// 式 `text` が文字 1 つの逆数なら、その文字
fn inverse_of(text: &str) -> Option<String> {
    let one = |e: &Expr| *e == Expr::Num(1.0);
    match crate::parser::parse(text).ok()? {
        Expr::Bin(BinOp::Div, a, b) if one(&a) => match *b {
            Expr::Var(v) => Some(v),
            _ => None,
        },
        Expr::Bin(BinOp::Pow, a, b) => match (*a, *b) {
            (Expr::Var(v), Expr::Neg(k)) if one(&k) => Some(v),
            (Expr::Var(v), Expr::Num(k)) if k == -1.0 => Some(v),
            _ => None,
        },
        _ => None,
    }
}

/// 逆数で決める文字と、もう片側の文
fn sides(line: &str) -> Option<(String, String)> {
    if !line.contains('/') && !line.contains('^') {
        return None;
    }
    let s = Scan::new(line)?;
    let k = s.find_outside(|t| matches!(t, Tok::Rel(_)))?;
    if s.tok(k) != Some(&Tok::Rel(Rel::Eq)) {
        return None;
    }
    let (left, right) = (s.until(k), s.from(k + 1));
    let right_scan = Scan::new(&right)?;
    if right_scan.find_outside(|t| matches!(t, Tok::Rel(_) | Tok::Comma)).is_some() {
        return None;
    }
    let (name, value) = match (inverse_of(&left), inverse_of(&right)) {
        (Some(n), None) => (n, right),
        (None, Some(n)) => (n, left),
        _ => return None,
    };
    let names = Scan::new(&value)?.names();
    let free = !AXES.contains(&name.as_str()) && !names.contains(&name) && !names.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z" | "w" | "theta"));
    // 行列・集合の逆元は、ここでは決めない
    (free && !value.contains(['⟦', '⦃'])).then_some((name, value))
}

/// 分布の行・範囲の行 `U∼…`・`(U,V)∼…`・`U∈…` で決めた文字か
fn chosen(sheet: &Sheet, name: &str) -> bool {
    sheet.lines.iter().any(|l| {
        let Some(s) = Scan::new(l) else { return false };
        let k = s.find_outside(|t| matches!(t, Tok::Sym('∼' | '∈')));
        k.and_then(|k| Scan::new(&s.until(k))).is_some_and(|left| left.names().iter().any(|n| n == name))
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let Some((name, value)) = sides(line) else { return Ok(None) };
    let earlier = sheet.lines.iter().take_while(|l| l.trim() != line.trim()).any(|l| sides(l).is_some_and(|s| s.0 == name));
    // V = 1/U は V の定義。U ~ N(0,1)・U ∈ [0,1] の行の U は決めてある
    let defines = Scan::new(&value).is_some_and(|s| s.len_tokens() == 1 && s.names().iter().any(|n| !given(sheet, n) && !sheet.functions().contains_key(n)));
    if earlier || defines || chosen(sheet, &name) || given(sheet, &name) || sheet.functions().contains_key(&name) {
        return Ok(None);
    }
    let shown = crate::expand::screen_name(&name);
    notes.push(format!("{shown} をほかの行で決めていないので、{shown} = 1/(…) と決める行と読みました"));
    Ok(Some(format!("{}=(1)/({})", crate::generic::body::written(&name), value.trim())))
}
