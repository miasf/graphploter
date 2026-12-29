//! 添字の書き方のうち、番号の文字でないもの
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | 番号の $i'$: `{rho}_(ii')=@sum(j,1,2) …_(i'j)` | 行で使っていない 1 文字 `p` に付け替える |
//! | $\sigma_n=n^{\mathsf T}\sigma n$（n はほかの行で決めたベクトル） | 1 つの名前 `{sigma_n}` |
//! | $\sigma_x$・$\tau_{xy}$（`latex.ts` が 1 つの名前 `{tau_xy}` にする）で、関数 $\sigma(x,y)$ の行があるとき | 偏微分 `{sigma}_(x)` |

use std::collections::BTreeSet;

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use super::strain;

/// 付け替えに使う文字（座標・媒介変数・定数と、番号によく使う文字のほか）
const FRESH: &str = "pqrsabcdghlmk";

/// 番号のプライムを、行で使っていない文字に
pub(super) fn primes(line: &str, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    if !line.contains('\'') || !line.contains("_(") {
        return None;
    }
    let cs: Vec<char> = line.chars().collect();
    // 添字の括弧の中の、文字とプライム
    let mut found: Vec<(char, usize)> = Vec::new();
    let mut k = 0;
    while k + 1 < cs.len() {
        if cs[k] == '_' && cs[k + 1] == '(' {
            let end = crate::views::matching(&cs, k + 1)?;
            for at in k + 2..end {
                let count = cs[at + 1..end].iter().take_while(|c| **c == '\'').count();
                if cs[at].is_ascii_alphabetic() && count > 0 && cs.get(at + 1 + count) != Some(&'(') && !found.contains(&(cs[at], count)) {
                    found.push((cs[at], count));
                }
            }
            k = end;
        }
        k += 1;
    }
    if found.is_empty() {
        return None;
    }
    let mut used: BTreeSet<char> = cs.iter().copied().collect();
    // 長いプライムから（i'' を i' と取り違えない）
    found.sort_by(|a, b| b.1.cmp(&a.1));
    let mut out = line.to_string();
    for (c, count) in found {
        let new = FRESH.chars().find(|n| !used.contains(n) && !taken(&n.to_string()))?;
        used.insert(new);
        out = out.replace(&format!("{c}{}", "'".repeat(count)), &new.to_string());
    }
    Some(out)
}

/// 1 つの名前にする添字つきの文字: `{sigma}_(n)` とその名前 `{sigma_n}`
pub(super) struct Alias {
    pub from: String,
    pub to: String,
    /// もとの文字（`sigma`）
    pub base: String,
}

/// 座標の添字つきの名前 `{sigma_x}` を、関数 `sigma(…)=…` の行がある文字だけ、偏微分 `{sigma}_(x)` に戻す
pub(super) fn derivatives(line: &str, function: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut out = line.to_string();
    for name in ["sigma", "tau", "varepsilon", "epsilon", "gamma"] {
        let head = format!("{{{name}_");
        if !out.contains(&head) || !function(name) {
            continue;
        }
        let mut parts = out.split(&head);
        let mut text = parts.next()?.to_string();
        for p in parts {
            match p.split_once('}').filter(|(sub, _)| !sub.is_empty() && sub.chars().all(|c| matches!(c, 'x' | 'y' | 'z'))) {
                Some((sub, rest)) => text += &format!("{{{name}}}_({sub}){rest}"),
                None => text += &format!("{head}{p}"),
            }
        }
        out = text;
    }
    (out != line).then_some(out)
}

/// 式の一覧から、1 つの名前と読む添字つきの文字を探す
pub(super) fn aliases(lines: &[&str], params: &Params) -> Vec<Alias> {
    let mut out: Vec<Alias> = Vec::new();
    for l in lines.iter().map(|l| l.trim()) {
        let Some((head, _)) = l.split_once('=') else { continue };
        let Some((base, sub)) = head.trim_end().strip_suffix(')').and_then(|h| h.split_once("_(")) else { continue };
        let greek = base.starts_with('{') && base.ends_with('}');
        let name = base.trim_start_matches('{').trim_end_matches('}');
        if name.is_empty() || !name.chars().all(char::is_alphabetic) || !(greek || name.chars().count() == 1) || params.contains_key(name) || out.iter().any(|a| a.from == head.trim_end()) {
            continue;
        }
        // σ_n・σ_{nn}・τ_{nm}
        let letters: Vec<String> = sub.chars().map(String::from).collect();
        let few = (1..=2).contains(&letters.len()) && sub.chars().all(|c| c.is_ascii_alphabetic());
        let vector = few && letters.iter().all(|v| !params.contains_key(v) && lines.iter().any(|o| tuple(o, v)));
        if vector {
            out.push(Alias { from: head.trim_end().into(), to: format!(" {{{name}_{sub}}} "), base: name.into() });
        }
    }
    out
}

/// 行が、名前 `name` そのものか、その関数を決める行か
fn decides(line: &str, name: &str) -> bool {
    let Some(s) = Scan::new(line.trim()) else { return false };
    let end = if s.tok(1) == Some(&Tok::LParen) { s.close(1).map(|e| e + 1) } else { Some(1) };
    matches!(s.tok(0), Some(Tok::Var(v)) if v == name) && end.is_some_and(|e| s.tok(e) == Some(&Tok::Rel(Rel::Eq)))
}

/// 行が、名前 `name` を組 `n=(a,b)`・`n=1/√2 (1,1)` で決める行か
pub(super) fn tuple(line: &str, name: &str) -> bool {
    let Some(s) = Scan::new(line.trim()) else { return false };
    let Some(last) = s.len_tokens().checked_sub(1) else { return false };
    decides(line, name)
        && s.tok(1) == Some(&Tok::Rel(Rel::Eq))
        && (2..last).any(|k| s.tok(k) == Some(&Tok::LParen) && s.around(k).is_empty() && s.arguments(k, s.close(k).unwrap_or(k)).len() > 1 && !matches!(s.tok(k - 1), Some(Tok::Var(_) | Tok::Func(_))))
}

/// 行の中の添字つきの文字を、1 つの名前に
pub(super) fn named(line: &str, all: &[Alias]) -> Option<String> {
    let mut out = line.to_string();
    for a in all {
        out = out.replace(&a.from, &a.to);
    }
    (out != line).then(|| out.trim().to_string())
}

/// 字句 `e112`（$e_{112}$）の番号。2 つだけなら、同じ番号のもの（$e_{12}$ は、外積などの元の名前にも使う）
fn unit_digits(t: Option<&Tok>) -> Option<&str> {
    let Some(Tok::Var(v)) = t else { return None };
    let d = v.strip_prefix('e').filter(|d| d.len() > 1 && d.bytes().all(|b| (b'1'..=b'9').contains(&b)))?;
    Some(d)
}

/// 行が、`e_…` を自分で決めるか、外積・幾何積の元として使うか
pub(super) fn owns_units(line: &str) -> bool {
    if !line.contains('e') {
        return false;
    }
    let Some(s) = Scan::new(line.trim()) else { return false };
    let head = matches!(s.tok(0), Some(Tok::Var(v)) if v.strip_prefix('e').is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()))) && (0..s.len_tokens()).any(|k| s.around(k).is_empty() && matches!(s.tok(k), Some(Tok::Rel(Rel::Eq))));
    head || line.contains('∧') || line.contains('∗')
}

/// 番号を並べた $e_{112}$ を、単位ベクトルの積 $e_1\otimes e_1\otimes e_2$ に。番号の数がそろわない行・番号 3 つ以上か同じ番号の並び
/// $e_{11}$ が無い行は変えない
pub(super) fn units(line: &str) -> Option<String> {
    if !line.contains("e_1") && !line.contains("e_2") && !line.contains("e_3") {
        return None;
    }
    let s = Scan::new(line)?;
    let found: Vec<(usize, &str)> = (0..s.len_tokens()).filter_map(|k| Some((k, unit_digits(s.tok(k))?))).collect();
    let n = found.first()?.1.len();
    let sure = n > 2 || found.iter().any(|f| f.1.as_bytes()[0] == f.1.as_bytes()[1]);
    if !sure || found.iter().any(|f| f.1.len() != n) {
        return None;
    }
    let mut out = String::new();
    let mut at = 0;
    for (k, d) in found {
        out += &s.chars(at, s.start(k));
        out += &format!("({})", d.chars().map(|c| format!("e_{c}")).collect::<Vec<_>>().join("⊗"));
        at = s.end(k);
    }
    Some(out + &s.chars(at, s.len()))
}

/// 番号の組を区切った添字 `_(jk,j'k')` の区切りを外す（どの組も、同じ数の文字が 2 つ以上のときだけ。$u_{i,j}$・$g_{ij,k}$ は変えない）
pub(super) fn joined(line: &str) -> Option<String> {
    if !line.contains("_(") {
        return None;
    }
    let mut out = String::new();
    let mut rest = line;
    let mut hit = false;
    while let Some(at) = rest.find("_(") {
        let end = at + rest[at..].find(')')?;
        let inner = &rest[at + 2..end];
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        let size = |t: &str| t.chars().all(|c| c.is_ascii_alphabetic() || c == '\'').then(|| t.chars().filter(|c| *c != '\'').count());
        // 演算の印 ∘_(max,min) ではなく、名前の番号
        let named = rest[..at].ends_with(|c: char| c.is_alphabetic() || c == '}') && !parts.iter().any(|p| matches!(*p, "max" | "min" | "inf" | "sup"));
        let n = size(parts[0]).filter(|_| named).unwrap_or(0);
        if parts.len() > 1 && n > 1 && parts.iter().all(|p| size(p) == Some(n)) {
            out += &rest[..at + 2];
            out += &parts.concat();
            hit = true;
        } else {
            out += &rest[..end];
        }
        rest = &rest[end..];
    }
    hit.then(|| out + rest)
}

/// `{softmax} (1,2,3)` の数の並びを、1 つの組 `{softmax} ((1,2,3))` に（$p=\operatorname{softmax}(1,2,3)$ の $p_2$ が、組の成分になる）
pub(super) fn gathered(line: &str) -> Option<String> {
    let s = Scan::new(line).filter(|_| line.contains("{softmax}"))?;
    let mut out = String::new();
    let mut at = 0;
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Var(v)) if v == "softmax") || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let e = s.close(k + 1)?;
        if s.arguments(k + 1, e).len() > 1 {
            out += &s.chars(at, s.start(k + 1));
            out += &format!("({})", s.chars(s.start(k + 1), s.end(e)));
            at = s.end(e);
        }
    }
    (at > 0).then(|| out + &s.chars(at, s.len()))
}

/// 番号の付いた単位ベクトルの和 $\sum_{i=1}^3c_i\,e_i\otimes e_i$ を、項を並べた和に（端が数のときだけ）
pub(super) fn unrolled(line: &str) -> Option<String> {
    if !line.contains('⊗') || !line.contains("e_(") {
        return None;
    }
    let mut text = line.to_string();
    let mut hit = false;
    while let Some((from, to, new)) = first_sum(&text) {
        text = format!("{}{new}{}", &text[..from], &text[to..]);
        hit = true;
    }
    hit.then_some(text)
}

/// いちばん左の Σ の、始まりと終わり・項を並べた文
fn first_sum(text: &str) -> Option<(usize, usize, String)> {
    let from = text.find("@sum(")?;
    let open = from + "@sum(".len();
    let close = open + text[open..].find(')')?;
    let [v, lo, hi] = text[open..close].split(',').map(str::trim).collect::<Vec<_>>().try_into().ok()?;
    let (lo, hi) = (lo.parse::<usize>().ok()?, hi.parse::<usize>().ok()?);
    if v.chars().count() != 1 || lo == 0 || hi > 9 || lo > hi {
        return None;
    }
    let mut depth = 0i32;
    let mut started = false;
    let mut end = text.len();
    for (k, c) in text[close + 1..].char_indices() {
        match c {
            '(' | '[' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '⦄' => depth -= 1,
            _ => {}
        }
        if depth < 0 || depth == 0 && started && matches!(c, '+' | '-' | ',' | '=') {
            end = close + 1 + k;
            break;
        }
        started |= !c.is_whitespace();
    }
    let body = &text[close + 1..end];
    if !body.contains(&format!("e_({v})")) {
        return None;
    }
    let terms = (lo..=hi).map(|k| crate::textbook::entries::placed(&body.replace(&format!("e_({v})"), &format!("{{unit{k}}}")).replace("e_(", "{unitvec}_("), &[(v, k.to_string())])).collect::<Option<Vec<_>>>()?;
    let mut all = terms.iter().map(|t| format!("({})", t.trim())).collect::<Vec<_>>().join("+");
    for k in lo..=hi {
        all = all.replace(&format!("{{unit{k}}}"), &format!("e_{k}"));
    }
    all = all.replace("{unitvec}_(", "e_(");
    Some((from, end, format!("({all})")))
}

/// 成分の共役 $\phi_{jk}^*$・$\phi^*_{jk}$ を `conj({phi}_(jk))` に
///
/// 番号 1 つの $v_i^*$ は、v が組（`vector`）のときだけ。行列の列 $K_k^*$ は、行列の共役転置のまま
pub(super) fn conjugates(line: &str, vector: &dyn Fn(&str) -> bool) -> Option<String> {
    const STAR: &str = "^(∗)";
    if !line.contains(STAR) || !line.contains("_(") {
        return None;
    }
    let s = Scan::new(line)?;
    let star = |k: usize| s.tok(k) == Some(&Tok::Caret) && s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1) == Some(k + 3) && s.chars(s.start(k + 2), s.end(k + 2)).trim() == "∗";
    let index = |k: usize| if s.tok(k) == Some(&Tok::Sub) && s.tok(k + 1) == Some(&Tok::LParen) { s.close(k + 1) } else { None };
    let mut out = String::new();
    let mut at = 0;
    for k in 0..s.len_tokens() {
        if s.start(k) < at || strain::letter(s.tok(k)).is_none() {
            continue;
        }
        let name = s.chars(s.start(k), s.end(k));
        let entry = |from: usize, e: usize| crate::textbook::entries::plain_indices(&s, from + 2, e).is_some_and(|v| v.len() > 1 || strain::letter(s.tok(k)).is_some_and(|n| vector(&n)));
        let (sub, end) = match index(k + 1) {
            Some(e) if star(e + 1) && entry(k + 1, e) => (s.chars(s.start(k + 1), s.end(e)), e + 4),
            None if star(k + 1) => match index(k + 5) {
                Some(e) if entry(k + 5, e) => (s.chars(s.start(k + 5), s.end(e)), e),
                _ => continue,
            },
            _ => continue,
        };
        out += &s.chars(at, s.start(k));
        out += &format!(" conj({}{sub}) ", name.trim());
        at = s.end(end);
    }
    (at > 0).then(|| out + &s.chars(at, s.len()))
}

/// 式の成分 `{softmax} @falling(S,ij)`（$\operatorname{softmax}(S)_{ij}$）を、名前を付けた行列の成分 `{weightsa}_(ij)` に。足す定義の行も
pub(super) fn weights(line: &str, made: &mut Vec<(String, String)>) -> Option<String> {
    let s = Scan::new(line).filter(|_| line.contains("{softmax}") && line.contains("@falling("))?;
    let mut out = String::new();
    let mut at = 0;
    for k in 0..s.len_tokens() {
        let here = matches!(s.tok(k), Some(Tok::Var(v)) if v == "softmax") && matches!(s.tok(k + 1), Some(Tok::Op(o)) if o == "falling");
        let Some(e) = here.then(|| s.close(k + 2)).flatten() else { continue };
        let [of, index] = <[String; 2]>::try_from(s.arguments(k + 2, e)).ok()?;
        let name = match made.iter().find(|m| m.0 == of) {
            Some(m) => m.1.clone(),
            None => {
                let name = format!("{{weights{}}}", char::from(b'a' + made.len() as u8 % 26));
                made.push((of, name.clone()));
                name
            }
        };
        out += &s.chars(at, s.start(k));
        let index = index.trim();
        out += &if index.bytes().all(|b| b.is_ascii_digit()) { format!(" {name}_{index} ") } else { format!(" {name}_({index}) ") };
        at = s.end(e);
    }
    if at == 0 {
        return None;
    }
    let out = out + &s.chars(at, s.len());
    // softmax(s)_1=3/4 は、名前の定義でなく、確かめる等式
    match out.split_once('=') {
        Some((l, r)) if l.trim().starts_with("{weights") && !r.contains('=') && !l.contains(['<', '>', '≠']) => Some(format!("{}={}", r.trim(), l.trim())),
        _ => Some(out),
    }
}

/// Σ の中の $p_i\log_2p_i$ を、$p_i=0$ なら 0 と約束した `@plogp(p_i,2)` に（∞ までの和・Σ の無い式は変えない）
pub(super) fn plogp(line: &str) -> Option<String> {
    if !line.contains("@sum") || line.contains('∞') || !(line.contains("@logbase(") || line.contains("ln ") || line.contains("log ")) {
        return None;
    }
    let s = Scan::new(line)?;
    // 番号の付いた因子 p_(i)・{lambda}_(k)( rho )・ρ_{ii} の終わり
    let factor = |k: usize| {
        strain::letter(s.tok(k))?;
        let e = (s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen)).then(|| s.close(k + 2)).flatten()?;
        let eigen = matches!(s.tok(k), Some(Tok::Var(v)) if v == "lambda");
        Some(if eigen && s.tok(e + 1) == Some(&Tok::LParen) { s.close(e + 1)? } else { e })
    };
    let text = |a: usize, b: usize| s.chars(s.start(a), s.end(b)).split_whitespace().collect::<String>();
    let mut out = String::new();
    let mut at = 0;
    let mut k = 0;
    while k < s.len_tokens() {
        let read = factor(k).and_then(|e| {
            let (base, from) = match s.tok(e + 1)? {
                Tok::Op(o) if o == "logbase" => {
                    let c = s.close(e + 2)?;
                    (s.chars(s.start(e + 3), s.start(c)), c + 1)
                }
                Tok::Func(crate::functions::Func::Ln) => ("e".to_string(), e + 2),
                _ => return None,
            };
            // 引数は、同じ因子か、それを括弧で囲んだもの
            let open = s.tok(from) == Some(&Tok::LParen);
            let end = factor(if open { from + 1 } else { from })?;
            let same = text(k, e) == text(if open { from + 1 } else { from }, end);
            (same && (!open || s.tok(end + 1) == Some(&Tok::RParen))).then(|| (e, base, if open { end + 1 } else { end }))
        });
        let Some((e, base, end)) = read else {
            k += 1;
            continue;
        };
        out += &s.chars(at, s.start(k));
        out += &format!(" @{}({},{}) ", super::entropy::PLOGP, s.chars(s.start(k), s.end(e)).trim(), base.trim());
        at = s.end(end);
        k = end + 1;
    }
    (at > 0).then(|| out + &s.chars(at, s.len()))
}
