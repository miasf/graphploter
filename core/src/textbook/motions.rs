//! 上の行の微分方程式・定義を条件にした、微分の入った等式（計算は [`super::jets`]）。
//!
//! | 行 | 読み |
//! |---|---|
//! | $E=\frac12m\dot x^2+\frac12kx^2$、$m\ddot x=-kx$ の下の $\frac{dE}{dt}=0$ | $x$ は時刻の関数。$E$ を微分して、$\ddot x$ に条件を入れる |
//! | $y'=ky\Rightarrow(ye^{-kx})'=0$ | 同じ（条件を ⇒ の左に書いた形） |
//! | $L=\frac12m\dot x^2-V(x)$ の下の $\frac d{dt}\frac{\partial L}{\partial\dot x}-\frac{\partial L}{\partial x}=m\ddot x+V'(x)$ | $\dot x$ と $x$ を別の変数と見た偏微分 |
//! | $\{q,p\}=1$・$\{q,H\}=\frac pm$・$\{f,\{g,h\}\}+\dots=0$ | ポアソン括弧 $\sum_i\frac{\partial f}{\partial q_i}\frac{\partial g}{\partial p_i}-\frac{\partial f}{\partial p_i}\frac{\partial g}{\partial q_i}$（$\{f,g\}=\dots$ の行があれば、その定義） |
//! | $x=r\cos\theta,\ y=r\sin\theta$ の下の $u_{xx}+u_{yy}=u_{rr}+\frac1ru_r+\frac1{r^2}u_{\theta\theta}$ | $u$ は $x,y$ の関数。$r,\theta$ での微分は連鎖律 |
//! | $u(x,t)=X(x)T(t)$ の下の $u_{tt}=X(x)T''(t)$ | 決めていない関数で書いた $u$ の偏導関数 |
//! | $\mathbf E=-\nabla\phi-\frac{\partial\mathbf A}{\partial t}$、$\mathbf B=\nabla\times\mathbf A$ の下の $\nabla\times\mathbf E=-\frac{\partial\mathbf B}{\partial t}$ | $x,y,z,t$ の関数の成分で計算 |
//!
//! 条件の微分方程式には、どの初めの値からも解がある（最高階について解いた形）ので、残った導関数の文字の値で左右が違えば、それが反例。
//! 条件が 2 つ以上重なる関数・読めない条件の行があるときは、「成り立たない」と言わない

use super::jets::{symbols, Given, Learned, Ring, Val, POISSON};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::assume::{Assumptions, Props};
use crate::exact::term::{sub, Term};
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Rel, Tok};
use crate::views::set_of_sets::{bare, matching, split};
use crate::views::{unwritten, written};

const COORDINATES: [&str; 4] = ["x", "y", "z", "t"];
/// 式で決めていなくても、時刻の関数のつもりで書く文字。動かないと読んで「真」と言わないため
const MOVERS: [&str; 13] = ["x", "y", "z", "q", "p", "v", "h", "r", "u", "w", "theta", "phi", "rho"];
/// 決めていない関数と読む文字
const FUNCTIONS: [&str; 15] = ["f", "g", "h", "u", "v", "w", "F", "G", "H", "A", "B", "phi", "psi", "varphi", WAVE];
/// 点によらない（決まった）ベクトルに使う文字
const STILL: [&str; 7] = ["vec_a", "vec_b", "vec_c", "vec_k", "vec_g", "vec_omega", "vec_d"];
/// 場と読む文字
const SCALARS: [&str; 14] = ["f", "g", "h", "phi", "varphi", "psi", WAVE, FIELD_PHI, "u", "v", "w", "rho", "chi", "V"];
const FIELDS: [&str; 7] = ["F", "G", "A", "B", "E", "H", "J"];

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// 時刻（か x）1 つの関数
    Motion,
    /// 式で決めた多変数の関数
    Plane,
    /// 座標を式で決めた
    Coordinates,
    /// ∇ のある場
    Space,
}

/// 名前を決める行 `E=…`・`H(q,p)=…`
fn definition(line: &str) -> Option<(String, Vec<String>, String)> {
    let (l, r) = line.split_once('=').filter(|(_, r)| !r.contains('=') || r.contains("@cases(") && !r.replace("<=", "").replace(">=", "").contains('='))?;
    // f(a)=0 は、1 点での値の条件（f がいつも 0 という定義ではない）
    if crate::derivatives::value_at_point(line).is_some() {
        return None;
    }
    if let Some((n, args)) = crate::parser::definition_head(&format!("{l}=0")) {
        return Some((n, args, r.trim().into()));
    }
    let s = Scan::new(l)?;
    let Some(Tok::Var(n)) = s.tok(0) else { return None };
    (s.len_tokens() == 1 && Scan::new(r)?.uses(n).next().is_none()).then(|| (n.clone(), Vec::new(), r.trim().into()))
}

/// $\frac{\partial L}{\partial\dot x}$・$\frac{\partial^2\mathbf E}{\partial t^2}$・$\frac{d\mathbf L}{dt}$ を `@diff` に
fn fractions(text: &str, slots: &mut Vec<(String, String, u8)>) -> Option<String> {
    let mut now = text.to_string();
    let mut from = 0;
    while let Some(at) = ["((∂", "((d ", "((d{"].iter().filter_map(|w| now[from..].find(w)).min().map(|k| k + from) {
        let end = at + matching(&now[at..])?;
        from = at + 1;
        let top = at + 1 + matching(&now[at + 1..])?;
        let Some(below) = now[top + 1..end].trim().strip_prefix("/(").and_then(|t| t.strip_suffix(')')) else { continue };
        let above = now[at + 2..top].trim();
        let mark = if above.starts_with('∂') { '∂' } else { 'd' };
        let above = above[mark.len_utf8()..].trim_start();
        let (above, _) = power(above);
        let pieces: Vec<&str> = if mark == '∂' { below.split('∂').skip(1).collect() } else { below.trim().strip_prefix('d').into_iter().collect() };
        if above.trim().is_empty() || pieces.is_empty() {
            return None;
        }
        let mut heads = String::new();
        for p in pieces {
            let s = Scan::new(p)?;
            let Some(Tok::Var(n)) = s.tok(0) else { return None };
            let after = s.after_primes(0);
            let rest = s.from(after);
            let (tail, times) = power(rest.trim());
            if !tail.trim().is_empty() {
                return None;
            }
            let primes = after - 1;
            let var = if primes > 0 {
                let name = format!("slot{}", char::from(b'a' + slots.len() as u8));
                slots.push((name.clone(), n.clone(), primes as u8));
                name
            } else {
                n.clone()
            };
            heads += &if mark == 'd' && times == 1 { format!("@diff({}) ", written(&var)) } else { format!("@diff({},{times}) ", written(&var)) };
        }
        let new = format!("({heads}({}))", above.trim());
        now.replace_range(at..=end, &new);
    }
    Some(now)
}

/// 物質微分 $\frac{D\mathbf u}{Dt}$ を $\frac{\partial\mathbf u}{\partial t}+(\mathbf u\cdot\nabla)\mathbf u$ に。流れの速さ `flow` が分からなければ None
fn material(text: &str, flow: Option<&str>) -> Option<String> {
    let mut now = text.to_string();
    while let Some(at) = now.find("((D ") {
        let end = at + matching(&now[at..])?;
        let top = at + 1 + matching(&now[at + 1..])?;
        if now[top + 1..end].split_whitespace().collect::<String>() != "/(Dt)" {
            return None;
        }
        let of = now[at + 4..top].trim().to_string();
        now.replace_range(at..=end, &format!("(((∂ {of})/(∂t))+({{{}}} * @grad ) ({of}))", flow?));
    }
    Some(now)
}

/// 頭の `^(2)` を外す
fn power(t: &str) -> (&str, u8) {
    let Some(r) = t.strip_prefix("^(") else { return (t, 1) };
    match r.split_once(')') {
        Some((n, rest)) => n.trim().parse().map_or((t, 1), |n| (rest, n)),
        None => (t, 1),
    }
}

/// 番号 n は、解析器が差分と読むことがある
const POWER: &str = "powern";

/// 行で決めていれば、番号でなく数の名前と読む文字と、計算の中での名前の頭
const INDICES: [&str; 2] = ["k", "m"];
const INDEX: &str = "index";

/// ∇ の掛かる範囲を括弧に: `@grad phi -A` → `(@grad phi) -A`、`@grad r^(n)` → `(@grad (r^(n)))`、`@grad f(r)` → `(@grad (f(r)))`
fn nablas(text: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let inner = s.start(k) < from;
        if inner || !matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "grad" | "div" | "rot" | "curl" | "lap")) {
            continue;
        }
        let mut last = match s.tok(k + 1) {
            Some(Tok::Var(_)) => {
                let after = s.after_primes(k + 1);
                match s.tok(after) {
                    Some(Tok::LParen) => s.close(after)?,
                    _ => after - 1,
                }
            }
            Some(Tok::Func(_)) => match s.tok(k + 2) {
                Some(Tok::LParen) => s.close(k + 2)?,
                _ => k + 2,
            },
            Some(Tok::LParen) => s.close(k + 1)?,
            _ => continue,
        };
        let plain = s.tok(k + 1) == Some(&Tok::LParen);
        if !plain && s.tok(last + 1) == Some(&Tok::Caret) && s.tok(last + 2) == Some(&Tok::LParen) {
            last = s.close(last + 2)?;
        }
        out += &s.chars(from, s.start(k));
        let juxtaposed = k > 0 && matches!(s.tok(k - 1), Some(Tok::Var(_) | Tok::RParen | Tok::Num(_)));
        let body = s.chars(s.start(k + 1), s.end(last));
        // 中にも ∇ があることがある（∇·(∇×F)）
        let body = nablas(&body)?;
        let body = if plain { bare(body.trim()).to_string() } else { body };
        let called = Scan::new(&body).is_some_and(|b| matches!(b.tok(0), Some(Tok::Var(_))) && b.tok(1) == Some(&Tok::LParen));
        out += &format!("{}({} ({}{body}))", if juxtaposed { "*" } else { "" }, s.chars(s.start(k), s.end(k)), if called { if Scan::new(&body).is_some_and(|b| b.close(1).is_some_and(|c| c + 1 < b.len_tokens())) { "0+" } else { "1*" } } else { "" });
        from = s.end(last);
    }
    Some(out + &s.chars(from, s.len()))
}

/// $(\dots)'$ を微分の形に
fn primed(text: &str, by: &str) -> Option<String> {
    let mut now = text.to_string();
    loop {
        let s = Scan::new(&now)?;
        let hit = (0..s.len_tokens()).find_map(|k| {
            let end = s.close(k).filter(|e| s.tok(k) == Some(&Tok::LParen) && s.tok(e + 1) == Some(&Tok::Prime))?;
            Some((k, end))
        });
        let Some((k, end)) = hit else { return Some(now) };
        // f(x)' は読まない
        if k > 0 && matches!(s.tok(k - 1), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_) | Tok::Sub | Tok::Prime)) {
            return None;
        }
        let after = s.after_primes(end);
        // (fg)'(x) の (x) は、掛け算でなく値を見る点
        let rest = if s.tok(after) == Some(&Tok::LParen) {
            let close = s.close(after)?;
            if unwritten(s.chars(s.end(after), s.start(close)).trim()) != by {
                return None;
            }
            close + 1
        } else {
            after
        };
        let new = format!("{}(@diff({},{}) {}) {}", s.until(k), written(by), after - end - 1, s.chars(s.start(k), s.end(end)), s.from(rest));
        if new.len() > 20_000 {
            return None;
        }
        now = new;
    }
}

/// 添字の文字の、計算の中での印
const SUB: &str = "sub";

/// 1 文字の添字 `p_(x)`・`T_(a)` を、1 つの名前に
fn joined(text: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let (Some(Tok::Var(n)), Some(Tok::Sub), Some(Tok::Var(a)), Some(Tok::RParen)) = (s.tok(k), s.tok(k + 1), s.tok(k + 3), s.tok(k + 4)) else { continue };
        if a.chars().count() != 1 || n.contains('_') {
            continue;
        }
        out += &format!("{}{{{n}{SUB}{a}}}", s.chars(from, s.start(k)));
        from = s.end(k + 4);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 数列 $a_n$、決めた関数の導関数 $f_z$、決めた行列の $p_A$ の添字は、名前の一部ではない
fn indexed(text: &str, lines: &[String]) -> bool {
    let Some(s) = Scan::new(text) else { return true };
    let rows: Vec<(String, Vec<String>, String)> = lines.iter().filter_map(|l| definition(l.trim())).collect();
    (0..s.len_tokens()).any(|k| match (s.tok(k), s.tok(k + 1), s.tok(k + 3), s.tok(k + 4)) {
        (Some(Tok::Var(n)), Some(Tok::Sub), Some(Tok::Var(a)), Some(Tok::RParen)) => matches!(a.as_str(), "n" | "m" | "k" | "N" | "t") || rows.iter().any(|d| d.0 == *a || d.0 == *n && d.1.contains(a)),
        _ => false,
    })
}

/// 偏微分の添字 $u_{xx}$・$u_\theta$・$u_t(x,0)$ を微分の形に。`fields` は関数の名前と引数
fn subscripts(text: &str, fields: &[(String, Vec<String>)], letters: &[String], given: &mut Vec<(String, Vec<String>, String)>) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.start(k) < from {
            continue;
        }
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let (head, inner) = if v.starts_with("vec_") { (v.as_str(), None) } else { v.split_once('_').map_or((v.as_str(), None), |(h, i)| (h, Some(i.to_string()))) };
        let Some(f) = fields.iter().find(|f| f.0 == head) else { continue };
        let (inside, mut last) = match inner {
            Some(i) => (i, k),
            None if s.tok(k + 1) == Some(&Tok::Sub) => {
                let c = s.close(k + 2)?;
                (s.chars(s.end(k + 2), s.start(c)), c)
            }
            None => continue,
        };
        // θθ は 2 文字
        let mut by = Vec::new();
        for t in Scan::new(&inside).map(|i| i.names()).filter(|n| !n.is_empty()).map(|_| Scan::new(&inside)).flatten().map(|i| (0..i.len_tokens()).map(|k| if let Some(Tok::Var(n)) = i.tok(k) { Some(n.clone()) } else { None }).collect::<Option<Vec<_>>>())?? {
            if letters.contains(&t) { by.push(t) } else { by.extend(t.chars().map(String::from)) }
        }
        if by.is_empty() || !by.iter().all(|b| letters.contains(b)) {
            return None;
        }
        let heads: String = by.iter().rev().map(|b| format!("@diff({}) ", written(b))).collect();
        let mut text = format!("({heads}{})", written(head));
        if s.tok(last + 1) == Some(&Tok::LParen) {
            let c = s.close(last + 1)?;
            let at = s.arguments(last + 1, c);
            if at.len() == f.1.len() {
                if at.iter().zip(&f.1).any(|(a, b)| unwritten(a.trim()) != *b) {
                    // 点での値
                    let name = format!("sub{}", char::from(b'a' + given.len() as u8 % 26));
                    given.push((name.clone(), f.1.clone(), text));
                    text = format!("{{{name}}}({})", at.join(","));
                }
                last = c;
            }
        }
        out += &s.chars(from, s.start(k));
        if k > 0 && matches!(s.tok(k - 1), Some(Tok::Var(_) | Tok::RParen | Tok::Num(_))) {
            out.push('*');
        }
        out += &text;
        from = s.end(last);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 条件 $m>0$・$k\ne0$ の文字の性質
fn range(line: &str, out: &mut Assumptions) -> bool {
    let mut read = false;
    for p in split(line, |c| matches!(c, ',' | '∧')) {
        let p = p.replace(">=", "≥").replace("<=", "≤");
        let Some((at, c)) = p.char_indices().find(|(_, c)| "<>≤≥≠".contains(*c)) else { return false };
        let (l, r) = (p[..at].trim(), p[at + c.len_utf8()..].trim());
        if r != "0" {
            return false;
        }
        let prop = match c {
            '>' => Props::POSITIVE,
            '<' => Props::NEGATIVE,
            '≥' => Props::NONNEG,
            '≤' => Props::NONPOS,
            _ => Props::NONZERO,
        };
        for n in l.split(',') {
            out.set(&unwritten(n.trim()), prop.closed());
        }
        read = true;
    }
    read
}

/// $\Delta u$ を、直交座標の 2 階の偏導関数の和に
fn laplacians(text: &str, coordinates: &[String]) -> Option<String> {
    let mut now = text.to_string();
    while let Some(at) = now.find("@lap") {
        let rest = now[at + 4..].trim_start();
        let from = now.len() - rest.len();
        let s = Scan::new(rest)?;
        let Some(Tok::Var(n)) = s.tok(0) else { return None };
        let sum: Vec<String> = coordinates.iter().map(|c| format!("(@diff({c}) @diff({c}) {})", written(n))).collect();
        now = format!("{}({}){}", &now[..at], sum.join("+"), &now[from + s.chars(0, s.end(0)).len()..]);
    }
    Some(now)
}

fn names(t: &str) -> Vec<String> {
    Scan::new(t).map(|s| s.names()).unwrap_or_default()
}

/// プライム・時刻での微分・`x(t)` のある名前
pub(crate) fn moving(t: &str, time: &str) -> Vec<String> {
    let Some(s) = Scan::new(t) else { return Vec::new() };
    let mut out = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        let after = s.after_primes(k);
        let called = s.tok(after) == Some(&Tok::LParen);
        let of_time = called && s.close(after) == Some(after + 2) && matches!(s.tok(after + 1), Some(Tok::Var(v)) if v == time);
        // @diff(t) x・@diff(t,2) x
        let behind = k >= 4 && s.tok(k - 1) == Some(&Tok::RParen) && (k.saturating_sub(7)..k).any(|i| matches!(s.tok(i), Some(Tok::Op(o)) if o == "diff") && s.close(i + 1) == Some(k - 1) && matches!(s.tok(i + 2), Some(Tok::Var(v)) if v == time));
        if after > k + 1 && !called || of_time || behind && !called {
            out.push(n.clone());
        }
    }
    out
}

/// 引数を書いて使う関数: 1 文字の名前に、動く文字 1 つか式の引数。同じ名前を引数なしで使わない
fn called(texts: &[&str], inner: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut never: Vec<String> = Vec::new();
    let primed: Vec<String> = texts.iter().filter_map(|t| Scan::new(t)).flat_map(|s| {
        (0..s.len_tokens()).filter_map(|k| match s.tok(k) {
            Some(Tok::Var(n)) if s.after_primes(k) > k + 1 && s.tok(s.after_primes(k)) == Some(&Tok::LParen) => Some(n.clone()),
            _ => None,
        }).collect::<Vec<_>>()
    }).collect();
    for t in texts {
        let Some(s) = Scan::new(t) else { continue };
        for k in 0..s.len_tokens() {
            let Some(Tok::Var(n)) = s.tok(k) else { continue };
            let after = s.after_primes(k);
            let call = (s.tok(after) == Some(&Tok::LParen)).then(|| s.close(after)).flatten();
            let Some(c) = call else {
                // {vec_F} のような名前や、@diff(x) の x は来ない
                never.push(n.clone());
                continue;
            };
            let single = c == after + 2 && matches!(s.tok(after + 1), Some(Tok::Var(v)) if inner(v) || primed.contains(n));
            let known = (FUNCTIONS.contains(&n.as_str()) || matches!(n.as_str(), "U" | "V")) && s.arguments(after, c).iter().all(|a| names(a).iter().any(|v| inner(v)));
            if after > k + 1 || single || known { out.push(n.clone()) } else { never.push(n.clone()) }
        }
    }
    out.sort();
    out.dedup();
    out.retain(|n| !never.contains(n));
    out
}

/// 集合の波括弧でなく、ポアソン括弧か
fn brackets(own: &str, sheet: &Sheet) -> bool {
    if !own.contains('⦃') || own.contains(['⋆', '∘', '∖', '×', '∣', '∈', '⊆', '⊂', '∪', '∩', '∅', '|']) {
        return false;
    }
    // {f,g}=∂f/∂q… の行があれば、その括弧
    let defined = sheet.lines.iter().any(|l| l.trim() != own && l.trim().starts_with('⦃') && l.contains("@diff("));
    // f(x)=… の {f,x} は、シュワルツ微分
    let pairs: Vec<Vec<String>> = Scan::new(own).map(|s| (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Sym('⦃'))).filter_map(|k| Some(s.arguments(k, s.close(k)?).iter().map(|a| unwritten(a.trim())).collect())).collect()).unwrap_or_default();
    if sheet.lines.iter().filter_map(|l| definition(l.trim())).any(|d| pairs.iter().any(|p| matches!((p.as_slice(), d.1.as_slice()), ([f, x], [a]) if *f == d.0 && x == a))) {
        return false;
    }
    let pairs_only = |t: &str| {
        let Some(s) = Scan::new(t) else { return false };
        (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Sym('⦃'))).all(|k| s.close(k).is_some_and(|e| {
            let inside = s.arguments(k, e);
            inside.len() == 2 && inside.iter().all(|a| !names(a).is_empty())
        }))
    };
    if !pairs_only(own) {
        return false;
    }
    if defined {
        return true;
    }
    // 片側は括弧の無い式（集合は数に等しくならない）か、括弧に − や + が掛かっている
    let Some((l, r)) = own.split_once('=').filter(|(_, r)| !r.contains('=')) else { return false };
    let all = names(own);
    let canonical = |n: &String| {
        let head = n.split_once(SUB).map_or(n.as_str(), |p| p.0).trim_end_matches(|c: char| c.is_ascii_digit());
        head == "q" || head == "p"
    };
    let plain = |t: &str| !t.contains('⦃');
    let combined = |t: &str| split(t, |c| matches!(c, '+' | '-')).len() > 1 || own.matches('⦃').count() > 2;
    let bodies: Vec<String> = all.iter().filter_map(|n| sheet.lines.iter().filter(|x| x.trim() != own).find_map(|x| definition(x.trim()).filter(|d| d.0 == *n))).flat_map(|d| names(&d.2)).collect();
    if (plain(l) || plain(r)) && (all.iter().any(canonical) || bodies.iter().any(canonical)) {
        // A={1,2} の A は集合の名前
        return !(plain(l) && names(l).len() == 1 && Scan::new(l).is_some_and(|s| s.len_tokens() == 1) && !sheet.lines.iter().any(|x| x.trim() != own && definition(x.trim()).is_some_and(|d| names(l).contains(&d.0)) && !x.contains('⦃')));
    }
    // 集合は、数に等しくならない
    let number = |t: &str| plain(t) && names(t).is_empty() && !t.contains('∅');
    combined(l) || combined(r) || !all.is_empty() && (number(l) || number(r)) && all.iter().all(|n| FUNCTIONS.contains(&n.as_str()) || matches!(n.as_str(), "c" | "k" | "L" | "K"))
}

/// 確かめる等式と、読み方の指定
pub(super) struct Ask<'a> {
    /// 書いたままの行
    pub row: &'a str,
    /// ⇒ の左の条件
    pub before: Vec<String>,
    pub claims: Vec<String>,
    pub poisson: bool,
    /// ∇ の無い式も、場の計算として読む（積分の定理。[`super::boundary_theorems`]）
    pub space: bool,
    /// 平面の場（$z$ と 3 番目の成分が無い）
    pub flat: bool,
    /// 使う行が 1 つも無くても読む（ほかの段が読まなかった行）
    pub alone: bool,
    /// 左右の差の式だけを返す（[`super::round_regions`]）
    pub raw: bool,
}

pub(super) struct Verdict {
    /// 左右の違う値（成り立てば None）
    pub broken: Option<String>,
    /// 決められない理由
    pub unknown: Option<String>,
    pub note: String,
    /// 決めていない関数だけの公式（行の式を使っても、常微分方程式の条件は使っていない）
    pub general: bool,
    pub gaps: Vec<Term>,
}

/// $rN(1-\frac NK)$ の $N(\dots)$ は積: 括弧の中で、同じ名前を引数なしで使う。積の記号を足した文
pub(crate) fn products(text: &str, name: &str) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses(name) {
        let Some(c) = s.close(k + 1).filter(|_| s.tok(k + 1) == Some(&Tok::LParen)) else { continue };
        if s.uses(name).any(|j| j > k && j < c && s.tok(s.after_primes(j)) != Some(&Tok::LParen)) {
            out += &s.chars(from, s.end(k));
            out.push('*');
            from = s.start(k + 1);
        }
    }
    out + &s.chars(from, s.len())
}

struct Claim {
    left: String,
    right: String,
}

fn sides(t: &str) -> Option<Claim> {
    let s = Scan::new(t)?;
    let at = s.find_outside(|t| *t == Tok::Rel(Rel::Eq))?;
    let (left, right) = (s.until(at), s.from(at + 1));
    (!right.contains('=') && !right.trim().is_empty()).then_some(Claim { left, right })
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if looped(line, sheet) {
        return Ok(None);
    }
    crate::derivatives::elsewhere::unless_slashed(read_as_written, line, sheet, notes)
}

/// 点 2 つの矢印 $\overrightarrow{OM},\overrightarrow{OA},\overrightarrow{AM}$ が輪になっているか。
/// $\overrightarrow{OA}+\overrightarrow{AM}=\overrightarrow{OM}$ でつながるので、どれも別の文字とは読めない（vector_rules.rs が点の差で読む）
fn looped(line: &str, sheet: &Sheet) -> bool {
    let mut pairs: Vec<(char, char)> = Vec::new();
    for l in sheet.lines.iter().map(String::as_str).chain([line]) {
        for p in l.split("{vec_").skip(1) {
            let c: Vec<char> = p.chars().take(3).collect();
            if let [a, b, '}'] = c[..] {
                if a.is_ascii_uppercase() && b.is_ascii_uppercase() && a != b && !pairs.contains(&(a, b)) {
                    pairs.push((a, b));
                }
            }
        }
    }
    // 輪が無ければ、辺を 1 つずつ足すたびに、離れた 2 組がつながる
    let mut group: Vec<char> = ('A'..='Z').collect();
    pairs.into_iter().any(|(a, b)| {
        let at = |c: char| c as usize - 'A' as usize;
        let (p, q) = (group[at(a)], group[at(b)]);
        group.iter_mut().filter(|g| **g == q).for_each(|g| *g = p);
        p == q
    })
}

/// [`read`] の、/ を決まりどおりに読んだ答え
pub(crate) fn read_as_written(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    let marks = ["'", "@diff(", "∂", "_(", "((d ", "((d{", "⦃", "@grad", "@div", "@rot", "@lap", "_theta", "_phi"];
    if !line.contains('=') || !marks.iter().any(|m| line.contains(m)) && !curve_claim(line, sheet) && !value_claim(line, sheet) && swapped(line, sheet).is_none() {
        return Ok(None);
    }
    if line.contains(['∈', '∉', '∃', '∀', '⇔', '∨', '¬', '∣', '⟦', '≠', '<', '>', '≤', '≥', '[', '…']) || ["@forall", "@exists", "@lim", "@sum", "@prod", "@intset", "@cases", "@at(", "@laplace", "{delta}", "δ", "@jacobian", "{bar_", "conj("].iter().any(|w| line.contains(w)) {
        return Ok(None);
    }
    // 「f は x=a で極値をとる ⇒ f'(a)=0」の言葉は、この段では読めない（条件を読まずに f'(a) を計算していた）
    if line.contains(['は', 'が']) {
        return Ok(None);
    }
    if let Some(t) = swapped(line, sheet) {
        return Ok(Some(t));
    }
    let own = names(line);
    if sheet.lines.iter().filter(|l| l.contains('→')).filter_map(|l| l.split_once(':')).any(|(h, _)| own.contains(&unwritten(h.trim()))) {
        return Ok(None);
    }
    Ok(crate::expand::isolated(|| told(line, sheet, notes, false)))
}

/// 2 変数の関数の対称性 $G(x,s)=G(s,x)$・$K(x,s)=-K(s,x)$ は、どの 2 数でもと読む（図の座標だけの $G(x,y)=G(y,x)$ は、今までの読み）
fn swapped(line: &str, sheet: &Sheet) -> Option<String> {
    let (l, r) = line.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let call = |t: &str| crate::parser::definition_head(&format!("{t}=0"));
    let (name, args) = call(l)?;
    let (other, turned) = call(r.trim().trim_start_matches('-'))?;
    let [a, b] = args.as_slice() else { return None };
    let drawn = ["x", "y", "z"];
    let defined = sheet.lines.iter().any(|d| d.trim() != line && d.split_once('=').is_some_and(|(head, body)| call(head).is_some_and(|h| h.0 == name && h.1.len() == 2 && names(body).iter().any(|n| h.1.contains(n)))));
    (name == other && turned == [b.clone(), a.clone()] && defined && drawn.contains(&a.as_str()) != drawn.contains(&b.as_str()) && !sheet.params.contains_key(a) && !sheet.params.contains_key(b)).then(|| format!("@forall({}) @forall({}) {line}", written(a), written(b)))
}

/// ベクトルの微分方程式の段（[`crate::vector_ode`]）が読めない行 $\frac d{dt}|\mathbf v|^2=0$・$\nabla f=(\dots)$ を、ここで読めるときの、行の文（読めなければ None）
pub(crate) fn instead(src: &str, rows: &[String], params: &crate::eval::Params) -> Option<Vec<(String, Vec<String>)>> {
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    rows.iter().map(|r| {
        let mut notes = Vec::new();
        let sheet = Sheet::new(params, &lines, std::slice::from_ref(r));
        let t = match read(r, &sheet, &mut notes).ok()? {
            Some(t) => t,
            None => crate::derivatives::general_laws(r, &sheet)?,
        };
        crate::derivatives::answered(&t)?;
        Some((t, notes))
    }).collect()
}

/// ほかの段が読まなかった、行に無い関数だけの恒等式: $\frac1{r^2}\frac\partial{\partial r}\left(r^2\frac{\partial u}{\partial r}\right)=u_{rr}+\frac2ru_r$
pub(crate) fn identities(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    if !line.contains('=') || !line.contains("@diff(") && !line.contains(")'") || line.contains(['∈', '∉', '∃', '∀', '⇔', '⇒', '∨', '¬', '∣', '⟦', '⦃', '≠', '<', '>', '≤', '≥', '[', '…']) || line.matches('{').count() != line.matches("{vec_").count() || line.matches('@').count() != line.matches("@diff(").count() {
        return Ok(None);
    }
    // $(\frac d{dx}+x)(\frac d{dx}-x)f$ の、掛ける相手を後に書いた作用素は、関数の微分ではない
    if split(line, |c| c == '@').iter().any(|p| p.starts_with("diff(") && p.split_once(')').is_some_and(|q| q.1.trim_start().starts_with(['+', '-', ')']))) || line.split("@diff(").skip(1).any(|p| p.split_once(')').is_some_and(|q| q.1.trim_start().starts_with(['+', '-', ')']))) {
        return Ok(None);
    }
    // 両辺に、微分した括弧か導関数のある等式だけ（片側だけなら、関数を求める方程式）
    let marked = |t: &str| t.contains('\'') || t.contains("@diff(") || t.contains("_(");
    let claim = sides(line).is_some_and(|c| marked(&c.left) && marked(&c.right) && (c.left.contains("@diff(") && split(&c.left, |c| c == '@').iter().any(|p| p.starts_with("diff(") && p.split_once(')').is_some_and(|q| q.1.trim_start().starts_with('('))) || c.left.contains(")'") || swapped_partials(&c.left, &c.right)));
    if !claim {
        return Ok(None);
    }
    Ok(crate::expand::isolated(|| told(line, sheet, notes, true)))
}

/// 両辺が、同じ文字での 2 回以上の微分の、順を替えたものか（$\partial_x\partial_yf=\partial_y\partial_xf$。$f_{xx}=f_{yy}$ は f を求める方程式）
fn swapped_partials(l: &str, r: &str) -> bool {
    let by = |t: &str| {
        let mut v: Vec<String> = t.split("@diff(").skip(1).filter_map(|p| p.split_once(')')).map(|p| p.0.split_whitespace().collect()).collect();
        v.sort();
        v
    };
    // (∂_x+x)(∂_x-x)f のような作用素の積は、ほかの段
    let of = |t: &str| derivative_of(t.trim().trim_start_matches('-'));
    by(l).len() > 1 && by(l) == by(r) && of(l).is_some() && of(l) == of(r)
}

/// 微分の無い等式で、時刻の式で決めた 2 つ以上の量の関係か（$v^2-v_0^2=2ax$）
fn curve_claim(line: &str, sheet: &Sheet) -> bool {
    let own = names(line);
    let polar = |c: &str| sheet.lines.iter().filter(|l| l.trim() != line).filter_map(|l| definition(l.trim())).any(|d| d.0 == c && names(&d.2).iter().any(|n| n == "r") && names(&d.2).iter().any(|n| n == "theta" || n == "phi"));
    if own.iter().any(|n| n == "x") && own.iter().any(|n| n == "y") && own.iter().all(|n| matches!(n.as_str(), "x" | "y" | "z" | "r" | "theta" | "phi")) && own.iter().any(|n| n == "r" || n == "theta") && polar("x") && polar("y") {
        return true;
    }
    let hit: Vec<(String, Vec<String>, String)> = sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != line).filter_map(definition).filter(|d| own.contains(&d.0) && names(&d.2).iter().any(|n| n == "t")).collect();
    // 定数の文字の無い f(t)=g(t) は、t を求める方程式
    let constants = hit.iter().any(|d| names(&d.2).iter().any(|n| !COORDINATES.contains(&n.as_str())));
    hit.len() > 1 && constants && hit.iter().any(|d| !COORDINATES.contains(&d.0.as_str())) && !line.contains('⦃')
}

/// 決めていない定数の残る関数の値 $T(0)=T_0$・$N(\frac{\ln2}\lambda)=\frac{N_0}2$・$u(x,0)=\phi(x)$ と、導関数で決めた量の 2 つ目の行 $W(x)=e^{2x}$
fn value_claim(line: &str, sheet: &Sheet) -> bool {
    let Some(s) = Scan::new(line) else { return false };
    if definition(line).is_some_and(|d| d.1.is_empty() && !COORDINATES.contains(&d.0.as_str()) && sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != line).filter_map(definition).any(|e| e.0 == d.0 && e.1.is_empty() && (e.2.contains('\'') || e.2.contains("@diff(")))) {
        return true;
    }
    let free = |n: &String| !sheet.params.contains_key(n) && !crate::derivatives::taken(sheet, n);
    let rows: Vec<(String, Vec<String>, String)> = sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != line).filter_map(definition).collect();
    let letters = |t: &str| names(t).iter().any(|n| free(n) && !COORDINATES.contains(&n.as_str()));
    // E=ħω, p=ħk, ω=ħk²/2m の下の E=p²/2m
    if definition(line).is_some_and(|d| d.1.is_empty() && !COORDINATES.contains(&d.0.as_str()) && letters(&d.2) && rows.iter().any(|e| e.0 == d.0 && e.1.is_empty() && letters(&e.2)) && names(&d.2).iter().any(|n| rows.iter().any(|e| e.0 == *n))) {
        return true;
    }
    if line.contains("{vec_") && names(line).iter().any(|n| n.starts_with("vec_") && rows.iter().any(|e| e.0 == *n && e.1.is_empty() && names(&e.2).iter().any(|m| m.starts_with("vec_")) && letters(&e.2))) {
        return true;
    }
    // y=A sin λx の y(0)・y(π)
    let graph = sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != line).filter_map(definition).any(|d| {
        d.0 == "y" && d.1.is_empty() && names(&d.2).iter().any(|n| n == "x") && names(&d.2).iter().any(|n| !COORDINATES.contains(&n.as_str()) && free(n))
    });
    if graph && !names(line).iter().any(|n| n == "x") && s.uses("y").all(|k| s.tok(k + 1) == Some(&Tok::LParen)) && s.uses("y").next().is_some() {
        return true;
    }
    sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != line).filter_map(definition).filter(|d| d.1.iter().any(|a| COORDINATES.contains(&a.as_str()) || matches!(a.as_str(), "r" | "s" | "theta" | "n"))).any(|d| {
        let marked = d.2.contains('\'') || d.2.contains("@diff(");
        // T_a は関数 T の名前を使うが、別の定数
        let open = names(&d.2).iter().any(|n| !d.1.contains(n) && !COORDINATES.contains(&n.as_str()) && (free(n) || *n == d.0));
        s.uses(&d.0).any(|k| s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1).is_some_and(|c| {
            let same = s.arguments(k + 1, c).iter().map(|a| unwritten(a.trim())).eq(d.1.iter().cloned());
            if same { marked && definition(line).is_some_and(|e| !e.2.trim_start().starts_with('(') && !e.2.contains(',')) } else { open && s.arguments(k + 1, c).len() == d.1.len() }
        }))
    })
}

/// 決めていない関数・場の ψ の、計算の中での名前
const WAVE: &str = "wavepsi";

/// 場の φ の、計算の中での名前（`phi(…)` はトーシェント関数の名前でもある）
const FIELD_PHI: &str = "wavephi";

fn waves(t: &str) -> String {
    renamed(t, "psi", WAVE)
}

/// ギリシャ文字の名前 `from` を `{to}` に
fn renamed(t: &str, from: &str, to: &str) -> String {
    if !t.contains(from) {
        return t.into();
    }
    let name: Vec<char> = from.chars().collect();
    let c: Vec<char> = t.replace(&format!("{{{from}}}"), from).chars().collect();
    let (mut out, mut k) = (String::new(), 0);
    while k < c.len() {
        let edge = |j: Option<&char>| j.is_none_or(|c| !c.is_alphabetic());
        if c[k..].starts_with(&name) && edge(k.checked_sub(1).and_then(|j| c.get(j))) && edge(c.get(k + name.len())) {
            out += &format!("{{{to}}}");
            k += name.len();
        } else {
            out.push(c[k]);
            k += 1;
        }
    }
    out
}

/// 後ろに微分する式の無い $(\partial_x+x)f$ の $\partial_x$ があるか（作用素の和・積は、ほかの段が読む）
fn operators(text: &str) -> bool {
    Scan::new(text).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && s.close(k + 1).is_some_and(|c| matches!(s.tok(c + 1), None | Some(Tok::RParen | Tok::Plus | Tok::Minus | Tok::Star | Tok::Rel(_))))))
}

/// 2 回続けて呼んだ値 $L(p)(x)$、2 文字以上の命令の名前、微分形式の $d(f)=\dots dx$ があるか
fn foreign(text: &str) -> bool {
    let Some(s) = Scan::new(text) else { return true };
    let named = |n: &str| {
        let head = n.split_once('_').map_or(n, |p| p.0).trim_end_matches(|c: char| c.is_ascii_digit());
        n.starts_with("vec_") || head.chars().count() == 1 || n == "hbar" || crate::expand::screen_name(head).chars().count() == 1
    };
    (0..s.len_tokens()).any(|k| match s.tok(k) {
        Some(Tok::Var(n)) if !named(n) => true,
        Some(Tok::Var(n)) if n == "d" => k > 0 && s.tok(k - 1) == Some(&Tok::RParen) && matches!(s.tok(k + 1), Some(Tok::Var(v)) if COORDINATES.contains(&v.as_str())) || s.tok(k + 1) == Some(&Tok::LParen),
        Some(Tok::Var(_)) => {
            let at = s.after_primes(k);
            s.tok(at) == Some(&Tok::LParen) && s.close(at).is_some_and(|c| c == at + 2 && s.tok(c + 1) == Some(&Tok::LParen) && s.close(c + 1) == Some(c + 3) && matches!(s.tok(at + 1), Some(Tok::Var(_))))
        }
        _ => false,
    })
}

/// 番号が文字の $\{q_i,p_j\}=\delta_{ij}$ を、番号が同じ組と違う組の 2 つの式に（ほかの番号でも、名前が替わるだけ）
fn numbered(line: &str) -> Option<String> {
    let index = |t: &str, n: &str, k: &str| ["q", "p"].iter().fold(t.to_string(), |t, v| t.replace(&format!("{{{v}{SUB}{n}}}"), &format!("{v}{k}")).replace(&format!("{v}_({n})"), &format!("{v}{k}")));
    if !line.contains('⦃') || line.contains(['∧', '⇒']) || index(line, "i", "") == line || index(line, "j", "") == line {
        return None;
    }
    let one = |i: &str, j: &str| index(&index(line, "i", &format!("_{i}")), "j", &format!("_{j}")).replace("@cdiff(ij)", if i == j { "1" } else { "0" });
    Some(format!("{}∧{}", one("1", "1"), one("1", "2")))
}

fn told(line: &str, sheet: &Sheet, notes: &mut Vec<String>, alone: bool) -> Option<String> {
    if foreign(line) || operators(line) {
        return None;
    }
    // 添字の名前 L_x・p_y
    let whole: Vec<String>;
    let (line, sheet) = if line.contains('⦃') {
        whole = sheet.lines.iter().map(|l| joined(l).unwrap_or_else(|| l.clone())).collect();
        (joined(line)?, &Sheet::new(sheet.params, &whole, &[]))
    } else {
        (line.to_string(), sheet)
    };
    let line = line.as_str();
    // 座標の行の下の u_θ=… は、関数 u の導関数
    let slope = crate::generic::left_name(line).is_some_and(|n| n.split_once('_').is_some_and(|(h, _)| FUNCTIONS.contains(&h))) && ["x", "y"].iter().all(|c| sheet.lines.iter().any(|l| definition(l.trim()).is_some_and(|d| d.0 == *c)));
    // 自分が名前を決める行
    if !slope && definition(line).is_some_and(|d| !sheet.lines.iter().any(|l| l.trim() != line && definition(l.trim()).is_some_and(|e| e.0 == d.0))) {
        return None;
    }
    let typed = line;
    let pairs = numbered(line);
    let line = pairs.as_deref().unwrap_or(line);
    let poisson = brackets(line.split('∧').next().unwrap_or(line), sheet);
    if line.contains('⦃') && !poisson {
        return None;
    }
    let (before, own) = match split(line, |c| c == '⇒').as_slice() {
        [own] => (Vec::new(), own.to_string()),
        [a, own] => (split(bare(a), |c| matches!(c, '∧' | ',')).into_iter().map(|t| bare(t).to_string()).collect(), own.to_string()),
        _ => return None,
    };
    let claims: Vec<String> = split(&own, |c| matches!(c, '∧' | ',')).into_iter().flat_map(|t| {
        let t = bare(t).trim().to_string();
        let parts: Vec<String> = split(&t, |c| c == '=').into_iter().map(str::to_string).collect();
        if parts.len() < 3 { vec![t] } else { parts.windows(2).map(|p| format!("{}={}", p[0], p[1])).collect() }
    }).collect();
    if claims.iter().any(|c| sides(c).is_none()) {
        return None;
    }

    let v = judged(&Ask { row: typed, before, claims, poisson, space: false, flat: false, alone, raw: false }, sheet)?;
    if !v.note.is_empty() {
        notes.push(v.note);
    }
    // 決めていない関数の公式は、ほかの段も同じ答えなら、その文（どんな f でも・反例の関数）で
    if v.general && v.unknown.is_none() {
        let agrees = |t: &str| crate::derivatives::answered(t).is_some_and(|a| if v.broken.is_some() { a.kind.contains("成り立たない（偽）") } else { a.kind.starts_with("成り立つ（真）") });
        if crate::derivatives::general_laws(line, sheet).is_some_and(|t| agrees(&t)) {
            notes.clear();
            return None;
        }
    }
    let kind = match v.broken {
        _ if v.unknown.is_some() => v.unknown.unwrap_or_default(),
        None => "成り立つ（真）。導関数を計算して条件の行を入れると、左右が等しくなります".to_string(),
        Some(why) => format!("成り立たない（偽）。反例: {why}"),
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 等式を確かめる。決められなければ None
/// 分数でない $df$・$dx$ のある文か
fn total(text: &str) -> bool {
    Scan::new(text).is_some_and(|s| (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Var("d".into())) && matches!(s.tok(k + 1), Some(Tok::Var(_)))))
}

pub(super) fn judged(ask: &Ask, sheet: &Sheet) -> Option<Verdict> {
    let Ask { row: line, before, claims, poisson, .. } = ask;
    let poisson = *poisson || !claims.iter().any(|c| c.contains('⦃')) && sheet.lines.iter().any(|l| l.contains('⦃') && l.contains('\'') && brackets(l.trim(), sheet));
    // ψ( は、字句ではディガンマ関数の名前なので、別の名前に
    let wave = |t: &str| (0..3).fold(waves(t), |t, k| t.replace(&format!("}}_{k}"), &format!("{k}}}")));
    let claims: Vec<String> = claims.iter().map(|c| wave(c)).collect();
    // 1 つの名前にする添字と、分数の微分
    let space = |t: &str| ["@grad", "@div", "@rot", "@lap"].iter().any(|w| t.contains(w));
    let mut slots = Vec::new();
    let tight = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let mine: Vec<String> = claims.iter().map(|c| tight(c)).chain([tight(line)]).collect();
    // 自分の行か、自分を「かつ」・⇒ でつないだ行（つないだ文は 1 つずつ確かめられる）
    let own_row = |l: &str| mine.contains(&tight(l)) || split(l, |c| matches!(c, '∧' | '⇒' | ',')).iter().any(|p| mine.contains(&tight(bare(p))));
    let end = sheet.lines.iter().position(|l| tight(l) == mine[mine.len() - 1]).unwrap_or(sheet.lines.len());
    let others: Vec<String> = before.iter().cloned().chain(sheet.lines.iter().enumerate().filter(|(k, l)| !own_row(l) && (*k < end || definition(l.trim()).is_some())).map(|(_, l)| l.trim().to_string()).filter(|l| !(ask.raw && l.contains('⦃')) && !l.split_once('=').is_some_and(|(a, b)| a.trim() == b.trim()))).collect();
    // 画面は、y(x)=… と書いた行を y=… の形でも渡す。同じ式なら、書いた形だけを使う
    let twice = |l: &String| definition(l).is_some_and(|d| d.1.is_empty() && others.iter().any(|o| o != l && definition(o).is_some_and(|e| e.0 == d.0 && !e.1.is_empty() && tight(&e.2) == tight(&d.2))));
    let others: Vec<String> = others.iter().filter(|l| !twice(l)).cloned().collect();
    let mut lines: Vec<String> = Vec::new();
    for l in &others {
        let l = wave(l);
        // N'=rN(1-N/K) の N(…) は積
        let l = moving(&l, "#").iter().fold(l, |t, n| products(&t, n));
        lines.push(fractions(&l, &mut slots).unwrap_or(l));
    }
    let flow = ["vec_u", "vec_v"].into_iter().find(|v| claims.iter().chain(&others).any(|l| l.contains(v)));
    for l in lines.iter_mut().filter(|l| l.contains("((D ")) {
        if let Some(t) = material(l, flow) {
            *l = fractions(&t, &mut slots).unwrap_or(t);
        }
    }
    let claims: Vec<String> = claims.iter().map(|c| fractions(&material(c, flow)?, &mut slots)).collect::<Option<_>>()?;
    // 全微分 df=f_xdx+f_ydy の d は、数の文字ではない
    // $y'=-cy+dxy$ の行があれば、d は数の文字
    let number = lines.iter().any(|l| (l.contains('\'') || l.contains("@diff(")) && total(l));
    if !number && claims.iter().any(|c| total(c)) && !lines.iter().any(|l| definition(l).is_some_and(|d| d.0 == "d")) && !sheet.params.contains_key("d") {
        return None;
    }

    // 使う名前でつながる行
    let heads: Vec<Option<(String, Vec<String>, String)>> = lines.iter().map(|l| definition(l).filter(|d| !l.contains(['⦃', '∣', '⟦', '∈', '…', '@']) || l.contains("@diff(") || space(l) || (l.contains("@int(") || l.contains("@cases(")) && !d.2.contains('∣'))).collect();
    let mut reach: Vec<String> = claims.iter().flat_map(|c| names(c)).collect();
    let mut used: Vec<bool> = (0..lines.len()).map(|k| k < before.len()).collect();
    reach.extend(lines.iter().take(before.len()).flat_map(|l| names(l)));
    let link = |n: &String| !COORDINATES.contains(&n.as_str());
    loop {
        let found = (0..lines.len()).find(|&k| !used[k] && match &heads[k] {
            Some(d) => reach.contains(&d.0),
            None => {
                let own = names(&lines[k]);
                let prime: Vec<String> = ["t", "x", "s"].iter().flat_map(|v| moving(&lines[k], v)).collect();
                own.iter().any(|n| (link(n) || prime.contains(n)) && reach.contains(n))
            }
        });
        let Some(k) = found else { break };
        used[k] = true;
        reach.extend(names(&lines[k]));
    }
    // 座標を式で決めた行は、Δw・w_r のある行へ
    let polar_row = |k: usize| heads[k].as_ref().is_some_and(|d| d.1.is_empty() && matches!(d.0.as_str(), "x" | "y" | "z") && names(&d.2).iter().any(|n| matches!(n.as_str(), "r" | "theta" | "phi" | "rho")));
    if claims.iter().any(|c| (c.contains("@lap") || c.contains("_(") || c.contains("@diff(")) && names(c).iter().any(|n| matches!(n.as_str(), "r" | "theta" | "phi" | "rho"))) {
        for k in (0..lines.len()).filter(|k| polar_row(*k)) {
            used[k] = true;
            reach.extend(names(&lines[k]));
        }
    }
    reach.sort();
    reach.dedup();
    let reached: Vec<usize> = (0..lines.len()).filter(|k| used[*k]).collect();
    // 位置ベクトル r=(x,y,z) は、行が無くてもそう読む
    let waving = !ask.space && ask.claims.iter().any(|c| c.contains("∂") && c.contains("vec_")) && reached.iter().any(|&k| heads[k].as_ref().is_some_and(|d| d.0.starts_with("vec_") && d.1.is_empty() && names(&d.2).iter().any(|n| n == "vec_r")));
    let place = (ask.space || waving || claims.iter().any(|c| space(c))) && !lines.iter().chain(&claims).any(|l| definition(l).is_some_and(|d| d.0 == "vec_r") || l.contains("{vec_r} '") || l.contains("{vec_r}'")) && claims.iter().chain(reached.iter().map(|&k| &lines[k])).any(|c| names(c).iter().any(|n| n == "vec_r"));
    let components = place || claims.iter().all(|c| space(c)) && claims.iter().any(|c| c.contains(','));
    if reached.is_empty() && !poisson && !ask.space && !ask.alone && !components {
        return None;
    }
    let defined = |n: &str| reached.iter().any(|&k| heads[k].as_ref().is_some_and(|d| d.0 == n));
    let text_of = |k: usize| lines[k].as_str();
    let everything: Vec<&str> = claims.iter().map(String::as_str).chain(reached.iter().map(|&k| text_of(k))).collect();
    if everything.iter().any(|t| ["@sum", "@lim", "@intset", "@falling", "@restrict"].iter().any(|w| t.contains(w))) {
        return None;
    }

    // どの微分か
    let polar = ["r", "theta", "phi", "rho", "s"];
    let coordinate = |n: &str| reached.iter().any(|&k| heads[k].as_ref().is_some_and(|d| d.0 == n && d.1.is_empty() && !names(&d.2).is_empty() && names(&d.2).iter().all(|v| polar.contains(&v.as_str()) || v == "u" || v == "v")));
    let many: Vec<(String, Vec<String>)> = reached.iter().filter_map(|&k| heads[k].as_ref()).filter_map(|d| {
        // 積分の核 G(x,s) の s は、動く文字ではない
        if d.1.len() > 1 && !d.1.iter().any(|a| everything.iter().any(|t| t.contains(&format!("@int({},", written(a))))) {
            return Some((d.0.clone(), d.1.clone()));
        }
        // 引数を書かない u=sin(x-ct)
        let own: Vec<String> = COORDINATES.iter().filter(|c| names(&d.2).iter().any(|n| n == *c)).map(|c| c.to_string()).collect();
        let shown = claims.iter().any(|c| c.contains(&format!("{}_(", d.0)) || COORDINATES.iter().any(|x| ["", ",2"].iter().any(|n| c.contains(&format!("@diff({x}{n}) {}", d.0)))));
        (d.1.is_empty() && shown && own.len() > 1 && partial_names(&d.2).is_empty()).then(|| (d.0.clone(), own))
    }).collect();
    let primes = |n: &String| everything.iter().any(|t| moving(t, "t").contains(n));
    let in_coordinates = coordinate("x") && coordinate("y") && !everything.iter().any(|t| t.contains("vec_") || ["@grad", "@div", "@rot"].iter().any(|w| t.contains(w)));
    // u_x・∂P/∂y の、行で決めていない関数と、微分する文字
    let partials: Vec<(String, Vec<String>)> = everything.iter().flat_map(|t| partial_names(t)).filter(|p| !defined(&p.0) && !sheet.params.contains_key(&p.0)).collect();
    let by_all: Vec<String> = everything.iter().flat_map(|t| partial_names(t)).flat_map(|p| p.1).collect();
    let several = ["x", "y", "z", "t"].iter().filter(|c| by_all.iter().any(|b| b == *c)).count() > 1;
    let mode = if ask.space || waving && place || everything.iter().any(|t| space(t)) && !in_coordinates {
        Mode::Space
    } else if coordinate("x") && coordinate("y") {
        Mode::Coordinates
    } else if !poisson && !many.is_empty() && !many.iter().any(|m| m.1.iter().any(|a| primes(a))) && !(claims.iter().all(|c| c.contains("@int(") && !c.contains("_(") && !c.contains("@diff("))) {
        Mode::Plane
    } else if !poisson && !partials.is_empty() && several && by_all.iter().all(|b| COORDINATES.contains(&b.as_str())) && !everything.iter().any(|t| t.contains('\'')) {
        Mode::Space
    } else {
        Mode::Motion
    };
    let planar = !by_all.is_empty() && !ask.space && by_all.iter().all(|b| matches!(b.as_str(), "x" | "y" | "t")) && !everything.iter().any(|t| t.contains("vec_") || t.contains("@rot") || names(t).iter().any(|n| n == "z"));
    let radial = mode == Mode::Motion && ask.alone && !by_all.is_empty() && !everything.iter().any(|t| t.contains('\''));

    let mut ring = Ring::new(sheet.params);
    let mut extra: Vec<(String, Vec<String>, String)> = Vec::new();
    let mut prepared: Vec<String> = Vec::new();
    let mut targets = claims.clone();
    let mut time = String::new();
    match mode {
        Mode::Motion => {
            // 時刻の文字
            let by: Vec<String> = everything.iter().filter_map(|t| Scan::new(t)).flat_map(|s| {
                (0..s.len_tokens()).filter_map(|k| match (s.tok(k), s.tok(k + 2)) {
                    (Some(Tok::Op(o)), Some(Tok::Var(v))) if o == "diff" => Some(v.clone()),
                    _ => None,
                }).collect::<Vec<_>>()
            }).collect();
            if !poisson && !radial && by.iter().any(|v| v == "x") && by.iter().any(|v| v == "y") && !everything.iter().any(|t| t.contains('\'')) && !by.iter().any(|v| v == "t") {
                return None;
            }
            // ∂_t(e^{-t}sin x)=∂_x^2(e^{-t}sin x) の x は、t の関数ではない
            let still = |v: &str| by.iter().any(|b| b == v) && !everything.iter().any(|t| moving(t, "t").iter().any(|n| n == v));
            if !poisson && !radial && by.iter().any(|v| v == "t") && ["x", "y", "z"].iter().any(|v| still(v)) && !everything.iter().any(|t| t.contains('\'')) && slots.is_empty() {
                return None;
            }
            let bare_primes: Vec<String> = everything.iter().flat_map(|t| moving(t, "#")).collect();
            time = if by.iter().any(|v| v == "t") || reach.iter().any(|n| n == "t") || bare_primes.iter().any(|n| n == "x" || n.starts_with("vec_")) || poisson {
                "t".into()
            } else if reach.iter().any(|n| n == "x") || by.iter().any(|v| v == "x") || !reach.iter().any(|n| n == "s") {
                "x".into()
            } else {
                "s".into()
            };
            if !radial && everything.iter().any(|t| indexed(t, &others)) {
                return None;
            }
            for t in lines.iter_mut().chain(targets.iter_mut()).filter(|_| !radial) {
                if let Some(p) = joined(t).and_then(|t| primed(&t, &time)) {
                    *t = p;
                }
            }
            ring.axes = vec![time.clone()];
            if radial {
                // 1 つの文字での偏微分だけの恒等式
                let mut by = by_all.clone();
                by.sort();
                by.dedup();
                let fields: Vec<(String, Vec<String>)> = partials.iter().map(|p| (p.0.clone(), by.clone())).collect();
                for t in targets.iter_mut() {
                    *t = subscripts(t, &fields, &by, &mut extra)?;
                }
                time = by[0].clone();
                ring.axes = by;
            }
        }
        Mode::Plane => {
            let mut axes: Vec<String> = Vec::new();
            many.iter().for_each(|m| m.1.iter().for_each(|a| if !axes.contains(a) { axes.push(a.clone()) }));
            if axes.len() > 4 {
                return None;
            }
            for t in targets.iter_mut() {
                *t = subscripts(t, &many, &axes, &mut extra)?;
            }
            ring.axes = axes;
        }
        Mode::Coordinates => {
            let mut axes: Vec<String> = polar.iter().map(|p| p.to_string()).filter(|p| reached.iter().any(|&k| heads[k].as_ref().is_some_and(|d| matches!(d.0.as_str(), "x" | "y" | "z") && names(&d.2).contains(p)))).collect();
            let solid = coordinate("z") || reach.iter().any(|n| n == "z") || claims.iter().any(|c| c.contains("_(zz)") || c.contains("_(z)"));
            if solid && !coordinate("z") {
                axes.push("z".into());
            }
            let coordinates: Vec<String> = ["x", "y", "z"].iter().take(if solid { 3 } else { 2 }).map(|s| s.to_string()).collect();
            let free: Vec<String> = FUNCTIONS.iter().map(|f| f.to_string()).filter(|f| !defined(f) && !sheet.params.contains_key(f) && !axes.contains(f)).collect();
            let fields: Vec<(String, Vec<String>)> = free.iter().cloned().map(|f| (f, coordinates.clone())).chain(axes.iter().filter(|a| a.as_str() != "z").map(|a| (a.clone(), coordinates.clone()))).collect();
            let letters: Vec<String> = axes.iter().chain(&coordinates).cloned().collect();
            for t in targets.iter_mut() {
                *t = laplacians(t, &coordinates)?;
                *t = subscripts(t, &fields, &letters, &mut extra)?;
            }
            // 微分されている u だけが関数
            ring.hidden = free.into_iter().filter(|f| claims.iter().any(|c| names(c).iter().any(|n| n == f || n.split_once('_').is_some_and(|p| p.0 == f)))).map(|f| (f, coordinates.clone())).collect();
            if ring.hidden.is_empty() {
                // r_x=x/r: 座標の並びだけ教える
                ring.hidden.push(("#u".into(), coordinates));
            }
            ring.axes = axes;
        }
        Mode::Space => {
            // $t(x,y)=x^2+y^2$ の t は、時刻の座標でなく、行で決めた関数
            if reached.iter().filter_map(|&k| heads[k].as_ref()).any(|d| !d.1.is_empty() && COORDINATES.contains(&d.0.as_str())) {
                return None;
            }
            let indices: Vec<&str> = INDICES.into_iter().filter(|n| defined(n)).collect();
            for t in lines.iter_mut().chain(targets.iter_mut()) {
                *t = renamed(t, "phi", FIELD_PHI);
                if let Some(p) = crate::derivatives::carried_text(t) {
                    *t = p;
                }
                if let Some(p) = nablas(t) {
                    *t = p;
                }
                if let Some(p) = Scan::new(t).filter(|s| s.uses("n").next().is_some()).and_then(|_| crate::basis::replaced(t, "n", &format!("{{{POWER}}}"))) {
                    *t = p;
                }
                // $k=\sqrt{x^2+y^2}$ の $\Delta\ln k$ も、番号 k の差分ではない
                for n in &indices {
                    if let Some(p) = crate::basis::replaced(t, n, &format!("{{{INDEX}{n}}}")) {
                        *t = p;
                    }
                }
            }
            ring.axes = COORDINATES.iter().filter(|c| !ask.flat || **c != "z").map(|s| s.to_string()).collect();
            ring.space = true;
            ring.flat = ask.flat;
            // u_x=v_y・u_y=-v_x の下の ∇u·∇v は、平面の場
            if planar {
                ring.axes.retain(|a| a != "z");
            }
            if !by_all.is_empty() {
                let axes = ring.axes.clone();
                let mut fields: Vec<(String, Vec<String>)> = partials.iter().map(|p| (p.0.clone(), axes.clone())).collect();
                fields.extend(reached.iter().filter_map(|&k| heads[k].as_ref()).map(|d| (d.0.clone(), axes.clone())));
                fields.dedup_by(|a, b| a.0 == b.0);
                for t in lines.iter_mut().chain(targets.iter_mut()) {
                    if let Some(p) = subscripts(t, &fields, &axes, &mut extra) {
                        *t = p;
                    }
                }
            }
        }
    }
    prepared.extend(reached.iter().map(|&k| lines[k].clone()));
    ring.slots = slots;

    // ポアソン括弧
    let round = |t: &str| t.replace('⦃', &format!("{{{POISSON}}}(")).replace('⦄', ")");
    let mut bracket_row = None;
    if poisson {
        for t in &others {
            let Some((l, r)) = t.split_once('=').filter(|(l, _)| l.trim().starts_with('⦃')) else { continue };
            let inner = l.trim().trim_start_matches('⦃').trim_end_matches('⦄').split(',').map(|n| unwritten(n.trim())).collect::<Vec<_>>();
            let [f, g] = inner.as_slice() else { continue };
            if r.contains("@diff(") && !r.contains('⦃') {
                bracket_row = Some((f.clone(), g.clone(), r.trim().to_string(), t.clone()));
                break;
            }
        }
        targets.iter_mut().for_each(|t| *t = round(t));
        prepared.iter_mut().for_each(|t| if Some(t.trim()) != bracket_row.as_ref().map(|b| b.3.trim()) { *t = round(t) });
    }

    // 定義と条件に分ける
    let mut given: Vec<(String, Vec<String>, String)> = Vec::new();
    let mut conditions: Vec<String> = Vec::new();
    let mut assume = Assumptions::default();
    // sin nπx の番号
    let mut whole: Vec<String> = Vec::new();
    let mut unread = false;
    for t in &prepared {
        if bracket_row.as_ref().is_some_and(|b| b.3.trim() == t.trim()) {
            continue;
        }
        if t.contains(['<', '>', '≤', '≥', '≠']) && !t.contains("@cases(") {
            unread |= !range(t, &mut assume);
            continue;
        }
        if t.contains("@cases(") && definition(t).is_none() {
            return None;
        }
        match definition(t) {
            Some(d) if !given.iter().any(|g| g.0 == d.0) && !sheet.params.contains_key(&d.0) && !ring.axes.contains(&d.0) => given.push(d),
            _ => match split(t, |c| matches!(c, '∧' | ',')).into_iter().map(|p| sides(bare(p)).map(|_| bare(p).to_string())).collect::<Option<Vec<_>>>() {
                Some(v) => conditions.extend(v),
                None => unread = true,
            },
        }
    }
    given.extend(extra);
    if place {
        given.push(("vec_r".into(), Vec::new(), "(x,y,z)".into()));
        if !given.iter().any(|g| g.0 == "r") && !sheet.params.contains_key("r") {
            given.push(("r".into(), Vec::new(), "sqrt(x^(2)+y^(2)+z^(2))".into()));
        }
    }
    // -u''=f の f: 引数を書いて使う関数
    let mut argued: Vec<String> = Vec::new();
    let free_name = |n: &String| !given.iter().any(|g| g.0 == *n) && !sheet.params.contains_key(n);
    if mode == Mode::Motion {
        let bodies: Vec<&str> = given.iter().map(|g| g.2.as_str()).filter(|b| b.contains("@int(")).collect();
        for f in called(&bodies, &|v: &str| bodies.iter().any(|b| b.contains(&format!("@int({v},")))).into_iter().filter(free_name) {
            for t in targets.iter_mut() {
                if let Some(p) = Scan::new(t).filter(|s| s.uses(&f).all(|k| s.tok(s.after_primes(k)) != Some(&Tok::LParen))).and_then(|_| crate::basis::replaced(t, &f, &format!("{}({time})", written(&f)))) {
                    *t = p;
                }
                argued.push(f.clone());
            }
        }
    }
    let texts: Vec<&str> = targets.iter().map(String::as_str).chain(given.iter().map(|g| g.2.as_str())).chain(conditions.iter().map(String::as_str)).collect();
    let free = |n: &String| !given.iter().any(|g| g.0 == *n) && !sheet.params.contains_key(n) && !ring.axes.contains(n) && n != POISSON && !n.starts_with("slot");
    let mut all: Vec<String> = texts.iter().flat_map(|t| names(t)).collect();
    all.sort();
    all.dedup();
    // 時刻での動き方を決める行の無い文字
    let mut loose: Vec<String> = Vec::new();
    match mode {
        Mode::Motion => {
            let mut movers: Vec<String> = texts.iter().flat_map(|t| moving(t, &time)).chain(ring.slots.iter().map(|s| s.1.clone())).filter(free).collect();
            // ∫p dx の p も関数
            for t in &texts {
                let mut rest = *t;
                while let Some(k) = rest.find(&format!("@int({time})")) {
                    rest = &rest[k + 4..];
                    if let Some(body) = rest.split_once(')').map(|p| p.1.trim_start()).filter(|b| b.starts_with('(')).and_then(|b| matching(b).map(|e| &b[1..e])) {
                        movers.extend(names(body).into_iter().filter(|n| free(n)));
                    }
                }
            }
            if radial {
                movers.extend(partials.iter().map(|p| p.0.clone()));
            }
            movers.sort();
            movers.dedup();
            movers.retain(|n| !argued.contains(n));
            let (vectors, scalars): (Vec<String>, Vec<String>) = movers.into_iter().partition(|n| n.starts_with("vec_"));
            let inner = |v: &str| scalars.iter().any(|m| m == v) || v == time || given.iter().any(|g| g.2.contains(&format!("@int({v},"))) || given.iter().any(|g| g.0 == v) || poisson && (matches!(v, "x" | "y" | "z" | "r" | "theta") || matches!(v.split(SUB).next().unwrap_or(v).trim_end_matches(|c: char| c.is_ascii_digit()), "q" | "p"));
            let scalars_open = called(&texts, &inner);
            ring.open = scalars_open.into_iter().filter(free).filter(|n| !scalars.contains(n)).collect();
            ring.scalars = scalars;
            ring.vectors = vectors;
            // 正準変数
            let has = |n: &str| all.iter().any(|m| m == n);
            for (q, p) in [("q", "p"), ("q1", "p1"), ("q2", "p2"), ("q3", "p3"), ("x", "psubx"), ("y", "psuby"), ("z", "psubz"), ("theta", "p_theta"), ("r", "psubr"), ("phi", "p_phi")] {
                if has(p) || has(q) && q.starts_with('q') {
                    ring.pairs.push((q.into(), p.into()));
                }
            }
            if ring.pairs == [("q".to_string(), "p".to_string())] && !has("q") && has("x") {
                ring.pairs = vec![("x".into(), "p".into())];
            }
            if poisson {
                if ring.pairs.is_empty() {
                    ring.pairs.push(("q".into(), "p".into()));
                }
                let args: Vec<String> = ring.pairs.iter().map(|p| p.0.clone()).chain(ring.pairs.iter().map(|p| p.1.clone())).collect();
                ring.hidden = all.iter().filter(|n| FUNCTIONS.contains(&n.as_str()) && free(n) && !args.contains(n) && !ring.scalars.contains(n)).map(|n| (n.clone(), args.clone())).collect();
            }
            // 決めていないベクトルは、どのベクトルでも
            let vectors: Vec<String> = all.iter().filter(|n| n.starts_with("vec_") && free(n) && !ring.vectors.contains(n)).cloned().collect();
            let differentiates = !radial && targets.iter().any(|t| t.contains('\'') || t.contains(&format!("@diff({time}")) || t.contains(&format!("@diff( {time}")));
            if differentiates && !poisson {
                let mover = |n: &String| n.starts_with("vec_") || MOVERS.contains(&n.as_str()) && (time == "t" || !matches!(n.as_str(), "p" | "q" | "h" | "r"));
                loose = all.iter().filter(|n| mover(n) && free(n) && !ring.scalars.contains(n) && !ring.vectors.contains(n) && !ring.open.contains(n)).cloned().collect();
                // $x(t)=A\cos(\omega t+\varphi)$・$N(t)=\frac K{1+Ce^{-rt}}$ のように、時刻の式の中に書いた文字は定数
                let steady = |n: &String| !n.starts_with("vec_") && !COORDINATES.contains(&n.as_str()) && given.iter().any(|g| {
                    let own = names(&g.2);
                    own.contains(&time) && own.contains(n)
                });
                // ∫…dw の w は、時刻で動く量ではない
                loose.retain(|n| !steady(n) && !texts.iter().any(|t| t.contains(&format!("@int({},", written(n)))));
                ring.vectors.extend(loose.iter().filter(|n| n.starts_with("vec_")).cloned());
                ring.scalars.extend(loose.iter().filter(|n| !n.starts_with("vec_")).cloned());
            }
            ring.vectors.extend(vectors.into_iter().filter(|n| !loose.contains(n)));
        }
        Mode::Plane | Mode::Coordinates => {
            let axes = ring.axes.clone();
            let bound: Vec<String> = texts.iter().flat_map(|t| t.split("@int(").skip(1).filter_map(|p| p.split_once(',')).map(|p| unwritten(p.0.trim())).collect::<Vec<_>>()).collect();
            let inner = |v: &str| axes.iter().any(|a| a == v) || bound.iter().any(|b| b == v) || given.iter().any(|g| g.0 == v);
            // X(x)T(t) の X・T は、条件の行 X''=-λX では引数を書かない
            let written: Vec<&str> = targets.iter().map(String::as_str).chain(given.iter().map(|g| g.2.as_str())).collect();
            ring.open = called(&written, &inner).into_iter().filter(free).filter(|n| !ring.hidden.iter().any(|h| h.0 == *n)).collect();
        }
        Mode::Space => {
            let inner = |v: &str| COORDINATES.contains(&v) || given.iter().any(|g| g.0 == v);
            let held = |n: &String| texts.iter().any(|t| Scan::new(t).is_some_and(|s| s.uses(n).any(|k| s.tok(s.after_primes(k)) == Some(&Tok::LParen) && s.close(s.after_primes(k)) == Some(s.after_primes(k) + 2))));
            ring.open = called(&texts, &inner).into_iter().filter(|n| free(n) && !n.starts_with("vec_") && held(n)).collect();
            let turning = texts.iter().any(|t| t.contains("@div") || t.contains("@rot")) && !ask.flat;
            ring.vectors = all.iter().filter(|n| free(n) && !ring.open.contains(n) && (n.starts_with("vec_") || turning && FIELDS.contains(&n.as_str()))).cloned().collect();
            // ∮P dx+Q dy の P・Q と、∂P/∂y の P
            let mut slopes: Vec<String> = if ask.space && !ask.raw { all.iter().filter(|n| matches!(n.as_str(), "P" | "Q" | "R" | "L" | "M" | "N")).cloned().collect() } else { Vec::new() };
            slopes.extend(partials.iter().map(|p| p.0.clone()));
            // ∇U・Δη の U・η
            slopes.extend(all.iter().filter(|n| !matches!(n.as_str(), "a" | "b" | "c" | "k" | "n" | "m") && texts.iter().any(|t| ["@grad", "@lap"].iter().any(|w| t.contains(&format!("{w} ({})", n)) || t.contains(&format!("{w} ({})", written(n)))))).cloned());
            // ω×r・a·r の a・ω は、点によらないベクトル
            let (still, fields): (Vec<String>, Vec<String>) = ring.vectors.drain(..).partition(|n| (STILL.contains(&n.as_str()) || n.ends_with(|c: char| c.is_ascii_digit())) && !texts.iter().any(|t| ["@div", "@rot", "@lap", "@diff(t)"].iter().any(|w| t.contains(&format!("{w} {{{n}}}")) || t.contains(&format!("{w} ({{{n}}})")))));
            ring.vectors = fields;
            ring.still = still;
            ring.scalars = all.iter().filter(|n| free(n) && !ring.vectors.contains(n) && !ring.open.contains(n) && (SCALARS.contains(&n.as_str()) || slopes.contains(n))).cloned().collect();
        }
    }
    // 式だけで決まる行は、今までの図（解かどうか・恒等式かは、その注に書く）
    if conditions.is_empty() && !poisson && !ask.space && !ask.alone && ring.slots.is_empty() {
        let number = |t: &str| names(t).is_empty();
        let named = given.iter().any(|g| g.1.is_empty() && !matches!(g.0.as_str(), "y" | "z") && !FUNCTIONS.contains(&g.0.as_str()) && !number(&g.2));
        // Σ・∫ の文字は、定数でない
        let bound = |n: &String| texts.iter().any(|t| t.contains(&format!("@int({n},")) || t.contains(&format!("@int({},", written(n))));
        let constants = all.iter().any(|n| free(n) && !bound(n) && !ring.scalars.contains(n) && !ring.vectors.contains(n) && !matches!(n.as_str(), "x" | "y" | "z" | "t"));
        let own: Vec<String> = targets.iter().flat_map(|t| names(t)).collect();
        let bare_curve = given.iter().any(|g| own.contains(&g.0) && g.1.is_empty() && matches!(g.0.as_str(), "y" | "z")) && mode == Mode::Motion;
        let fields = mode == Mode::Space && !(ring.scalars.is_empty() && ring.vectors.is_empty());
        let marked = space(line) || line.contains(['\'', '∂']) || line.contains("@diff(") || line.contains("_(");
        let drawable = !own.iter().any(|n| free(n) && !matches!(n.as_str(), "x" | "y" | "z" | "t"));
        if bare_curve && marked && drawable || !constants && !fields && !named && ring.open.is_empty() && mode != Mode::Coordinates && marked && drawable {
            return None;
        }
    }
    // 式で決めた関数だけの等式は、ほかの段
    if ask.alone && !ask.space && !given.is_empty() && ring.scalars.is_empty() && ring.vectors.is_empty() && ring.open.is_empty() && ring.hidden.iter().all(|h| h.0.starts_with('#')) {
        return None;
    }
    // 正準方程式を並べた系の行 q'=∂H/∂p, p'=-∂H/∂q
    let set = |n: &String| given.iter().any(|g| g.0 == *n);
    if targets.len() > 1 && !poisson && mode == Mode::Motion && targets.iter().all(|t| sides(t).and_then(|c| derivative_of(&c.left)).is_some_and(|n| !set(&n))) {
        return None;
    }
    // 極座標の式 f(r,θ)=… の Δf
    if mode == Mode::Space && given.iter().any(|g| g.1.iter().any(|a| !COORDINATES.contains(&a.as_str())) && own_names(&targets).contains(&g.0) && g.1.len() > 1) {
        return None;
    }
    // 自分で決めた作用素 D(p)=p' は、ほかの段
    if given.iter().any(|g| !g.1.is_empty() && Scan::new(&g.2).is_some_and(|s| g.1.iter().any(|a| s.uses(a).any(|k| s.tok(k + 1) == Some(&Tok::Prime)) || g.2.contains(&format!(") {a}")) && g.2.contains("@diff(") && !COORDINATES.contains(&a.as_str())))) {
        return None;
    }
    // y=… のグラフの行の下の微分方程式は、今までの図と注
    let curve = given.iter().any(|g| g.1.is_empty() && matches!(g.0.as_str(), "y" | "z") && own_names(&targets).contains(&g.0));
    if curve && mode == Mode::Motion && conditions.iter().any(|c| !c.contains('\'') && names(c).iter().any(|n| COORDINATES.contains(&n.as_str()))) {
        return None;
    }

    if mode == Mode::Motion && all.iter().any(|n| n == "n" || n == "m") && texts.iter().any(|t| t.contains("n pi") || t.contains("m pi")) {
        for n in ["n", "m"].iter().filter(|n| texts.iter().any(|t| t.contains(&format!("{n} pi"))) && !sheet.params.contains_key(**n)) {
            assume.set(n, Props::INTEGER.closed());
            whole.push(n.to_string());
        }
    }

    // 読む
    let mut known: Vec<String> = given.iter().filter(|g| !g.1.is_empty()).map(|g| g.0.clone()).chain(ring.open.iter().cloned()).chain(ring.scalars.iter().cloned()).chain(ring.vectors.iter().cloned()).chain(ring.hidden.iter().map(|h| h.0.clone())).collect();
    known.push(POISSON.into());
    known.push("along".into());
    if given.iter().any(|g| g.0 == "y" && g.1.is_empty()) && targets.iter().any(|t| Scan::new(t).is_some_and(|s| s.uses("y").any(|k| s.tok(s.after_primes(k)) == Some(&Tok::LParen)))) {
        known.push("y".into());
    }
    // F=(x,y) の F(r(t))
    known.extend(given.iter().filter(|g| g.0.starts_with("vec_") && targets.iter().any(|t| Scan::new(t).is_some_and(|s| s.uses(&g.0).any(|k| s.tok(k + 1) == Some(&Tok::LParen) && matches!(s.tok(k + 2), Some(Tok::Var(v)) if v.starts_with("vec_")))))).map(|g| g.0.clone()));
    let parse = |t: &str| crate::parser::parse_with(t, &known).ok();
    for (n, args, body) in &given {
        ring.given.push(Given { name: n.clone(), args: args.clone(), body: parse(body)? });
    }
    if let Some((f, g, r, _)) = &bracket_row {
        ring.bracket = Some((f.clone(), g.clone(), parse(r)?));
    }
    for v in ring.still.clone() {
        let n = v.trim_start_matches("vec_").to_string();
        if !ring.given.iter().any(|g| g.name == n) && all.contains(&n) && !sheet.params.contains_key(&n) && n != "c" && n != "g" {
            ring.given.push(Given { name: n, args: Vec::new(), body: parse(&format!("@norm({{{v}}})"))? });
        }
    }
    // 条件
    let mut conditioned = 0;
    for c in &conditions {
        let c = sides(c)?;
        // X''=-λX（X は X(x) の形で使う関数）
        if mode == Mode::Plane {
            let own = names(&format!("{}={}", c.left, c.right));
            if let Some(f) = ring.open.iter().find(|f| own.contains(f) && !own.iter().any(|n| n != *f && ring.open.contains(n))).cloned() {
                ring.generic.replace(Some(f));
                let gap = (|| Some(sub(ring.scalar(&parse(&c.left)?)?, ring.scalar(&parse(&c.right)?)?)))();
                let done = gap.is_some_and(|g| ring.learn_outer(&g));
                ring.generic.replace(None);
                if done { conditioned += 1 } else { unread = true }
                continue;
            }
        }
        let learned = (|| {
            let gap = difference(ring.eval(&parse(&c.left)?)?, ring.eval(&parse(&c.right)?)?)?;
            Some(gap.iter().filter(|t| !t.is_zero()).map(|t| ring.learn(t)).collect::<Vec<_>>())
        })();
        match learned {
            Some(l) if !l.contains(&Learned::Unread) => conditioned += 1,
            _ => unread = true,
        }
    }
    if ring.contradictory.get() {
        return None;
    }
    if conditioned == 0 && !poisson && given.is_empty() && !ask.space && !ask.alone && !components && !(mode == Mode::Space && unread) {
        return None;
    }

    let constants = all.iter().any(|n| free(n) && !ring.scalars.contains(n) && !ring.vectors.contains(n) && !ring.open.contains(n));
    let composite = deep(&targets, &given, &ring);
    if mode == Mode::Motion && !ask.raw && !ask.alone && !constants && !composite && given.is_empty() && !poisson && !(ring.relates() && !ring.vectors.is_empty()) && !(ring.scalars.len() > 1 && higher(&targets, &ring)) {
        return None;
    }
    if ask.raw {
        let mut gaps = Vec::new();
        for t in &targets {
            let c = sides(t)?;
            gaps.extend(difference(ring.eval(&parse(&c.left)?)?, ring.eval(&parse(&c.right)?)?)?);
        }
        let gaps: Vec<Term> = gaps.iter().map(|g| ring.settle(g)).collect::<Option<_>>()?;
        return Some(Verdict { broken: None, unknown: None, note: String::new(), general: false, gaps });
    }

    // 主張
    let mut broken: Option<String> = None;
    let mut open = false;
    let mut seen: Vec<String> = Vec::new();
    let mut rooted = false;
    // 左 − 右 に、導関数が残らないか
    let mut valued = true;
    // 左 − 右 が、動く文字によらない定数か
    let mut settled = true;
    for t in &targets {
        let c = sides(t)?;
        let (l, r) = (ring.eval(&parse(&c.left)?)?, ring.eval(&parse(&c.right)?)?);
        for gap in difference(l, r)? {
            let gap = ring.gathered(&ring.settle(&gap)?)?;
            if ring.unsummed(&gap) {
                open = true;
                continue;
            }
            seen.extend(symbols(&gap));
            let guards: Vec<Term> = ring.divided.borrow().iter().map(|d| crate::exact::term::pow(d.clone(), Term::int(-1))).collect();
            let plain = crate::exact::commands::expand(&if whole.is_empty() { gap } else { crate::exact::assume::refine(&gap, &assume) });
            let mut found = if plain.is_zero() { Zero::Always(false) } else { vanish::decide(&plain, &assume, &guards, sheet.params) };
            // 根号の中の文字は、正の数のつもりで書く
            if matches!(found, Zero::Never(..)) && texts.iter().any(|t| t.contains("sqrt(")) {
                let mut positive = assume.clone();
                for n in symbols(&plain).iter().filter(|n| ring.jet_of(n).is_none() && ring.outer_of(n).is_none() && !ring.axes.contains(n)) {
                    positive.set(n, Props::POSITIVE.closed());
                }
                let t = crate::exact::assume::refine(&plain, &positive);
                if matches!(vanish::decide(&t, &positive, &guards, sheet.params), Zero::Always(_)) {
                    rooted = true;
                    found = Zero::Always(false);
                }
            }
            valued &= symbols(&ring.turned(&plain).unwrap_or_else(|| plain.clone())).iter().filter_map(|s| ring.jet_of(s)).all(|j| j.order.iter().all(|o| *o == 0));
            settled &= !matches!(found, Zero::Never(..)) || symbols(&plain).iter().filter(|s| ring.jet_of(s).is_some()).all(|s| ring.partial(&plain, s).is_some_and(|d| vanish::vanishes(&d)));
            match found {
                Zero::Always(_) => {}
                Zero::Never(p, d) => {
                    let (p, d) = if conditioned > 0 { crate::case_check::within(&conditions, p, d, &plain, &|n| shown(&ring, n)) } else { (p, d) };
                    broken.get_or_insert_with(|| {
                        let at = p.iter().map(|(n, v)| format!("{} = {}", shown(&ring, n), crate::exact::plain::text(v).unwrap_or_else(|| "…".into()))).collect::<Vec<_>>().join("、");
                        format!("{}左 − 右 = {}", if at.is_empty() { String::new() } else { format!("{at} のとき ") }, crate::critical::num_text(d))
                    });
                }
                Zero::Unknown => open = true,
            }
        }
    }
    let count = if conditioned > 0 { format!("上の {conditioned} 行を条件にしました") } else { "上の行の式を入れました".to_string() };
    let what = match mode {
        Mode::Motion if poisson => "。波括弧はポアソン括弧と読みました".to_string(),
        Mode::Motion => format!("。{} は {time} の関数です", ring.scalars.iter().chain(&ring.vectors).map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・")),
        _ => String::new(),
    };
    let what = if what.starts_with("。 は") { String::new() } else { what };
    let what = if place { "。r は位置ベクトル (x, y, z)、r はその長さと読みました".to_string() } else { what };
    let what = if whole.is_empty() { what } else { format!("{what}。{} は整数と読みました", whole.join("・")) };
    let what = if rooted { format!("{what}。根号の中の文字は、正の数と読みました") } else { what };
    let told = if reached.is_empty() { what.trim_start_matches('。').to_string() } else { format!("{count}{what}") };
    crate::derivatives::remember(given.iter().map(|g| g.0.clone()).collect());
    // 動き方の分からない文字の導関数で、左右が違う
    let unsettled: Vec<&String> = loose.iter().filter(|n| seen.iter().any(|s| ring.jet_of(s).is_some_and(|j| j.name == **n && j.order.iter().any(|o| *o > 0)))).collect();
    if broken.is_some() && !unsettled.is_empty() && time == "t" {
        let missing: Vec<String> = unsettled.iter().map(|n| crate::expand::screen_name(n)).collect();
        return composite.then(|| Verdict { broken: None, unknown: Some(format!("真か偽か、この一覧では決められません（{} が {time} でどう変わるかを決める行がありません）", missing.join("・"))), note: String::new(), general: false, gaps: Vec::new() });
    }
    // y(0)=0 のような、定数への条件
    let plain_number = targets.iter().any(|t| sides(t).is_some_and(|c| [&c.left, &c.right].iter().any(|t| !names(t).iter().any(|n| !n.is_empty()))));
    let only_constants = !seen.is_empty() && seen.iter().all(|n| ring.jet_of(n).is_none() && ring.outer_of(n).is_none() && !ring.axes.contains(n));
    // |r|=R の下の r·r'=R: 左 − 右 が定数だけなら、r の選び方によらない
    let constant_gap = settled && mode == Mode::Motion && !ring.vectors.is_empty();
    if broken.is_some() && plain_number && (!poisson && only_constants && !line.contains('\'') && !line.contains("@diff(") || poisson && !ring.hidden.is_empty()) {
        let mut on: Vec<String> = if poisson { ring.hidden.iter().map(|h| letter_name(&h.0)).collect() } else { seen.iter().map(|n| letter_name(n)).collect() };
        on.sort();
        on.dedup();
        return Some(Verdict { broken: None, unknown: Some(format!("{} への条件です。どの値でも成り立つ等式ではなく、この等式を満たすものだけで成り立ちます", on.join("・"))), note: told, general: false, gaps: Vec::new() });
    }
    match &broken {
        None if open => return None,
        // f'=kf の下の f''=kf、∇·F=f の下の ∇·(gF)=∇g·F: 決めた量が無く、左 − 右 に関数の値だけが残る行は、それが 0 になる関数への条件
        Some(_) if given.is_empty() && !conditions.is_empty() && !ask.space && !poisson && before.is_empty() && !ring.relates() && (mode == Mode::Motion && !composite || mode == Mode::Space && valued) => return None,
        Some(_) if mode == Mode::Space && before.is_empty() && !ask.space && !poisson && law(&targets, &given, &conditions, &ring, &parse, unread) => {
            // ∇ の無い u_y=-v_x は、ほかの段も読む
            return (claims.iter().any(|c| space(c)) && (given.is_empty() || given.iter().any(|g| own_names(&targets).contains(&g.0)))).then(|| Verdict { broken: None, unknown: Some("真か偽か、この一覧では決められません（上の行からは出ない、場を決める方程式です。下の行の計算では、条件として使います）".into()), note: String::new(), general: false, gaps: Vec::new() });
        }
        // 場の条件は、満たす場を実際に作って確かめる
        Some(_) if mode == Mode::Space && !conditions.is_empty() && (unread || !ring.evolves() || ring.tangled()) => {
            let plain = ring.blank();
            let gaps = |ts: &[String]| -> Option<Vec<Term>> {
                let mut out = Vec::new();
                for t in ts {
                    let c = sides(t)?;
                    out.extend(difference(plain.eval(&parse(&c.left)?)?, plain.eval(&parse(&c.right)?)?)?);
                }
                Some(out)
            };
            let (laws, own) = (gaps(&conditions)?, gaps(&targets)?);
            broken = Some(super::polynomial_fields::counterexample(&plain, &laws, &own, sheet.params)?);
        }
        // 一覧に無い u の ∂u/∂x=f'(x)
        Some(_) if mode == Mode::Motion && !poisson && targets.iter().any(|t| sides(t).is_some_and(|c| [(&c.left, &c.right), (&c.right, &c.left)].iter().any(|(a, b)| derivative_of(a).is_some_and(|n| ring.scalars.contains(&n) && !names(b).contains(&n) && ring.solved_order(&n).is_none() && !given.iter().any(|g| names(&g.2).contains(&n)) && !conditions.iter().any(|c| names(c).contains(&n)))))) => return None,
        // (y^2)'=2xy' は、y を決める微分方程式
        Some(_) if ask.alone && !ask.space && (targets.iter().any(|t| solved_for(t)) || mode == Mode::Motion && !radial && !constants && ring.scalars.len() == 1 && ring.vectors.is_empty() && ring.open.is_empty()) => return None,
        Some(_) if unread || ring.tangled() && !(ring.relates() && constant_gap) => return None,
        // 行に無い文字 λ のある ∇f=λ∇g は、λ と点を求める方程式
        Some(_) if !ask.space && !poisson && stray(&targets, &given, &conditions, &ring, sheet) => return None,
        Some(_) if !composite && !poisson && !ask.space && !(ask.alone && targets.iter().all(|t| sides(t).is_some_and(|c| swapped_partials(&c.left, &c.right)))) && !higher(&targets, &ring) && !(ring.relates() && constant_gap) && !(mode == Mode::Space && !conditions.is_empty() && (!plain_number || chained(&targets) > chained(&conditions))) => return None,
        _ => {}
    }
    Some(Verdict { broken, unknown: None, note: told, general: true, gaps: Vec::new() })
}

/// 微分するのが文字 1 つの場だけで、∇ の重なりも、微分どうしの積も無いか
fn plain_rows(e: &Expr) -> bool {
    fn marked(e: &Expr) -> bool {
        match e {
            Expr::Binder { op, .. } => op == "diff",
            Expr::Op { op, .. } => matches!(op.as_str(), "grad" | "div" | "rot" | "curl" | "lap"),
            Expr::Apply { name, .. } => name == "along",
            Expr::Neg(a) => marked(a),
            Expr::Bin(_, a, b) => marked(a) || marked(b),
            _ => false,
        }
    }
    let one = |a: &Expr| match a {
        Expr::Var(_) => true,
        Expr::Apply { args, .. } => args.iter().all(|x| matches!(x, Expr::Var(_))),
        // ∇(∇·F)・∇×(∇×u) は、方程式でなく公式の主張
        Expr::Binder { op, .. } => op == "diff" && plain_rows(a),
        _ => false,
    };
    match e {
        Expr::Neg(a) => plain_rows(a),
        Expr::Bin(op, a, b) => plain_rows(a) && plain_rows(b) && (matches!(op, BinOp::Add | BinOp::Sub) || !marked(a) || !marked(b)),
        Expr::Binder { op, body, .. } if op == "diff" => one(body),
        Expr::Op { op, args } if matches!(op.as_str(), "grad" | "div" | "rot" | "curl" | "lap") => args.iter().all(one),
        Expr::Apply { name, args, .. } if name == "along" => args.last().is_some_and(one),
        _ => true,
    }
}

/// 上の行から出る主張でなく、場を決める方程式そのものの行か: マクスウェルの 3 つ目の式、コーシー・リーマンの 2 つ目の式、$\mathbf E=-\nabla\phi$ の下の $\nabla\cdot\mathbf E=\frac\rho{\varepsilon_0}$。
/// 上の行の条件をこの行の計算に使わないか、上の行に無い場を決めている。前の式から出ないのは当たり前なので、偽とは言わない
fn law(targets: &[String], given: &[(String, Vec<String>, String)], conditions: &[String], ring: &Ring, parse: &dyn Fn(&str) -> Option<Expr>, unread: bool) -> bool {
    let sides: Vec<Expr> = targets.iter().filter_map(|t| sides(t)).flat_map(|c| [c.left, c.right]).filter_map(|t| parse(&t)).collect();
    if sides.len() != 2 * targets.len() || !sides.iter().all(plain_rows) {
        return false;
    }
    if given.is_empty() {
        let plain = ring.blank();
        return !conditions.is_empty() && !unread && sides.iter().all(|e| plain.eval(e).is_some_and(|v| !ring.rewrites(&plain, &v)));
    }
    let known: Vec<String> = given.iter().flat_map(|g| names(&g.2).into_iter().chain([g.0.clone()])).chain(conditions.iter().flat_map(|c| names(c))).collect();
    if !own_names(targets).iter().any(|n| known.contains(n)) {
        return true;
    }
    own_names(targets).iter().any(|n| !known.contains(n) && (ring.scalars.contains(n) || ring.vectors.contains(n)))
}

/// 導関数 1 つだけの辺 $u_x$・$x'$・$\dot{\mathbf u}$ の、関数の名前
fn derivative_of(side: &str) -> Option<String> {
    let s = Scan::new(bare(side.trim()))?;
    let mut k = 0;
    while matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") {
        k = s.close(k + 1)? + 1;
    }
    // ((d x)/(dt)) は @diff(t) (x) になっている
    let wrapped = k > 0 && s.tok(k) == Some(&Tok::LParen) && s.close(k) == Some(k + 2) && s.len_tokens() == k + 3;
    let Some(Tok::Var(n)) = s.tok(if wrapped { k + 1 } else { k }) else { return None };
    if wrapped {
        return Some(n.clone());
    }
    let end = s.after_primes(k);
    ((k > 0 || end > k + 1) && (end == s.len_tokens() || s.close(end) == Some(s.len_tokens() - 1))).then(|| n.clone())
}

/// 片側が、もう片側に無い関数の導関数 1 つだけの等式か（$u_x=f'(x)$ は u を求める方程式）
fn solved_for(t: &str) -> bool {
    sides(t).is_some_and(|c| [(&c.left, &c.right), (&c.right, &c.left)].iter().any(|(a, b)| derivative_of(a).is_some_and(|n| !names(b).contains(&n))))
}

/// 続けて偏微分した回数のいちばん大きいもの
fn chained(rows: &[String]) -> usize {
    rows.iter().map(|t| {
        let Some(s) = Scan::new(t) else { return 0 };
        let (mut most, mut now, mut k) = (0, 0, 0);
        while k < s.len_tokens() {
            match (s.tok(k), s.close(k + 1)) {
                (Some(Tok::Op(o)), Some(c)) if o == "diff" => {
                    now += 1;
                    most = most.max(now);
                    k = c + 1;
                }
                _ => {
                    now = 0;
                    k += 1;
                }
            }
        }
        most
    }).max().unwrap_or(0)
}

fn own_names(targets: &[String]) -> Vec<String> {
    targets.iter().flat_map(|t| names(t)).collect()
}

/// 条件の行より高い階の導関数についての主張か（$x'=y,\ y'=-x$ の下の $x''=x$）
fn higher(targets: &[String], ring: &Ring) -> bool {
    targets.iter().any(|t| Scan::new(t).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(n)) if ring.solved_order(n).is_some_and(|o| s.after_primes(k) - k - 1 > usize::from(o))))))
}

/// 偏微分の書き方 $u_{xx}$・$\frac{\partial P}{\partial y}$ の、関数の名前と微分する文字
fn partial_names(t: &str) -> Vec<(String, Vec<String>)> {
    let Some(s) = Scan::new(t) else { return Vec::new() };
    let letter = |v: &str| matches!(v, "x" | "y" | "z" | "t" | "r" | "theta" | "phi" | "rho" | "s");
    let mut out = Vec::new();
    for k in 0..s.len_tokens() {
        match s.tok(k) {
            Some(Tok::Var(n)) if s.tok(k + 1) == Some(&Tok::Sub) && !letter(n) => {
                let Some(c) = s.close(k + 2) else { continue };
                let by: Vec<String> = (k + 3..c).filter_map(|j| if let Some(Tok::Var(v)) = s.tok(j) { Some(v) } else { None }).flat_map(|v| if letter(v) { vec![v.clone()] } else { v.chars().map(String::from).collect() }).collect();
                if c > k + 3 && !by.is_empty() && by.iter().all(|b| letter(b)) && (k + 3..c).all(|j| matches!(s.tok(j), Some(Tok::Var(_)))) {
                    out.push((n.clone(), by));
                }
            }
            Some(Tok::Var(n)) if n.split_once('_').is_some_and(|(h, b)| h.chars().count() == 1 && (b == "theta" || b == "phi" || b == "rho")) => {
                let (h, b) = n.split_once('_').unwrap_or_default();
                out.push((h.into(), vec![b.into()]));
            }
            Some(Tok::Op(o)) if o == "diff" => {
                let (Some(Tok::Var(v)), Some(c)) = (s.tok(k + 2), s.close(k + 1)) else { continue };
                if let Some(Tok::Var(n)) = s.tok(c + 1).filter(|_| letter(v)) {
                    if s.tok(c + 2) != Some(&Tok::LParen) && !letter(n) && !n.starts_with("vec_") {
                        out.push((n.clone(), vec![v.clone()]));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// 主張だけにある、値の決まっていない文字があるか
fn stray(targets: &[String], given: &[(String, Vec<String>, String)], conditions: &[String], ring: &Ring, sheet: &Sheet) -> bool {
    let known: Vec<String> = given.iter().flat_map(|g| names(&g.2).into_iter().chain([g.0.clone()]).chain(g.1.clone())).chain(conditions.iter().flat_map(|c| names(c))).collect();
    let known: Vec<String> = known.into_iter().chain(ring.given.iter().map(|g| g.name.clone())).collect();
    let fields = |n: &String| ring.scalars.contains(n) || ring.vectors.contains(n) || ring.open.contains(n) || ring.still.contains(n) || ring.hidden.iter().any(|h| h.0 == *n);
    // 場・関数だけの公式の指数 n は、どの数でも
    let only = given.is_empty() && conditions.is_empty();
    let both = |n: &String| targets.iter().all(|t| !names(t).contains(n) || sides(t).is_some_and(|c| names(&c.left).contains(n) && names(&c.right).contains(n)));
    !only && own_names(targets).iter().any(|n| !both(n) && !known.contains(n) && !fields(n) && !ring.axes.contains(n) && !sheet.params.contains_key(n) && !n.starts_with("slot") && !n.starts_with("sub") && *n != "along" && !matches!(n.as_str(), "x" | "y" | "z" | "t" | "r" | "hbar" | POWER))
}

/// 求める方程式でなく、決めた量か式の微分についての主張か
fn deep(targets: &[String], given: &[(String, Vec<String>, String)], ring: &Ring) -> bool {
    // 動き方を決める行の無い関数 y の y'+P(x)y=Q(x) は、y を求める方程式
    let sought = targets.iter().any(|t| Scan::new(t).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(n)) if (ring.scalars.contains(n) || ring.vectors.contains(n) && !ring.relates()) && ring.solved_order(n).is_none() && !given.iter().any(|g| names(&g.2).contains(n)) && s.tok(k + 1) == Some(&Tok::Prime)))));
    let of_given = |t: &str| Scan::new(t).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(n)) if given.iter().any(|g| g.0 == *n) && (s.tok(k + 1) == Some(&Tok::Prime) || k > 0 && s.tok(k - 1) == Some(&Tok::RParen) && t.contains("@diff(")))));
    // 動き方を決める行の無い u の du/dt=Bu
    if targets.iter().any(|t| sides(t).is_some_and(|c| [&c.left, &c.right].iter().filter_map(|s| derivative_of(s)).any(|n| ring.vectors.contains(&n) && !ring.relates() && ring.solved_order(&n).is_none() && !given.iter().any(|g| g.0 == n || names(&g.2).contains(&n))))) {
        return false;
    }
    // q'=p と並べた p'=-q（系の行）
    let system = sought && targets.len() > 1 && targets.iter().all(|t| sides(t).is_some_and(|c| Scan::new(&c.left).is_some_and(|s| matches!(s.tok(0), Some(Tok::Var(_))) && s.tok(1) == Some(&Tok::Prime) && s.after_primes(0) == s.len_tokens())));
    if system {
        return false;
    }
    targets.iter().any(|t| {
        let Some(s) = Scan::new(t) else { return false };
        if sought && !of_given(t) && !s.names().iter().any(|n| n.starts_with("slot")) && !t.contains("@diff(") {
            return false;
        }
        t.contains("@diff(") && (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && s.close(k + 1).is_some_and(|e| s.tok(e + 1) == Some(&Tok::LParen)))
            || s.names().iter().any(|n| given.iter().any(|g| g.0 == *n))
            || t.contains("@diff(") && s.names().iter().any(|n| n.starts_with("slot"))
    })
}

fn difference(l: Val, r: Val) -> Option<Vec<Term>> {
    Some(match (l, r) {
        (Val::S(a), Val::S(b)) => vec![sub(a, b)],
        (Val::V(a), Val::V(b)) => (0..3).map(|k| sub(a[k].clone(), b[k].clone())).collect(),
        (Val::V(v), Val::S(t)) | (Val::S(t), Val::V(v)) if t.is_zero() => v.to_vec(),
        _ => return None,
    })
}

/// 文字の、画面に書く名前
fn shown(ring: &Ring, n: &str) -> String {
    let name = typed_name(&symbol_name(ring, n));
    // T_a・p_x
    if n.contains(SUB) && ring.jet_of(n).is_none() && ring.outer_of(n).is_none() { name.replace(SUB, "_") } else { name }
}

/// 計算の間だけの名前を、書いた文字に戻す
fn typed_name(t: &str) -> String {
    t.replace(WAVE, "ψ").replace(FIELD_PHI, "φ").replace(POWER, "n").replace(INDEX, "")
}

/// 添字を 1 つの名前にした文字 T_a も、書いた形で
fn letter_name(n: &str) -> String {
    if n.contains(SUB) { face(n).replace(SUB, "_") } else { face(n) }
}

/// 反例に書く文字
pub(super) fn face(n: &str) -> String {
    typed_name(&crate::expand::screen_name(n))
}

fn symbol_name(ring: &Ring, n: &str) -> String {
    let marks = |k: u8| "′".repeat(usize::from(k));
    if let Some(j) = ring.jet_of(n) {
        let part = if ring.vectors.contains(&j.name) { ["₁", "₂", "₃"][j.part] } else { "" };
        let name = crate::expand::screen_name(&j.name);
        if let [k] = j.order.as_slice() {
            return format!("{name}{part}{}", marks(*k));
        }
        let by: String = ring.axes.iter().zip(&j.order).flat_map(|(a, k)| std::iter::repeat_n(crate::expand::screen_name(a), usize::from(*k))).collect();
        return if by.is_empty() { format!("{name}{part}") } else { format!("∂{by}{name}{part}") };
    }
    if let Some(o) = ring.outer_of(n) {
        let args = o.args.iter().map(|a| {
            let mut a = a.clone();
            for s in symbols(&a) {
                a = crate::exact::diff::subst(&a, &s, &Term::Sym(shown(ring, &s)));
            }
            crate::exact::plain::text(&a).unwrap_or_else(|| "…".into())
        }).collect::<Vec<_>>().join(", ");
        let name = crate::expand::screen_name(&o.name);
        return match o.order.as_slice() {
            [k] => format!("{name}{}({args})", marks(*k)),
            all if all.iter().all(|k| *k == 0) => name,
            all => format!("∂{}{name}", all.iter().enumerate().flat_map(|(i, k)| std::iter::repeat_n((i + 1).to_string(), usize::from(*k))).collect::<String>()),
        };
    }
    crate::expand::screen_name(n)
}
