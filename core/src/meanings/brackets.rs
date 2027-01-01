//! 括弧の組 $(a,b)$・$[a,b]$: 最大公約数・最小公倍数・内積・行ベクトル・点・区間。
//!
//! 関係の両側の形で決める。点・区間は数と等しくならないので、相手が 1 つの数なら整数の組は最大公約数・最小公倍数。
//! $(a,b)=(b,a)$ のように両側とも組なら、整数の文字のとき、どの整数でも成り立つ読み方が最大公約数だけかを小さい整数で見分ける
//! （真偽は、直した文を読む段が決める）。

use super::{constant, name, replaced, Kind, Page};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 組 1 つ: 開き・閉じの字句と、角括弧か
#[derive(Clone, Copy)]
struct Group {
    open: usize,
    close: usize,
    square: bool,
}

/// 整数の式の字句か
fn plain(t: &Tok) -> bool {
    matches!(t, Tok::Num(_) | Tok::Var(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Caret | Tok::LParen | Tok::RParen | Tok::Comma | Tok::LBracket | Tok::RBracket | Tok::Slash | Tok::Func(Func::Conj | Func::Abs))
}

/// 字句 `from..to` の中の、いちばん外の組
fn groups(s: &Scan, from: usize, to: usize, p: &Page) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    let mut k = from;
    while k < to {
        let square = match s.tok(k) {
            Some(Tok::LParen) => false,
            Some(Tok::LBracket) => true,
            _ => {
                k += 1;
                continue;
            }
        };
        let Some(e) = s.close(k).filter(|e| *e < to) else { return out };
        // 呼び出し f(…)・f⁻¹(…) の中は見ない（上線・絶対値の中は見る）
        let called = !square && match k.checked_sub(1).filter(|j| *j >= from).and_then(|j| s.tok(j)) {
            Some(Tok::Func(f)) => !matches!(f, Func::Conj | Func::Abs),
            Some(Tok::Op(_)) => true,
            Some(Tok::Var(v)) => p.kind(v) != Some(Kind::Whole),
            Some(Tok::RParen) => out.last().is_none_or(|g| g.close + 1 != k),
            _ => false,
        };
        if called {
            k = e + 1;
            continue;
        }
        let free = match k.checked_sub(1).filter(|j| *j >= from).and_then(|j| s.tok(j)) {
            None | Some(Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::LParen | Tok::Comma | Tok::LBracket | Tok::Num(_) | Tok::Rel(_) | Tok::Sym(_)) => true,
            // k(a,b) の k は整数の文字
            Some(Tok::Var(v)) => p.kind(v) == Some(Kind::Whole),
            Some(Tok::RParen | Tok::RBracket) => out.last().is_some_and(|g| g.close + 1 == k),
            _ => false,
        };
        // 種類の違う [0,1) は区間
        let matched = s.tok(e) == Some(if square { &Tok::RBracket } else { &Tok::RParen });
        let many = s.arguments(k, e).len() > 1;
        if many && matched && free && s.tok(e + 1) != Some(&Tok::Caret) || square && matched && free && many {
            out.push(Group { open: k, close: e, square });
            k = e + 1;
        } else if many {
            // 関数の呼び出し f(a,b) の中は見ない
            k = e + 1;
        } else {
            k += 1;
        }
    }
    out
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// 組を最大公約数・最小公倍数と読んだ文（中の組 $((a,b),c)$ も）
fn divisors(s: &Scan, all: &[Group], p: &Page) -> String {
    let spans: Vec<(usize, usize, String)> = all.iter().map(|g| {
        let args: Vec<String> = s.arguments(g.open, g.close).iter().map(|a| {
            let Some(t) = Scan::new(a) else { return a.clone() };
            let inner = groups(&t, 0, t.len_tokens(), p);
            if inner.is_empty() { a.clone() } else { divisors(&t, &inner, p) }
        }).collect();
        let name = if g.square { "lcm" } else { "gcd" };
        let mut args = args;
        // 順番によらないので、文字の順にそろえる。共通の係数は外へ（(2m,2n)=2(m,n)）
        args.sort();
        let split = |a: &str| -> Option<(u32, String)> {
            let d = a.find(|c: char| !c.is_ascii_digit()).filter(|d| *d > 0)?;
            let rest = a[d..].trim();
            (rest.len() == 1 && rest.starts_with(|c: char| c.is_ascii_lowercase())).then(|| Some((a[..d].parse().ok()?, rest.to_string())))?
        };
        let parts: Option<Vec<(u32, String)>> = args.iter().map(|a| split(a)).collect();
        if let Some(parts) = parts.filter(|v| v.len() > 1 && v.iter().all(|x| x.0 == v[0].0)) {
            return (g.open, g.close + 1, format!(" {} {name}({})", parts[0].0, parts.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join(",")));
        }
        (g.open, g.close + 1, format!(" {name}({})", args.join(",")))
    }).collect();
    replaced(s, &spans)
}

/// 整数の式の値（組は最大公約数・最小公倍数）
fn whole(t: &str, at: &dyn Fn(&str) -> Option<i64>, p: &Page) -> Option<i64> {
    let s = Scan::new(t)?;
    let all = groups(&s, 0, s.len_tokens(), p);
    let mut spans = Vec::new();
    for g in &all {
        let mut v: Option<i64> = None;
        for a in s.arguments(g.open, g.close) {
            let a = whole(&a, at, p)?;
            v = Some(match v {
                None => a.abs(),
                Some(0) | Some(_) if g.square && (a == 0 || v == Some(0)) => 0,
                Some(v) if g.square => (v / gcd(v, a) * a).abs(),
                Some(v) => gcd(v, a),
            });
        }
        spans.push((g.open, g.close + 1, format!("({})", v?)));
    }
    let now = replaced(&s, &spans);
    let s = Scan::new(&now)?;
    let mut params = crate::eval::Params::new();
    for n in s.names() {
        params.insert(n.clone(), num_complex::Complex64::new(at(&n)? as f64, 0.0));
    }
    let v = super::evaluated(&now, &params)?;
    (v.fract() == 0.0 && v.abs() < 1e15).then_some(v as i64)
}

/// 関係 1 つの両側
struct Claim {
    sides: Vec<(usize, usize)>,
    signs: Vec<Tok>,
}

/// 字句 `from..to` が、数・組の等式・不等式・割り切る なら、その両側
fn claim(s: &Scan, from: usize, to: usize) -> Option<Claim> {
    let (mut sides, mut signs, mut at, mut depth) = (Vec::new(), Vec::new(), from, 0i32);
    for k in from..to {
        let t = s.tok(k)?;
        match t {
            Tok::LParen | Tok::LBracket => depth += 1,
            Tok::RParen | Tok::RBracket => depth -= 1,
            Tok::Rel(_) | Tok::Sym('∣' | '∤' | '≠') if depth == 0 => {
                sides.push((at, k));
                signs.push(t.clone());
                at = k + 1;
                continue;
            }
            _ => {}
        }
        if !plain(t) {
            return None;
        }
    }
    sides.push((at, to));
    (!signs.is_empty() && sides.iter().all(|(a, b)| a < b)).then_some(Claim { sides, signs })
}

/// 組の中の文字の種類がどれも `want` か（番号・係数の数は何でもよい）
fn letters(s: &Scan, g: &Group) -> Vec<String> {
    (g.open..g.close).filter_map(|k| match s.tok(k) {
        Some(Tok::Var(v)) => Some(v.clone()),
        _ => None,
    }).collect()
}

/// 整数の話のしるし: 割り切る・合同・約数の関数・整数の宣言のある行が、この一覧にあるか
fn arithmetic(p: &Page, own: &str) -> bool {
    p.lines.iter().map(String::as_str).chain([own, p.row.as_str()]).any(|l| {
        let t = super::tight(l);
        ["mod(", "phi(", "gcd(", "lcm(", "≡", "isprime(", "は素数", "は奇素数", "は整数", "は自然数", "∈ℤ", "∈ℕ", "{phi}("].iter().any(|w| t.contains(w)) || t.contains('∣') && !t.contains('⦃') && !t.contains("P(")
    })
}

pub(super) fn read(p: &mut Page) {
    if row_vectors(p) {
        return;
    }
    // 条件の行 (a,b)=1 も、同じ読み方に
    let own = p.own;
    let mine = p.row.contains(',').then(|| line(&p.row, p)).flatten();
    if let Some((t, _)) = &mine {
        // 自分の行が最大公約数なら、(a,b)=d の行も
        p.row = t.clone();
    }
    let mut told = Vec::new();
    for k in 0..p.lines.len() {
        if Some(k) != own && p.lines[k].contains(',') && p.lines[k].starts_with(['(', '[']) {
            if let Some((t, _)) = line(&p.lines[k], p) {
                let now = t;
                told.push(p.lines[k].clone());
                p.lines[k] = now;
            }
        }
    }
    if let Some((t, notes)) = mine {
        p.put(t);
        notes.into_iter().for_each(|n| p.note(n));
    } else if let Some(l) = told.first().filter(|_| !p.row.contains(['(', '[']) || p.row.contains(['∣', '⇒']) || p.row.contains("mod") || p.row.contains("phi")) {
        let what = if l.starts_with('[') { "最小公倍数" } else { "最大公約数" };
        p.note(format!("上の行の {} は、{what}についての条件と読みました", l.split('=').next().unwrap_or(l).trim().replace(',', ", ")));
    }
}

/// 行 1 つの組を読む。直した文と、読み方
fn line(l: &str, p: &Page) -> Option<(String, Vec<String>)> {
    let s = Scan::new(l)?;
    let n = s.len_tokens();
    // ⇒・∧・∨ で分けた文ごとに
    let mut from = 0;
    let mut depth = 0i32;
    let mut parts = Vec::new();
    for k in 0..n {
        match s.tok(k)? {
            Tok::LParen | Tok::LBracket => depth += 1,
            Tok::RParen | Tok::RBracket => depth -= 1,
            Tok::Sym('⇒' | '⇔' | '∧' | '∨') if depth == 0 => {
                parts.push((from, k));
                from = k + 1;
            }
            _ => {}
        }
    }
    parts.push((from, n));
    let several = parts.len() > 1;
    let (mut out, mut at, mut notes, mut found) = (String::new(), 0, Vec::new(), false);
    for (a, b) in parts {
        let Some(c) = claim(&s, a, b) else { continue };
        let text = s.chars(s.start(a), s.end(b - 1));
        let Some((t, note)) = one(&text, &s, &c, p, several) else { continue };
        out += &s.chars(at, s.start(a));
        out += &t;
        at = s.end(b - 1);
        found = true;
        note.into_iter().for_each(|n| if !notes.contains(&n) { notes.push(n) });
    }
    found.then(|| (out + &s.chars(at, s.len()), notes))
}

fn one(text: &str, s: &Scan, c: &Claim, p: &Page, several: bool) -> Option<(String, Vec<String>)> {
    let sides: Vec<Vec<Group>> = c.sides.iter().map(|(a, b)| groups(s, *a, *b, p)).collect();
    let all: Vec<Group> = sides.iter().flatten().copied().collect();
    let first = all.first()?;
    // 半開区間 (0,1] のある文は、区間の文
    let half = (c.sides[0].0..c.sides[c.sides.len() - 1].1).any(|k| match s.tok(k) {
        Some(Tok::LParen) => s.close(k).is_some_and(|e| s.tok(e) != Some(&Tok::RParen)),
        Some(Tok::LBracket) => s.close(k).is_some_and(|e| s.tok(e) != Some(&Tok::RBracket)),
        _ => false,
    });
    if half {
        return None;
    }
    let names: Vec<String> = all.iter().flat_map(|g| letters(s, g)).collect();
    // 相手が 1 つの数か: 組の無い側がある・組に数を足している・割り切る・大小
    let bare = |k: usize| sides[k].is_empty();
    let mixed = |k: usize| {
        let (a, b) = c.sides[k];
        let g = &sides[k];
        // 組の外の + − と、組の無い項
        let mut term = Vec::new();
        let mut has = false;
        let mut j = a;
        while j < b {
            if let Some(h) = g.iter().find(|h| h.open == j) {
                has = true;
                j = h.close + 1;
                continue;
            }
            if matches!(s.tok(j), Some(Tok::Plus | Tok::Minus)) && j > a {
                term.push(has);
                has = false;
            }
            j += 1;
        }
        term.push(has);
        term.contains(&true) && term.contains(&false)
    };
    let times = |k: usize| sides[k].windows(2).any(|w| w[0].close + 1 == w[1].open || w[0].close + 2 == w[1].open && s.tok(w[0].close + 1) == Some(&Tok::Star));
    let order = c.signs.iter().any(|t| !matches!(t, Tok::Rel(Rel::Eq) | Tok::Sym('≠')));
    let scalar = order || (0..sides.len()).any(|k| bare(k) || mixed(k) || times(k));
    let whole_letters = names.iter().all(|n| p.kind(n) == Some(Kind::Whole));
    // ベクトルの文字の (u,v) は内積
    if !names.is_empty() && !all.iter().any(|g| g.square) && all.iter().all(|g| {
        let args = s.arguments(g.open, g.close);
        args.len() == 2 && args.iter().all(|a| Scan::new(a).is_some_and(|t| t.names().iter().any(|n| p.kind(n) == Some(Kind::Vector)) && !a.contains(',')))
    }) && names.iter().all(|n| p.kind(n).is_some()) {
        // 点で決めた名前どうしの (a,b)=11 は、前からある段（textbook/short_rows/called_names.rs）
        if names.iter().any(|n| p.value(n).is_some()) {
            return None;
        }
        let sub = Scan::new(text)?;
        let g = groups(&sub, 0, sub.len_tokens(), p);
        let spans: Vec<(usize, usize, String)> = g.iter().map(|g| (g.open, g.close + 1, format!(" @dot({})", sub.arguments(g.open, g.close).join(",")))).collect();
        let args = s.arguments(first.open, first.close);
        return Some((replaced(&sub, &spans), vec![format!("({}) は内積と読みました（点の組なら、成分ごとの等式で書いてください）", args.join(", "))]));
    }
    // 大文字・言葉・呼び出しのある文は、点・区間・集合の文
    let (from, to) = (c.sides[0].0, c.sides[c.sides.len() - 1].1);
    let words = (from..to).any(|k| match s.tok(k) {
        Some(Tok::Var(v)) => v.len() != 1 || !v.starts_with(|c: char| c.is_ascii_lowercase()) || s.tok(k + 1) == Some(&Tok::LParen) && p.kind(v) != Some(Kind::Whole) && !all.iter().any(|g| g.open <= k && k < g.close),
        // (|a|,|b|) の中の絶対値だけ。|(3,4)| は長さ
        Some(Tok::Func(f)) => *f != Func::Abs || !all.iter().any(|g| g.open < k && k < g.close),
        // f⁻¹([1,4]) の呼び出し
        Some(Tok::RParen) => s.tok(k + 1) == Some(&Tok::LParen) && !all.iter().any(|g| g.open <= k + 1 && k < g.close),
        _ => false,
    });
    // [z_1,z_2,z_3,z_4]=… と決めた記号
    let made = p.others().any(|l| l.starts_with(['[', '(']) && l.split_once('=').is_some_and(|(h, r)| h.trim_end().ends_with([']', ')']) && h.contains(',') && Scan::new(r).is_some_and(|r| r.len_tokens() > 1 && !r.names().is_empty())));
    // v=(3,4) は点を決める行。組の外に、整数と決まっていない文字があるのは、整数の話の (a,b)=d だけ
    let outside = (from..to).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if p.kind(v) != Some(Kind::Whole)) && !all.iter().any(|g| g.open < k && k < g.close));
    let divisor = || !names.is_empty() && !sides[0].is_empty() && arithmetic(p, text);
    if words || made || outside && !divisor() {
        return None;
    }
    // 整数の組でなければ、点・区間・交換子のまま
    let other = names.iter().any(|n| !matches!(p.kind(n), None | Some(Kind::Whole)) || n.chars().count() != 1 || !n.starts_with(|c: char| c.is_ascii_lowercase()) || n == "x" && p.kind("x").is_none() || n == "y" && p.kind("y").is_none());
    if other || !all.iter().all(|g| s.arguments(g.open, g.close).iter().all(|a| !a.is_empty())) {
        return None;
    }
    // 小数・負でない整数の数だけの組
    let decimal = all.iter().any(|g| (g.open..g.close).any(|k| matches!(s.tok(k), Some(Tok::Num(v)) if v.fract() != 0.0 || !v.is_finite())));
    if decimal {
        return None;
    }
    // 数だけの組を · でつないだ (1,2)·(3,4) は、点の内積
    if names.is_empty() && all.windows(2).any(|w| s.tok(w[0].close + 1) == Some(&Tok::Star) && w[0].close + 2 == w[1].open && !w[0].square && !w[1].square) {
        return None;
    }
    // (a,b)=0 は、内積 0 のこともある
    let zero = c.sides.iter().any(|(a, b)| s.chars(s.start(*a), s.end(b - 1)).trim() == "0");
    let settled = if scalar {
        names.is_empty() && !zero || whole_letters && !names.is_empty() || !zero && arithmetic(p, text) || !zero && names.iter().all(|n| matches!(p.kind(n), None | Some(Kind::Whole))) && c.sides.iter().any(|(a, b)| s.chars(s.start(*a), s.end(b - 1)).trim() == "1")
    } else {
        // 両側とも組: 整数の文字で、どの整数でも成り立つのが最大公約数の読みだけのとき
        !several && !names.is_empty() && whole_letters && !names.iter().all(|n| p.params.contains_key(n)) && always(text, &names, p)
    };
    if !settled {
        // 整数の組どうしの等式で、点の等式と読んだもの
        let pairs = !scalar && !several && whole_letters && !names.is_empty() && !names.iter().all(|n| p.params.contains_key(n)) && all.iter().all(|g| !g.square && s.arguments(g.open, g.close).len() == 2);
        let args = s.arguments(first.open, first.close).join(", ");
        return pairs.then(|| (text.to_string(), vec![format!("({args}) は 2 つの数の組（点）と読みました（最大公約数なら gcd({args}) と書いてください）")]));
    }
    let sub = Scan::new(text)?;
    let g = groups(&sub, 0, sub.len_tokens(), p);
    let mut notes = Vec::new();
    for square in [false, true] {
        if let Some(h) = g.iter().find(|h| h.square == square) {
            let args = sub.arguments(h.open, h.close).join(", ");
            notes.push(match (square, scalar) {
                (false, true) => format!("({args}) は最大公約数と読みました"),
                (false, false) => format!("({args}) は最大公約数と読みました（点の等式と読むと、成り立ちません）"),
                (true, _) => format!("[{args}] は最小公倍数と読みました"),
            });
        }
    }
    Some((divisors(&sub, &g, p).trim().to_string(), notes))
}

/// 小さい整数のどれを入れても、組を最大公約数・最小公倍数と読んだ等式が成り立ち、点・区間の等式は成り立たないことがあるか
fn always(text: &str, names: &[String], p: &Page) -> bool {
    let sides: Vec<&str> = crate::views::set_of_sets::split(text, |c| c == '=');
    let mut free: Vec<String> = Vec::new();
    for t in &sides {
        for n in Scan::new(t).map(|s| s.names()).unwrap_or_default() {
            if !free.contains(&n) {
                free.push(n);
            }
        }
    }
    if free.len() > 4 || names.is_empty() || sides.len() != 2 {
        return false;
    }
    let values = [6i64, 4, 9, 15, 10, 21, 12, 5, 8, 14];
    let ok = (0..10).all(|step| {
        let at = |n: &str| free.iter().position(|f| f == n).map(|k| values[(step * (k + 1) + 3 * k) % values.len()]);
        let (a, b) = (whole(sides[0], &at, p), whole(sides[1], &at, p));
        a.is_some() && a == b
    });
    // 同じ文字の並びの (a,b)=(a,b) は、どう読んでも真
    ok && super::tight(sides[0]) != super::tight(sides[1])
}

/// 行列の隣の $[1,2]\begin{pmatrix}3\\4\end{pmatrix}$ は、行ベクトル
fn row_vectors(p: &mut Page) -> bool {
    if !p.row.contains('⟦') || !p.row.contains('[') || p.row.contains(['∈', '⊂', '⊆', '⦃', '∪', '∩', '@']) {
        return false;
    }
    let Some(s) = Scan::new(&p.row) else { return false };
    let squares: Vec<(usize, usize)> = (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::LBracket)).filter_map(|k| Some((k, s.close(k).filter(|e| s.tok(*e) == Some(&Tok::RBracket))?))).collect();
    let numbers = |a: usize, b: usize| s.arguments(a, b).iter().all(|t| constant(t).is_some() || name(t).is_some());
    if squares.is_empty() || !squares.iter().any(|(_, e)| s.tok(e + 1) == Some(&Tok::LMat)) || !squares.iter().all(|(a, b)| numbers(*a, *b)) {
        return false;
    }
    let now = replaced(&s, &squares.iter().map(|(a, b)| (*a, b + 1, format!("⟦{}⟧", s.arguments(*a, *b).join(",")))).collect::<Vec<_>>());
    p.put(now);
    p.note("行列に掛けた [a, b] は、行ベクトルと読みました");
    true
}
