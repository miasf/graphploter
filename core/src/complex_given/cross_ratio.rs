//! 別の行で決めた 4 点の記号 $(z_1,z_2;z_3,z_4)=\frac{(z_1-z_3)(z_2-z_4)}{(z_1-z_4)(z_2-z_3)}$（複比）・$[z_1,z_2,z_3,z_4]=\dots$ を、決めた式に開く。
//!
//! 複比の並べ方は本によって違うので、決めた行があるときだけ読む。$(0,1;2,3)=\frac43$ も、
//! $(T(z_1),T(z_2);T(z_3),T(z_4))=(z_1,z_2;z_3,z_4)$ も、点を式に入れた等式になる

use crate::derivatives::{answer, Answer};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::textbook::{Read, Sheet};

/// 括弧 `at` の中の 4 つの文と、区切りの並び・閉じ括弧
fn four(s: &Scan, at: usize) -> Option<(Vec<String>, Vec<Tok>, usize)> {
    let end = s.close(at)?;
    let (mut depth, mut from, mut args, mut marks) = (0i32, s.end(at), Vec::new(), Vec::new());
    for k in at + 1..end {
        match s.tok(k)? {
            Tok::LParen | Tok::LBracket | Tok::LMat => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RMat => depth -= 1,
            t @ (Tok::Comma | Tok::Semi) if depth == 0 => {
                args.push(s.chars(from, s.start(k)).trim().to_string());
                marks.push(t.clone());
                from = s.end(k);
            }
            _ => {}
        }
    }
    args.push(s.chars(from, s.start(end)).trim().to_string());
    (args.len() == 4 && args.iter().all(|a| !a.is_empty())).then_some((args, marks, end))
}

struct Symbol {
    open: Tok,
    marks: Vec<Tok>,
    letters: Vec<String>,
    body: String,
}

/// 記号を決める行か
fn symbol(line: &str) -> Option<Symbol> {
    let s = Scan::new(line)?;
    let open = s.tok(0).filter(|t| matches!(t, Tok::LParen | Tok::LBracket))?.clone();
    let (args, marks, end) = four(&s, 0)?;
    // 丸括弧は、複比の書き方 (a,b;c,d) だけ（(1,2,3,4) は点）
    if open == Tok::LParen && marks != [Tok::Comma, Tok::Semi, Tok::Comma] || s.tok(end + 1) != Some(&Tok::Rel(Rel::Eq)) {
        return None;
    }
    let letters: Vec<String> = args.iter().map(|a| Some(Scan::new(a).filter(|s| s.len_tokens() == 1)?.names().first()?.clone())).collect::<Option<_>>()?;
    let body = s.from(end + 2);
    let used = Scan::new(&body)?.names();
    let distinct = (0..4).all(|a| (0..a).all(|b| letters[a] != letters[b]));
    (distinct && letters.iter().all(|l| used.contains(l)) && !body.contains('=')).then_some(Symbol { open, marks, letters, body })
}

/// 右辺の 4 つの文字を、いちどに入れ替える
fn put(sym: &Symbol, args: &[String]) -> Option<String> {
    let s = Scan::new(&sym.body)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some(j) = sym.letters.iter().position(|l| l == v) else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({})", args[j]));
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

fn told(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !line.contains([',', ';']) || !line.contains('=') {
        return None;
    }
    let Some(sym) = sheet.lines.iter().filter(|l| l.trim() != line).find_map(|l| symbol(l.trim())) else {
        // 決める行そのもの
        let own = symbol(line).filter(|s| s.open == Tok::LParen)?;
        return Some(answer(Answer { kind: format!("4 点の記号 ({}, {}; {}, {}) の定義（ほかの行のこの記号を、右辺の式に置き換えます）", own.letters[0], own.letters[1], own.letters[2], own.letters[3]), latex: String::new() }));
    };
    let s = Scan::new(line)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let called = k > 0 && matches!(s.tok(k - 1), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_)));
        let found = (s.tok(k) == Some(&sym.open) && !called).then(|| four(&s, k)).flatten().filter(|f| f.1 == sym.marks);
        let Some((args, _, end)) = found else {
            k += 1;
            continue;
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({})", put(&sym, &args)?));
        from = s.end(end);
        k = end + 1;
    }
    (from > 0).then(|| {
        notes.push("4 点の記号は、決めた行の式に置き換えました".into());
        out + &s.chars(from, s.len())
    })
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}
