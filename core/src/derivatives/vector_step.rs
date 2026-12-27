//! ベクトルのまま書いた極限 $\lim_{\mathbf h\to(0,0)}$・$\lim_{h\to0}\frac{\lvert F(p+h)-F(p)-Ah\rvert}{\lvert h\rvert}$（写像の微分の定義）を、
//! 成分の文字の極限 `@mlim((h1,h2),(0,0))` に開く。
//!
//! $h$ がベクトルかは、近づく先が組か、2 変数・3 変数の関数に 1 つの引数 $F(\dots h\dots)$ として渡していることで決める。
//! 中身の $h$ は組 $(h_1,h_2)$ に替えるだけなので、$\lvert h\rvert$・$Ah$・$DF(p)h$・$h\cdot v$ は、今までのベクトルの計算がそのまま読む

use super::{function, letter};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// 極限の中身の終わりの字句の次: 括弧 1 組か、括弧の外の関係・足し引きまで
fn body_end(s: &Scan, from: usize) -> usize {
    let mut k = from;
    while k < s.len_tokens() {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => match s.close(k) {
                Some(e) => k = e + 1,
                None => return s.len_tokens(),
            },
            Some(Tok::Rel(_) | Tok::Comma | Tok::RParen | Tok::Semi) => return k,
            Some(Tok::Plus | Tok::Minus) if k > from => return k,
            _ => k += 1,
        }
    }
    k
}

/// 近づける文字: `h`・`{vec_h}`（太字）と、$\lVert h\rVert\to0$ の `(@norm(h))`
fn letter_at(s: &Scan, k: usize) -> Option<String> {
    match s.tok(k)? {
        Tok::Var(v) => Some(v.clone()),
        Tok::LParen => match (s.tok(k + 1), s.tok(k + 2), s.tok(k + 3), s.tok(k + 4), s.tok(k + 5)) {
            (Some(Tok::Op(n)), Some(Tok::LParen), Some(Tok::Var(v)), Some(Tok::RParen), Some(Tok::RParen)) if n == "norm" => Some(v.clone()),
            (Some(Tok::Func(crate::functions::Func::Abs)), Some(Tok::LParen), Some(Tok::Var(v)), Some(Tok::RParen), Some(Tok::RParen)) => Some(v.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// $F(p+h)$ のように、$h$ を足した 1 つの引数を受ける関数の、変数の数（2 か 3）
fn taken_by(s: &Scan, h: &str, from: usize, to: usize, sheet: &Sheet) -> Option<usize> {
    (from..to).find_map(|k| {
        let Some(Tok::Var(f)) = s.tok(k) else { return None };
        if s.tok(k + 1) != Some(&Tok::LParen) {
            return None;
        }
        let end = s.close(k + 1)?;
        let args = s.arguments(k + 1, end);
        let [one] = args.as_slice() else { return None };
        let n = function(sheet, f)?.0.len();
        let inside = Scan::new(one)?;
        // p + h の h はベクトル、p + tv の t は数
        let alone = inside.uses(h).any(|j| {
            let before = j.checked_sub(1).and_then(|i| inside.tok(i));
            matches!(before, None | Some(Tok::Plus | Tok::Minus | Tok::LParen)) && matches!(inside.tok(j + 1), None | Some(Tok::Plus | Tok::Minus | Tok::RParen | Tok::Eof))
        });
        ((2..=3).contains(&n) && alone).then_some(n)
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !["@lim(", "@mlim("].iter().any(|h| line.contains(h)) {
        return Ok(None);
    }
    let mut now: Option<String> = None;
    while let Some(t) = once(now.as_deref().unwrap_or(line), sheet, notes) {
        now = Some(t);
    }
    Ok(now)
}

fn once(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let s = Scan::new(line)?;
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "lim" || o == "mlim") || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let Some(close) = s.close(k + 1) else { continue };
        let args = s.arguments(k + 1, close);
        let ([_, to], Some(h)) = (args.as_slice(), letter_at(&s, k + 2)) else { continue };
        let h = &h;
        // 太字の x → (a, b) は、今までの多変数の極限の道
        if h == "vec_x" {
            continue;
        }
        let end = body_end(&s, close + 1);
        let Some(target) = Scan::new(to) else { continue };
        let listed = (target.tok(0) == Some(&Tok::LParen) && target.close(0) == Some(target.len_tokens() - 1)).then(|| target.arguments(0, target.len_tokens() - 1)).filter(|p| (2..=3).contains(&p.len()));
        let point = match listed {
            Some(p) => p,
            // h → 0（零ベクトル）
            None if matches!(to.trim(), "0" | "(0)" | "{vec_0}") => match taken_by(&s, h, close + 1, end, sheet) {
                Some(n) => vec!["0".to_string(); n],
                None => continue,
            },
            None => continue,
        };
        let mut busy = vec![line.to_string()];
        let parts: Vec<String> = point
            .iter()
            .map(|_| {
                let l = letter(sheet, &busy.iter().map(String::as_str).collect::<Vec<_>>());
                busy.push(l.clone());
                l
            })
            .collect();
        let tuple = format!("({})", parts.join(","));
        let mut out = s.chars(0, s.start(k));
        out.push_str(&format!("@mlim({tuple},({})) ", point.join(",")));
        let mut from = s.end(close);
        for j in s.uses(h).filter(|j| (close + 1..end).contains(j)) {
            out.push_str(&s.chars(from, s.start(j)));
            // Ah・DF(p)h は積（A(h1,h2) を呼び出しと読ませない）
            if matches!(s.tok(j - 1), Some(Tok::Var(_) | Tok::Num(_) | Tok::RParen | Tok::RMat)) {
                out.push('*');
            }
            out.push_str(&tuple);
            from = s.end(j);
        }
        out.push_str(&s.chars(from, s.len()));
        let shown = crate::expand::screen_name(h);
        notes.push(format!("{shown} は {} 成分のベクトル {tuple} と読みました", point.len()));
        return Some(out);
    }
    None
}
