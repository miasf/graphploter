//! 媒介変数の行 $x=a(t-\sin t)$・$y=a(1-\cos t)$ の下の $\frac{dx}{dt}$・$\frac{d^2y}{dt^2}$・$\frac{dy}{dx}$。
//!
//! 弧長 $\int_\alpha^\beta\sqrt{\left(\frac{dx}{dt}\right)^2+\left(\frac{dy}{dt}\right)^2}\,dt=8a$ の $x,y$ は、決めていない関数でも座標でもなく、
//! 上の行の式。$\frac{dy}{dx}$ は $\frac{dy/dt}{dx/dt}$。行が 2 つとも無ければ、何もしない

use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// 上の行 `x=…t…` の右辺
fn given(sheet: &Sheet, own: &str, v: &str) -> Option<String> {
    let mut found = sheet.lines.iter().filter(|l| l.trim() != own.trim()).filter_map(|l| {
        let (h, body) = l.split_once('=')?;
        let plain = !body.contains(['=', '<', '>', '≤', '≥', '≠', '∈', ';', ',', '\'']) && !body.contains("@diff");
        (h.trim() == v && plain && Scan::new(body)?.names().iter().any(|n| n == "t")).then(|| body.trim().to_string())
    });
    let one = found.next()?;
    found.next().is_none().then_some(one)
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(opened(line, sheet, notes))
}

fn opened(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !line.contains("@diff(") || sheet.params.contains_key("t") || !sheet.lines.iter().any(|l| l.trim_start().starts_with(['x', 'y', 'z']) && l.contains('t')) {
        return None;
    }
    let s = Scan::new(line)?;
    let name = |k: usize| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.as_str()) } else { None };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    let mut used: Vec<String> = Vec::new();
    while k < s.len_tokens() {
        let here = k;
        k += 1;
        if !matches!(s.tok(here), Some(Tok::Op(o)) if o == "diff") {
            continue;
        }
        let Some(end) = s.close(here + 1) else { continue };
        let (Some(by), Some(v)) = (name(here + 2), name(end + 1)) else { continue };
        if !matches!(v, "x" | "y" | "z") || s.tok(end + 2) == Some(&Tok::LParen) || v == by {
            continue;
        }
        let body = given(sheet, line, v)?;
        let new = if by == "t" {
            format!("({} ({body}))", s.chars(s.start(here), s.end(end)))
        } else if by == "x" && end == here + 3 {
            format!("((@diff(t) ({body}))/(@diff(t) ({})))", given(sheet, line, "x")?)
        } else {
            return None;
        };
        for n in [v, by].into_iter().filter(|n| *n != "t") {
            if !used.iter().any(|u| u == n) {
                used.push(n.to_string());
            }
        }
        out += &s.chars(from, s.start(here));
        out += &new;
        from = s.end(end + 1);
        k = end + 2;
    }
    if used.is_empty() {
        return None;
    }
    out += &s.chars(from, s.len());
    // 微分していない x・y の残る行 y''=-ω²y は、関数の式を入れて確かめる道で
    if Scan::new(&out)?.names().iter().any(|n| used.contains(n)) {
        return None;
    }
    used.sort();
    notes.push(format!("{} は、上の行の t の式です", used.join("・")));
    Some(out)
}
