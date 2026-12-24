//! 片側の微分・ディニ微分・対称微分。どれも、差の商の極限（定義の式）に開く。
//!
//! | 書き方 | 開いた式 |
//! |---|---|
//! | $D_+f(a)$・$f'_+(a)$ | $\lim_{h\to0+}\frac{f(a+h)-f(a)}h$ |
//! | $D_-f(a)$・$f'_-(a)$ | $\lim_{h\to0-}\frac{f(a+h)-f(a)}h$ |
//! | $D^+f(a)$・$D^-f(a)$ | 同じ商の上極限（上のディニ微分） |
//! | $f'(a+0)$・$f'(a-0)$ | $\lim_{x\to a\pm0}f'(x)$（導関数の片側の極限。右微分とは別のもの） |
//! | $D_{\mathrm{sym}}f(a)$ | $\lim_{h\to0}\frac{f(a+h)-f(a-h)}{2h}$ |
//!
//! ディニ微分では $D_+f$ を下極限の意味で使う本がある。極限があれば 2 つは同じ値なので、極限として読み、
//! 振動して極限が無いときは、上と下の値を添えて「存在しない」と答える（`exact::limit` の [`crate::exact::limit::swing`]）

use super::{function, letter, taken};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// 微分の種類
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// 片側の微分係数（1: 右、−1: 左）
    Side(i32),
    /// 上のディニ微分
    Upper(i32),
    /// 導関数の片側の極限 $f'(a\pm0)$
    Slope(i32),
    Symmetric,
}

fn sign(t: Option<&Tok>) -> Option<i32> {
    match t? {
        Tok::Plus => Some(1),
        Tok::Minus => Some(-1),
        _ => None,
    }
}

/// 読んだ 1 か所: 種類・関数の名前・引数の文・始まりと終わりの字句
struct Found {
    kind: Kind,
    name: String,
    at: Option<String>,
    from: usize,
    to: usize,
}

fn call(s: &Scan, k: usize) -> Option<(String, usize)> {
    (s.tok(k) == Some(&Tok::LParen)).then_some(())?;
    let end = s.close(k)?;
    match s.arguments(k, end).as_slice() {
        [a] if !a.is_empty() => Some((a.clone(), end)),
        _ => None,
    }
}

/// 字句 `k` からの書き方。`f` は 1 変数の関数の名前か
fn found(s: &Scan, k: usize, own_d: bool, f: &dyn Fn(&str) -> bool) -> Option<Found> {
    let Tok::Var(v) = s.tok(k)? else { return None };
    if v == "D" && !own_d {
        let up = s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen);
        let down = s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen);
        // D_{\mathrm{sym}} は、s・y・m の 3 字か、1 つの名前で届く
        let spelled = down && [3, 4, 5].iter().zip(["s", "y", "m"]).all(|(j, c)| matches!(s.tok(k + j), Some(Tok::Var(v)) if v == c));
        let last = if spelled { k + 6 } else { k + 4 };
        if !(up || down) || s.tok(last) != Some(&Tok::RParen) {
            return None;
        }
        let kind = match (sign(s.tok(k + 3)), s.tok(k + 3)) {
            (Some(d), _) if up => Kind::Upper(d),
            (Some(d), _) => Kind::Side(d),
            (_, Some(Tok::Var(w))) if spelled || down && w == "sym" => Kind::Symmetric,
            _ => return None,
        };
        let Some(Tok::Var(name)) = s.tok(last + 1) else { return None };
        if !f(name) {
            return None;
        }
        let (at, to) = match call(s, last + 2) {
            Some((a, end)) => (Some(a), end),
            None => (None, last + 1),
        };
        return Some(Found { kind, name: name.clone(), at, from: k, to });
    }
    if !f(v) {
        return None;
    }
    // f'_+(a)（画面は f_(+)'(a) で送る）
    if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 4) == Some(&Tok::RParen) && s.tok(k + 5) == Some(&Tok::Prime) {
        let d = sign(s.tok(k + 3))?;
        let (at, to) = match call(s, k + 6) {
            Some((a, end)) => (Some(a), end),
            None => (None, k + 5),
        };
        return Some(Found { kind: Kind::Side(d), name: v.clone(), at, from: k, to });
    }
    // f'(a+0)・f'(a+)
    if s.tok(k + 1) == Some(&Tok::Prime) && s.tok(k + 2) == Some(&Tok::LParen) {
        let end = s.close(k + 2)?;
        let zero = matches!(s.tok(end - 1), Some(Tok::Num(n)) if *n == 0.0);
        let mark = if zero { end - 2 } else { end - 1 };
        let d = sign(s.tok(mark))?;
        if mark <= k + 3 || !s.arguments(k + 2, end).len().eq(&1) {
            return None;
        }
        let at = s.chars(s.start(k + 3), s.start(mark)).trim().to_string();
        return Some(Found { kind: Kind::Slope(d), name: v.clone(), at: Some(at), from: k, to: end });
    }
    None
}

fn maybe(line: &str) -> bool {
    ["_(+)", "_(-)", "^(+)", "^(-)", "_(sym)", "_({sym})", "+0)", "-0)", "+)", "-)", "+ 0)", "- 0)"].iter().any(|t| line.contains(t)) && (line.contains('D') || line.contains('\''))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !maybe(line) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let own_d = taken(sheet, "D");
    let single = |n: &str| function(sheet, n).is_some_and(|(a, _)| a.len() == 1);
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let Some(f) = found(&s, k, own_d, &single) else {
            // 名前は分かるが、1 変数の関数でないもの
            if let Some(f) = found(&s, k, own_d, &|_| true).filter(|f| !matches!(f.kind, Kind::Slope(_))) {
                let shown = crate::expand::screen_name(&f.name);
                return Err(match function(sheet, &f.name) {
                    Some(_) => format!("片側の微分は、1 変数の関数に使ってください（{shown} は 2 変数以上です。向きを決めた微分は D_v f(p)）"),
                    None => format!("関数 {shown} が決まっていません。{shown}(x) = … の行を足してください"),
                });
            }
            k += 1;
            continue;
        };
        // 引数の無い D_+f は、関数として x の式に
        let a = f.at.clone().unwrap_or_else(|| "x".into());
        let g = crate::views::written(&f.name);
        let h = letter(sheet, &[&a]);
        let whole = Scan::new(&a).is_some_and(|t| t.len_tokens() == 1);
        let base = if whole { a.clone() } else { format!("({a})") };
        let shift = |d: &str| if a == "0" { if d == "-" { format!("-{h}") } else { h.clone() } } else { format!("{base}{d}{h}") };
        let ahead = format!("(({g}({})-{g}({a}))/({h}))", shift("+"));
        let name = crate::expand::screen_name(&f.name);
        let (text, note) = match f.kind {
            Kind::Side(d) => (format!("(@lim({h},0,{d}) {ahead})"), format!("{}からの微分係数（差の商の極限）で計算しました", word(d))),
            Kind::Upper(d) => (format!("(@limsup({h},0,{d}) {ahead})"), format!("{}からの差の商の上極限（ディニ微分）で計算しました", word(d))),
            Kind::Slope(d) => {
                let x = if crate::generic::uses(&a, "x") { letter(sheet, &[&a]) } else { "x".into() };
                let sub = if d > 0 { "+" } else { "−" };
                (format!("(@lim({x},{a},{d}) ({g}'({x})))"), format!("{name}′ の、{}からの極限で計算しました（{}からの微分係数は D_{sub} {name}）", word(d), word(d)))
            }
            Kind::Symmetric => (format!("(@lim({h},0) (({g}({})-{g}({}))/(2{h})))", shift("+"), shift("-")), "対称微分（両側に同じだけ離れた点の差の商の極限）で計算しました。微分できない点でも値を持つことがあります".into()),
        };
        out.push_str(&s.chars(from, s.start(f.from)));
        out.push_str(&text);
        if !notes.contains(&note) {
            notes.push(note);
        }
        from = s.end(f.to);
        k = f.to + 1;
    }
    if from == 0 {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok(Some(out))
}

fn word(d: i32) -> &'static str {
    if d > 0 { "右" } else { "左" }
}
