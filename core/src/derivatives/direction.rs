//! 向きを入れる微分（文書 41 の D5・D6）: $D_vf(p)$（$v$ が決めたベクトルの名前）・$Df(p)[v]$・$D^2f(p)[u,v]$。
//!
//! どれも定義の極限 $D_vf(p)=\lim_{h\to0}\frac{f(p+hv)-f(p)}h$ のとおりで、$v$ の長さで割らない。計算は展開の段の `@dirv(v) f`
//! （点での値は、定義の極限と記号の値をくらべる。`directional.rs`）。2 階は $D_u(D_vf)$（$v$ は動かさない）。
//!
//! `[ ]` は、微分した写像のすぐ右にあるときだけ「入れる向き」。ほかの所の `[x]` は、今までどおり床関数・区間・類

use super::{function, taken};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// 写像のすぐ右の `[…]`（1 つなら床関数の `@gauss(…)`、2 つ以上なら並びで届く）の、中の式と終わりの字句
pub(super) fn slots(s: &Scan, k: usize) -> Option<(Vec<String>, usize)> {
    match s.tok(k)? {
        Tok::Op(o) if o == "gauss" && s.tok(k + 1) == Some(&Tok::LParen) => {
            let end = s.close(k + 1)?;
            Some((s.arguments(k + 1, end), end))
        }
        Tok::LBracket => {
            let end = s.close(k)?;
            Some((s.arguments(k, end), end))
        }
        _ => None,
    }
}

/// 字句 `k` から、`Df(…)[…]` の頭: 階数・関数の名前・点の引数・向き・終わりの字句
pub(super) fn applied(s: &Scan, k: usize) -> Option<(usize, String, Vec<String>, Vec<String>, usize)> {
    let (order, j) = match s.tok(k)? {
        Tok::Var(d) if d == "D" => match (s.tok(k + 1), s.tok(k + 2), s.tok(k + 3), s.tok(k + 4)) {
            (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Num(n)), Some(Tok::RParen)) if n.fract() == 0.0 && (1.0..=6.0).contains(n) => (*n as usize, k + 5),
            (Some(Tok::Caret), Some(Tok::Num(n)), _, _) if n.fract() == 0.0 && (1.0..=6.0).contains(n) => (*n as usize, k + 3),
            _ => (1, k + 1),
        },
        _ => return None,
    };
    let Tok::Var(f) = s.tok(j)? else { return None };
    (s.tok(j + 1) == Some(&Tok::LParen)).then_some(())?;
    let end = s.close(j + 1)?;
    let (dirs, to) = slots(s, end + 1)?;
    Some((order, f.clone(), s.arguments(j + 1, end), dirs, to))
}

/// 点の引数を、成分ごとの式に。名前 1 つなら、組と決めた名前の成分
pub(super) fn components(args: &[String], n: usize, sheet: &Sheet) -> Option<Vec<String>> {
    if args.len() == n {
        return Some(args.to_vec());
    }
    let [one] = args else { return None };
    let inner = |t: &str| -> Option<Vec<String>> {
        let s = Scan::new(t.trim())?;
        (s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1)).then(|| s.arguments(0, s.len_tokens() - 1)).filter(|v| v.len() == n)
    };
    // 決めた場の、点での値 u(2,3)
    if let Some((s, end)) = Scan::new(one).and_then(|s| Some((s.close(1).filter(|_| s.tok(1) == Some(&Tok::LParen))?, s))).map(|(e, s)| (s, e)) {
        let Tok::Var(u) = s.tok(0)? else { return None };
        let (letters, right) = function(sheet, u).filter(|_| end + 1 == s.len_tokens())?;
        let at = components(&s.arguments(1, end), letters.len(), sheet)?;
        let point: String = letters.iter().zip(&at).map(|(l, a)| format!(",{},{a}", crate::views::written(l))).collect();
        return Some(inner(&right)?.iter().map(|g| format!("@at({g}{point})")).collect());
    }
    let name = Scan::new(one).filter(|s| s.len_tokens() == 1)?;
    let Tok::Var(p) = name.tok(0)? else { return None };
    sheet.lines.iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        (crate::views::unwritten(h.trim()) == *p).then(|| inner(r))?
    })
}

/// 書いたままの組 `(1,1)` の成分
pub(super) fn listed(t: &str, n: usize) -> Option<Vec<String>> {
    let s = Scan::new(t.trim())?;
    (s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1)).then(|| s.arguments(0, s.len_tokens() - 1)).filter(|v| v.len() == n)
}

/// 名前 `v` が、どれかの行で組（ベクトル）と決めてあるか
pub(super) fn vector(sheet: &Sheet, v: &str) -> bool {
    sheet.lines.iter().any(|l| {
        let Some((h, r)) = l.split_once('=') else { return false };
        crate::views::unwritten(h.trim()) == v && Scan::new(r.trim()).is_some_and(|s| s.tok(0) == Some(&Tok::LParen) && s.close(0).is_some_and(|e| s.arguments(0, e).len() > 1))
    })
}

/// 字句 `k` から、$f'(p)[v]$・$f''(p)[u,v]$: 関数の名前・点の引数・向き・終わりの字句
pub(super) fn slotted(s: &Scan, k: usize) -> Option<(String, Vec<String>, Vec<String>, usize)> {
    let Tok::Var(f) = s.tok(k)? else { return None };
    let open = s.after_primes(k);
    (open > k + 1 && s.tok(open) == Some(&Tok::LParen)).then_some(())?;
    let end = s.close(open)?;
    let (dirs, to) = slots(s, end + 1)?;
    (dirs.len() == open - k - 1).then(|| (f.clone(), s.arguments(open, end), dirs, to))
}

/// 字句 `k` から、`@bdiff(v) f(p)`（$\nabla_vf(p)$）・`@diff(v) f(p)`（$\frac{\partial f(p)}{\partial v}$）。`v` が決めたベクトルの名前のときだけ
fn toward(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, String, Option<Vec<String>>, usize)> {
    matches!(s.tok(k)?, Tok::Op(o) if o == "diff" || o == "bdiff").then_some(())?;
    let end = s.close(k + 1)?;
    let (Some(Tok::Var(v)), true) = (s.tok(k + 2), end == k + 3) else { return None };
    let Tok::Var(f) = s.tok(end + 1)? else { return None };
    let (letters, _) = function(sheet, f)?;
    (letters.len() > 1 && !letters.contains(v) && vector(sheet, v)).then_some(())?;
    match s.tok(end + 2) {
        Some(Tok::LParen) => {
            let e = s.close(end + 2)?;
            Some((v.clone(), f.clone(), Some(s.arguments(end + 2, e)), e))
        }
        _ => Some((v.clone(), f.clone(), None, end + 1)),
    }
}

/// 式の中の文字 `from` を `to` に
pub(super) fn renamed(text: &str, from: &str, to: &str) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let (mut out, mut at) = (String::new(), 0);
    for k in s.uses(from).collect::<Vec<_>>() {
        out.push_str(&s.chars(at, s.start(k)));
        out.push_str(to);
        at = s.end(k);
    }
    out + &s.chars(at, s.len())
}

const LETTERS: [&str; 3] = ["x", "y", "z"];

/// $D_{v_1}\cdots D_{v_k}f$ の、点での値の文
pub(super) fn value(f: &str, args: &[String], dirs: &[String], sheet: &Sheet) -> Result<Option<String>, String> {
    let Some((letters, _)) = function(sheet, f) else { return Ok(None) };
    let (n, name) = (letters.len(), crate::views::written(f));
    let shown = crate::expand::screen_name(f);
    if n == 1 {
        let [a] = args else { return Ok(None) };
        // 行列は積の順が要るので、数の微分 f'(a)·v にしない（行列の道が先に読む。ここへ来るのは、その道が読めない形だけ）
        let matrix = |t: &String| Scan::new(t).is_some_and(|s| s.names().iter().any(|n| super::matrix::defined(sheet, n)));
        if matrix(a) || dirs.iter().any(matrix) {
            return Err(format!("行列の写像 {shown} の微分は、D{shown}(X)[H] か D^2{shown}(X)[H,K] の形で、階数と同じ数の向きを入れて書いてください"));
        }
        let by: String = dirs.iter().map(|v| format!("*({v})")).collect();
        return Ok(Some(format!("({name}{}({a}){by})", "'".repeat(dirs.len()))));
    }
    if n > 3 {
        return Err(format!("向きを入れる微分は、3 変数までの関数で計算できます（{shown} は {n} 変数です）"));
    }
    let Some(at) = components(args, n, sheet) else {
        return Err(format!("{shown} は {n} 変数の関数なので、点は {n} つの成分で書いてください"));
    };
    // 値がベクトルの関数は、成分ごとの差の商の極限で
    let right = function(sheet, f).map(|r| r.1).unwrap_or_default();
    if Scan::new(&right).is_some_and(|s| s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) && s.arguments(0, s.len_tokens() - 1).len() > 1) {
        let [v] = dirs else {
            // 2 階から: 成分ごとに $D_u(D_vf_i)$
            let point: String = at.iter().zip(LETTERS).map(|(a, x)| format!(",{x},{a}")).collect();
            let Some(parts) = Scan::new(&right).map(|s| s.arguments(0, s.len_tokens() - 1)) else { return Ok(None) };
            let one = |g: &String| {
                let g = letters.iter().zip(LETTERS).fold(g.clone(), |g, (l, x)| renamed(&g, l, &format!("{{place{x}}}")));
                let g = LETTERS.iter().fold(g, |g, x| g.replace(&format!("{{place{x}}}"), x));
                let body = dirs.iter().rev().fold(format!("({g})"), |b, v| format!("(@dirv({v}) {b})"));
                format!("@at({body}{point})")
            };
            return Ok(Some(format!("({})", parts.iter().map(one).collect::<Vec<_>>().join(","))));
        };
        let Some(v) = components(std::slice::from_ref(v), n, sheet).or_else(|| listed(v, n)) else {
            return Err(format!("向きは {n} つの成分のベクトルで書いてください"));
        };
        let h = super::letter(sheet, &[&at.join(","), &v.join(",")]);
        let moved: Vec<String> = at.iter().zip(&v).map(|(a, c)| format!("({a})+{h}*({c})")).collect();
        return Ok(Some(format!("(@lim({h},0) (({name}({})-{name}({}))/({h})))", moved.join(","), at.join(","))));
    }
    // 向きの x・y は、点を入れて消える文字ではない
    let parts: Option<Vec<Vec<String>>> = dirs.iter().map(|v| components(std::slice::from_ref(v), n, sheet).or_else(|| listed(v, n))).collect();
    if let Some(parts) = parts.filter(|p| p.iter().flatten().any(|c| Scan::new(c).is_some_and(|s| s.names().iter().any(|m| LETTERS[..n].contains(&m.as_str()))))) {
        return Ok(Some(super::repeated::componentwise(f, &at, &parts)));
    }
    let inner: String = dirs.iter().map(|v| format!("@dirv({v}) ")).collect();
    let point: String = at.iter().zip(LETTERS).map(|(a, x)| format!(",{x},{a}")).collect();
    // 2 つ目からは括弧で囲む（D_u(D_v f)）
    let body = if dirs.len() == 1 { format!("{inner}{name}") } else {
        let call = format!("{name}({})", LETTERS[..n].join(","));
        dirs.iter().rev().fold(call, |b, v| format!("(@dirv({v}) {b})"))
    };
    Ok(Some(format!("@at({body}{point})")))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let primed = line.contains('\'') && line.contains(['[', '@']);
    let along = line.contains("diff(") && sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(_, r)| r.trim_start().starts_with('(')));
    let own = line.contains('D') && !taken(sheet, "D");
    if !primed && !along && !own {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let mut put = |text: String, to: usize, out: &mut String| {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&text);
            from = s.end(to);
        };
        // f'(p)[v]
        if let Some((f, args, dirs, to)) = primed.then(|| slotted(&s, k)).flatten().filter(|f| function(sheet, &f.0).is_some()) {
            if let Some(t) = value(&f, &args, &dirs, sheet)? {
                put(t, to, &mut out);
                notes.push("[ ] は、微分に入れる向きと読みました（ガウス記号は \\lfloor \\rfloor で書けます）".into());
                k = to + 1;
                continue;
            }
        }
        // ∇_v f(p)・∂f/∂v（v は決めたベクトルの名前）
        if let Some((v, f, args, to)) = along.then(|| toward(&s, k, sheet)).flatten() {
            let v = crate::views::written(&v);
            let text = match args {
                Some(args) => value(&f, &args, &[v], sheet)?,
                None => Some(format!("@dirv({v}) {}", crate::views::written(&f))),
            };
            if let Some(t) = text {
                put(t, to, &mut out);
                k = to + 1;
                continue;
            }
        }
        if !own {
            k += 1;
            continue;
        }
        if let Some((order, f, args, dirs, to)) = applied(&s, k) {
            if dirs.len() != order {
                if function(sheet, &f).is_some() {
                    return Err(format!("{order} 階の微分には、向きを {order} つ入れてください（{} つあります）", dirs.len()));
                }
            } else if let Some(t) = value(&f, &args, &dirs, sheet)? {
                put(t, to, &mut out);
                notes.push("[ ] は、微分に入れる向きと読みました".into());
                k = to + 1;
                continue;
            }
        }
        // D_v f(p)（v は決めたベクトルの名前）
        let named = matches!(s.tok(k), Some(Tok::Var(d)) if d == "D") && s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 4) == Some(&Tok::RParen);
        if let (true, Some(Tok::Var(v)), Some(Tok::Var(f))) = (named, s.tok(k + 3), s.tok(k + 5)) {
            let many = function(sheet, f).is_some_and(|(a, r)| a.len() > 1 && (r.contains("@cases(") || !r.contains(['∧', '∨', '¬', '⊕'])));
            if vector(sheet, v) && many {
                let v = crate::views::written(v);
                match (s.tok(k + 6) == Some(&Tok::LParen)).then(|| s.close(k + 6)).flatten() {
                    Some(end) => {
                        if let Some(t) = value(f, &s.arguments(k + 6, end), &[v], sheet)? {
                            put(t, end, &mut out);
                            k = end + 1;
                            continue;
                        }
                    }
                    None => {
                        put(format!("@dirv({v}) {}", crate::views::written(f)), k + 5, &mut out);
                        k += 6;
                        continue;
                    }
                }
            } else if many && !vector(sheet, v) && !sheet.params.contains_key(v) && !LETTERS.contains(&v.as_str()) && !taken(sheet, v) {
                let v = crate::expand::screen_name(v);
                return Err(format!("向き {v} が決まっていません。{v} = (1, 2) のような行を足してください"));
            }
        }
        k += 1;
    }
    if from == 0 {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok(Some(out))
}
