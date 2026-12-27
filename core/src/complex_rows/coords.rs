//! $\bar z$ を書いていない偏微分 $\frac\partial{\partial z_1}(z_1z_2)$・$\partial_z\lvert z\rvert^2$ の、番号の付いた文字と $\lvert z\rvert$ の中の文字も、複素数の座標と読む。
//!
//! 複素数の座標の微分は、微分形式の道（`forms/complex.rs`）が $\bar z$ などのしるしのある行で計算する。しるしの無い行に、値の変わらない
//! しるし $0\cdot\bar z_1$ を足して、同じ道に渡す。実数の座標 $x,y$・決めた名前・スライダーのある行は、そのまま

use super::*;

/// `@diff(z_1) …` の並びの、微分する文字と、相手の始まりの字句
fn chain(s: &Scan, mut k: usize) -> Option<(Vec<String>, usize)> {
    let mut by = Vec::new();
    while matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && s.tok(k + 1) == Some(&Tok::LParen) {
        let Some(Tok::Var(v)) = s.tok(k + 2) else { return None };
        by.push(v.clone());
        k = s.close(k + 1)? + 1;
    }
    (!by.is_empty() && k < s.len_tokens()).then_some((by, k))
}

/// 片側の文に、しるしを足す
fn marked(side: &str, page: &Page) -> Option<String> {
    let s = Scan::new(side)?;
    let (by, from) = chain(&s, 0)?;
    let letters = s.names();
    let complex = |v: &String| {
        let (head, digits) = v.split_at(1);
        matches!(head, "z" | "w") && digits.bytes().all(|b| b.is_ascii_digit()) && !page.taken(v)
    };
    if !letters.iter().all(complex) {
        return None;
    }
    // 番号の付いた文字だけか、大きさ・実部・虚部のある式
    let numbered = letters.iter().all(|v| v.len() > 1);
    let sized = (from..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Func(crate::functions::Func::Abs | crate::functions::Func::Re | crate::functions::Func::Im))));
    if !numbered && !sized {
        return None;
    }
    let bar = by.iter().map(|v| if v.len() == 1 { format!("0*{{bar_{v}}}") } else { format!("0*{{bar_{}{}}}", &v[..1], &v[1..]) }).next()?;
    // 相手: 括弧 1 つか、足し算の無い積の終わりまで
    let last = s.len_tokens() - 1;
    let end = if s.tok(from) == Some(&Tok::LParen) && s.close(from)? < last {
        // (…)^2・(…)z は、どこまでが相手かが決まらない
        return None;
    } else {
        last
    };
    if s.tok(from) != Some(&Tok::LParen) && (from..=end).any(|k| s.around(k).is_empty() && matches!(s.tok(k), Some(Tok::Plus | Tok::Minus))) {
        return None;
    }
    Some(format!("{}({}+{bar})", s.until(from), s.from(from)))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, line) in rows.iter().enumerate().filter(|(_, l)| l.contains("@diff(") && !l.contains("bar_") && !l.contains("conj")) {
        let line = line.trim();
        let new = match sides(line) {
            Some((a, b)) => match (marked(a, page), marked(b, page)) {
                (None, None) => None,
                (p, q) => Some(format!("{}={}", p.unwrap_or(a.into()), q.unwrap_or(b.into()))),
            },
            None if !line.contains(['=', '<', '>', '≠', '∈']) => marked(line, page),
            None => None,
        };
        if let Some(t) = new {
            edit.rows.push((r, t, Told::default()));
        }
    }
    Ok(edit)
}
