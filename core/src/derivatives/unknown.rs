//! 式を決めていない関数の微分 $\frac d{dx}f(x)$・$\frac d{dx}\{f(x)g(x)\}$・$\frac d{dx}f(g(x))$・$\frac d{dx}f^{-1}(x)$ の、微分の公式のままの答え。
//!
//! 括弧の前の $f,g,h,F,G,H,\varphi,\psi$（と、微分する文字を引数にした $u(x)$・$y(t)$）は、どの行も決めていなければ、数ではなく関数（$f\cdot x$ と読むと、$\frac d{dx}f(x)=f$ という誤った答えになる）。
//! 計算は [`super::formula`]。計算できない形は、定義の行を足す案内にする

use std::collections::BTreeSet;

use super::{answer, formula, Answer};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

const NAMES: [&str; 8] = ["f", "g", "h", "F", "G", "H", "phi", "psi"];

/// 括弧の前にある、決めていない関数の名前か。`f^(-1)(x)` の f も
fn called(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, bool)> {
    let Some(Tok::Var(v)) = s.tok(k) else { return None };
    if !NAMES.contains(&v.as_str()) || super::taken(sheet, v) || super::function(sheet, v).is_some() || crate::expand::is_defined(v) {
        return None;
    }
    match s.tok(k + 1)? {
        Tok::LParen => Some((v.clone(), false)),
        Tok::Caret if s.tok(k + 2) == Some(&Tok::LParen) => {
            let end = s.close(k + 2)?;
            let inverse = s.chars(s.end(k + 2), s.start(end)).replace(' ', "") == "-1";
            (inverse && s.tok(end + 1) == Some(&Tok::LParen)).then(|| (v.clone(), true))
        }
        _ => None,
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@diff(") || line.contains(|c| "=≠<>≤≥∈∉⦃⟦∧∨¬⇒⇔∣;∀∃…".contains(c)) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let found: Vec<(String, bool)> = (0..s.len_tokens()).filter_map(|k| called(&s, k, sheet)).collect();
    // 微分する文字だけを引数にした座標の字 u(x)v(x)・y(t) も関数
    let moving: Vec<&Tok> = (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Op("diff".into())) && s.tok(k + 1) == Some(&Tok::LParen)).filter_map(|k| s.tok(k + 2)).collect();
    let along: Vec<(usize, String)> = (0..s.len_tokens()).filter_map(|k| match s.tok(k) {
        Some(Tok::Var(v)) if matches!(v.as_str(), "x" | "y" | "z" | "u" | "v" | "w" | "r" | "s") && s.tok(k + 1) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::RParen) && s.tok(k + 2).is_some_and(|a| moving.contains(&a) && Some(a) != s.tok(k)) => Some((k, v.clone())),
        _ => None,
    }).collect();
    if found.is_empty() && along.is_empty() {
        return Ok(None);
    }
    let mut names: BTreeSet<String> = found.iter().map(|f| f.0.clone()).collect();
    for (k, v) in along {
        // ほかの行が決めた y(t) は、その式を入れる道で
        if super::function(sheet, &v).is_some() || sheet.params.contains_key(&v) || crate::expand::is_defined(&v) || sheet.lines.iter().any(|l| l.trim() != line.trim() && l.contains('=') && Scan::new(l).is_some_and(|l| (0..l.len_tokens()).any(|j| l.tok(j) == s.tok(k) && l.tok(j + 1) == Some(&Tok::LParen)))) {
            return Ok(None);
        }
        names.insert(v);
    }
    if found.iter().any(|f| f.1) {
        return Ok(inverse(&s, &names, notes));
    }
    // 全微分 df(x,y)/dt の、引数に t の無い f は、x・y が t の関数のとき。その行が無ければ、0 とは答えない（derivatives/chain.rs）
    let total = (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Op("diff".into())) && s.tok(k + 1) == Some(&Tok::LParen) && s.chars(s.start(k + 1), s.start(k + 2)).contains(' '));
    let still = (0..s.len_tokens()).any(|k| called(&s, k, sheet).is_some() && s.close(k + 1).is_some_and(|e| !(k + 2..e).any(|j| s.tok(j).is_some_and(|t| moving.contains(&t)))));
    if total && still {
        return Ok(None);
    }
    let mut own = Vec::new();
    Ok(formula::row(line, names, sheet, "式のまま計算すると", &mut own).ok().inspect(|_| notes.append(&mut own)))
}

/// $\frac d{dx}f^{-1}(x)=\frac1{f'(f^{-1}(x))}$
fn inverse(s: &Scan, names: &BTreeSet<String>, notes: &mut Vec<String>) -> Option<String> {
    let f = names.iter().next().filter(|_| names.len() == 1)?;
    let text: String = s.chars(0, s.len()).chars().filter(|c| !c.is_whitespace()).collect();
    let v = text.strip_prefix("@diff(")?.split_once(')')?.0.to_string();
    let n = crate::generic::body::written(f);
    let bare = |t: &str| t.chars().filter(|c| !matches!(c, '{' | '}')).collect::<String>();
    let whole = format!("@diff({v}){n}^(-1)({v})");
    if v.chars().count() != 1 || ![whole.clone(), format!("@diff({v})({n}^(-1)({v}))")].iter().any(|w| bare(w) == bare(&text)) {
        return None;
    }
    let (t, l) = (crate::expand::screen_name(f), super::show::name_latex(f));
    notes.push(format!("{t} は、微分できて逆関数のある関数として計算しました（{t}′ が 0 でない所）"));
    Some(answer(Answer { kind: format!("式のまま計算すると: 1/{t}′({t}⁻¹({v}))"), latex: format!("\\frac{{1}}{{{l}'\\left({l}^{{-1}}\\left({v}\\right)\\right)}}") }))
}
