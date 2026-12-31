//! 定義の行が無い名前の、教科書で決まっている使い方。名前に定義があれば、必ずその定義で読む。
//!
//! | 書き方 | 読み方 |
//! |---|---|
//! | $C(5,2)=10$・$P(5,2)=20$ | 組合せの数・順列の数 |
//! | $B(2,3)=\frac1{12}$ | ベータ関数 |
//! | $(12,18)=6$ | 最大公約数（整数 2 つと、数 1 つの等式） |
//! | $a=(1,2)$, $b=(3,4)$ の下の $(a,b)=11$ | 内積 |
//! | $A=(a_{ij})_{2\times2},\ a_{ij}=i+j$ | 成分の式を、行列の中に書いたもの |
//!
//! どれも、今までは誤りになっていた形だけを読む。読み方は式の下に書く

use super::Edit;
use crate::complex_rows::{Page, Told};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

fn whole(t: &str) -> bool {
    let t = t.trim();
    !t.is_empty() && t.len() < 10 && t.chars().all(|c| c.is_ascii_digit())
}

/// 正の数の書き方（2・0.5・((1)/(2))）
fn positive(t: &str) -> bool {
    let t = t.trim();
    t.chars().any(|c| ('1'..='9').contains(&c)) && t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '/' | '(' | ')'))
}

/// 定義・宣言のある名前か
fn settled(page: &Page, n: &str) -> bool {
    page.params.contains_key(n)
        || page.lines.iter().any(|l| {
            let Some(r) = l.trim_start().strip_prefix(n).map(str::trim_start) else { return false };
            if r.starts_with(['=', ':', '≔', '∈', '∼', '_']) {
                return true;
            }
            // C(n,k)=…・C(n,0)=1 は定義。数だけの C(5,2)=10 は、確かめる等式
            let Some(s) = Scan::new(r).filter(|s| s.tok(0) == Some(&Tok::LParen)) else { return false };
            s.close(0).is_some_and(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq)) && (1..e).any(|k| matches!(s.tok(k), Some(Tok::Var(_)))))
        })
}

/// 番号 `(a_(ij)) , a_(ij)=式` の行列を、`(式)` に
fn entries(line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let k = (0..s.len_tokens()).find(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "matrixof"))?;
    let open = s.close(k + 1)? + 1;
    let close = s.close(open)?;
    if s.tok(open) != Some(&Tok::LParen) || s.tok(close + 1) != Some(&Tok::Comma) {
        return None;
    }
    let entry = s.chars(s.end(open), s.start(close));
    let (head, right) = s.chars(s.end(close + 1), s.len()).split_once('=').map(|(l, r)| (l.trim().to_string(), r.trim().to_string()))?;
    let own = Scan::new(&right)?;
    // 成分の式が、次の「,」や別の関係まで続いていれば、読まない
    let plain = !own.outside(|t| matches!(t, Tok::Comma | Tok::Semi | Tok::Rel(_) | Tok::Sym('∈' | '⇒' | '⇔')));
    let base = head.split('_').next()?.to_string();
    (head == entry.trim() && head.contains('_') && plain && !own.names().contains(&base)).then(|| format!("{}({right})", s.chars(0, s.start(open))))
}

/// 名前 `a` を決める行が、点 `(…, …)` か
fn point(page: &Page, a: &str) -> bool {
    page.lines.iter().any(|l| {
        Scan::new(l).is_some_and(|s| {
            matches!(s.tok(0), Some(Tok::Var(v)) if v == a)
                && s.tok(1) == Some(&Tok::Rel(Rel::Eq))
                && s.tok(2) == Some(&Tok::LParen)
                && s.close(2) == Some(s.len_tokens() - 1)
                && s.arguments(2, s.len_tokens() - 1).len() > 1
        })
    })
}

/// 行 `(p,q)=数` の、2 つの部分と右辺
fn pair(s: &Scan) -> Option<(String, String, String)> {
    let e = s.close(0).filter(|_| s.tok(0) == Some(&Tok::LParen))?;
    let args = s.arguments(0, e);
    let right = s.from(e + 2);
    let r = Scan::new(&right)?;
    let one = !r.outside(|t| matches!(t, Tok::Comma | Tok::Semi | Tok::Rel(_) | Tok::Sym('∈' | '⇒' | '⇔' | '∧' | '∨')));
    // 右辺が点・区間・ベクトルの名前なら、今までの読み方
    let number = !(r.tok(0) == Some(&Tok::LParen) && r.arguments(0, r.close(0)?).len() > 1) && r.names().is_empty();
    (s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq)) && args.len() == 2 && one && number).then(|| (args[0].trim().into(), args[1].trim().into(), right))
}

/// 名前つきの記号 C(5,2)・P(5,2)・B(2,3) を直した文と、読み方
fn called(line: &str, page: &Page) -> Option<(String, Vec<&'static str>)> {
    let s = Scan::new(line)?;
    // 数の等式・不等式の行だけ（C(5,2) だけの行は点の書き方のことがある）
    if !s.outside(|t| matches!(t, Tok::Rel(_))) || s.outside(|t| matches!(t, Tok::Sym(_) | Tok::Semi | Tok::Comma)) {
        return None;
    }
    let (mut out, mut at, mut notes) = (String::new(), 0, Vec::new());
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if !matches!(v.as_str(), "C" | "P" | "B") || s.tok(k + 1) != Some(&Tok::LParen) || settled(page, v) {
            continue;
        }
        let e = s.close(k + 1)?;
        let args = s.arguments(k + 1, e);
        let [a, b] = args.as_slice() else { return None };
        let (name, note) = match v.as_str() {
            "B" if positive(a) && positive(b) => ("beta", "定義の行が無いので、B(p, q) はベータ関数と読みました"),
            "C" if whole(a) && whole(b) => ("nCr", "定義の行が無いので、C(n, r) は組合せの数と読みました"),
            "P" if whole(a) && whole(b) => ("nPr", "定義の行が無いので、P(n, r) は順列の数と読みました"),
            _ => return None,
        };
        out.push_str(&s.chars(at, s.start(k)));
        out.push_str(&format!("{name}({a},{b})"));
        at = s.end(e);
        if !notes.contains(&note) {
            notes.push(note);
        }
    }
    (at > 0).then(|| (out + &s.chars(at, s.len()), notes))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for l in &page.lines {
        if l.contains("@matrixof(") && l.contains(',') {
            if let Some(new) = entries(l) {
                edit.lines.push((l.clone(), vec![new]));
            }
        }
    }
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        if let Some((_, new)) = edit.lines.iter().find(|e| e.0 == line) {
            edit.rows.push((r, new[0].clone(), Told::default()));
            continue;
        }
        if !line.contains(',') || !line.contains(['=', '<', '>', '≤', '≥', '≠']) {
            continue;
        }
        let mut told = Told::default();
        if line.starts_with('(') {
            let Some((a, b, right)) = Scan::new(line).as_ref().and_then(pair) else { continue };
            // (0,1)=int([0,1]) のように、相手が集合なら区間
            if ["@interior", "@cl(", "@cl (", "@ext", "conj("].iter().any(|w| right.contains(w)) || right.contains(['∪', '∩', '∖', '∂', '⦃', 'ℝ', 'ℚ', '∅']) {
                continue;
            }
            let new = if whole(&a) && whole(&b) {
                told.note(format!("({a}, {b}) は最大公約数と読みました"));
                format!("gcd({a},{b})={right}")
            } else if point(page, &a) && point(page, &b) {
                told.note(format!("({a}, {b}) は内積と読みました"));
                told.uses([a.clone(), b.clone()]);
                format!("@dot({a},{b})={right}")
            } else {
                continue;
            };
            edit.rows.push((r, new, told));
        } else if ["C(", "P(", "B("].iter().any(|w| line.contains(w)) {
            let Some((new, notes)) = called(line, page) else { continue };
            for n in notes {
                told.note(n);
            }
            edit.rows.push((r, new, told));
        }
    }
    Ok(edit)
}
