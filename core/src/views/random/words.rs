//! 平均・分散・共分散の書き方（文書 25 の FV1・文書 36 の RG1）を、命令の文に書き直す [`rewritten`]。
//!
//! | 書き方（届く文） | 書き直した文 |
//! |---|---|
//! | `E[X]`・`E(X)`・`{vec_E} (X)`（𝔼(X)） | `@mean(X)` |
//! | `V[X]`・`V(X)`・`{Var} (X)`・`{Var} X` | `@var(X)` |
//! | ` sigma (X)`・` sigma ^(2)(X)` | `sqrt(@var(X))`・`@var(X)` |
//! | `{Cov} (X,Y)`・` rho (X,Y)`・`{Corr} (X,Y)` | `@cov(X,Y)`・`@corr(X,Y)` |
//! | `{Cov} (P)`（P は点の並び） | `@cov(P)` |
//! | `E[X∣X>0,Y<1]`（条件は、ほかの平均・分散・標準偏差にも） | `@mean(X,@cases(1,(X>0)∧(Y<1);0))` |
//! | `E[X∣Y]`（関係の無い `∣` の右） | `@meangiven(X,Y)`（分散は `@vargiven`） |
//!
//! 書き直すのは、括弧の中に乱数の名前があって、頭の文字を利用者がほかに決めていない（[`taken`]）ときだけ。$V(X)$・$\rho$・$\sigma$ は
//! 変数やスライダーにもよく使う字なので

use super::{mentions, random_claim};
use crate::eval::Params;
use crate::parser::Tok;
use crate::views::{matching, split_outside, Claims};

/// 頭の書き方・利用者の名前と比べる名前・何か・使える括弧
struct Head {
    text: &'static str,
    name: &'static str,
    what: What,
    open: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
enum What {
    Mean,
    Var,
    Std,
    Cov,
    Corr,
}

const fn head(text: &'static str, name: &'static str, what: What, open: &'static str) -> Head {
    Head { text, name, what, open }
}

const HEADS: &[Head] = &[
    head("@mean", "", What::Mean, "("),
    head("@var", "", What::Var, "("),
    head("{vec_E}", "vec_E", What::Mean, "("),
    head("{vec_V}", "vec_V", What::Var, "("),
    head("{Var}", "Var", What::Var, "[("),
    head("{Cov}", "Cov", What::Cov, "[("),
    head("{Corr}", "Corr", What::Corr, "[("),
    head("{sigma}", "sigma", What::Std, "[("),
    head("{rho}", "rho", What::Corr, "[("),
    head("Var", "Var", What::Var, "[("),
    head("Cov", "Cov", What::Cov, "[("),
    head("Corr", "Corr", What::Corr, "[("),
    head("sigma", "sigma", What::Std, "[("),
    head("rho", "rho", What::Corr, "[("),
    head("E", "E", What::Mean, "[("),
    head("V", "V", What::Var, "[("),
];

/// 名前 `name` を、利用者がほかの行（`own` のほか）で決めているか: スライダー・乱数・関数・数や集合。
/// $\operatorname{Var}(X)=E[X^2]-E[X]^2$ は、$X$ が乱数の行なら関数の定義でなく、両辺の値の等式
pub(super) fn taken(name: &str, own: &str, params: &Params, claims: &Claims, lines: &[&str]) -> bool {
    params.contains_key(name)
        || claims.get(name).is_some()
        || lines.iter().any(|l| *l != own && l.contains('=') && (crate::parser::assigns(l, name) || crate::parser::definition_head(l).is_some_and(|(f, args)| f == name && !(args.iter().all(|a| random_claim(claims, a)) && is_statement(l, claims)))))
}

/// 引数が乱数の `{Var} (X)=…`・`E(X)=…` の行が、定義でなく値の等式か（右辺が、平均・分散の値か、乱数の無い式）
pub(super) fn is_statement(line: &str, claims: &Claims) -> bool {
    let Some((left, right)) = line.split_once('=') else { return false };
    let left = left.trim();
    let head = |t: &str| HEADS.iter().any(|h| !h.name.is_empty() && t.strip_prefix(h.text).is_some_and(|r| r.trim_start().starts_with(['(', '['])));
    let valued = (0..right.len()).filter(|k| right.is_char_boundary(*k)).any(|k| head(&right[k..]) || ["@mean(", "@var(", "@cumulant", "@prob("].iter().any(|m| right[k..].starts_with(m)));
    // E[X]=∫ x f_X(x) dx（右辺が X の密度の積分）も、定義でなく値の等式
    (head(left) || super::cumulant::leads(left)) && mentions(left, claims) && (valued || !names_random(right, claims) || super::shorthand::written(right, claims))
}

/// 乱数が無くても読める、綴りの決まった頭か（データの分散 `{Var} (L)`）
pub(super) fn spelled(text: &str, taken: &dyn Fn(&str) -> bool) -> bool {
    HEADS.iter().any(|h| h.text.starts_with('{') && !h.name.starts_with("vec_") && h.name.chars().count() == h.text.chars().count() - 2 && h.name.starts_with(char::is_uppercase) && text.contains(h.text) && !taken(h.name))
}

/// 条件か（関係か、集合への所属・論理の記号がいちばん外にある）
pub(super) fn is_condition(text: &str) -> bool {
    let mut depth = 0;
    text.chars().any(|c| {
        match c {
            '(' | '[' | '⦃' => depth += 1,
            ')' | ']' | '⦄' => depth -= 1,
            _ => {}
        }
        depth == 0 && matches!(c, '<' | '>' | '=' | '≤' | '≥' | '≠' | '∈' | '∉' | '∧' | '∨' | '¬')
    })
}

/// いちばん外の `∣` で分けた、量と条件
fn sides(inner: &str) -> Option<(String, Option<String>)> {
    let parts: Vec<String> = split_outside(inner, '∣')?.into_iter().map(|a| a.text).collect();
    match <[String; 2]>::try_from(parts) {
        Ok([a, b]) => Some((a, Some(b))),
        Err(p) if p.len() == 1 => Some((inner.to_string(), None)),
        Err(_) => None,
    }
}

/// 行の全体を [`rewritten`] で直した文。関数の定義の行 `V(X)=X^(2)` の左辺は、名前なので直さない
pub(super) fn rewritten_row(line: &str, claims: &Claims, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    match line.split_once('=') {
        Some((left, right)) if left.contains('(') && crate::parser::definition_head(line).is_some() && !is_statement(line, claims) => Some(format!("{left}={}", rewritten(right, claims, taken)?)),
        _ => rewritten(line, claims, taken),
    }
}

/// 平均・分散・共分散の書き方を命令に書き直した文。直す所が無ければ `None`
pub(super) fn rewritten(text: &str, claims: &Claims, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    // 0・1 の乱数の X⊕Y
    if let Some(open) = super::exclusive::opened(text, claims) {
        return Some(rewritten(&open, claims, taken).unwrap_or(open));
    }
    // 添字の書き方 f_X(x)・F_X(x)・μ_X を、先に命令・平均の文に
    if let Some(open) = super::shorthand::opened(text, claims, taken) {
        return Some(spelled_out(&open, claims, taken).unwrap_or(open));
    }
    spelled_out(text, claims, taken)
}

/// 平均・分散・共分散の頭（[`HEADS`]）を直した文
fn spelled_out(text: &str, claims: &Claims, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    if !text.contains(['[', '(', '}']) {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let (mut k, mut changed) = (0, false);
    while k < chars.len() {
        match at(&chars, k, claims, taken) {
            Some((new, next)) => {
                out.push_str(&new);
                (k, changed) = (next, true);
            }
            None => {
                out.push(chars[k]);
                k += 1;
            }
        }
    }
    changed.then_some(out)
}

/// 位置 `k` から始まる書き方 1 つの、書き直した文と、次の位置
fn at(chars: &[char], k: usize, claims: &Claims, taken: &dyn Fn(&str) -> bool) -> Option<(String, usize)> {
    let starts = |t: &str| t.chars().enumerate().all(|(j, c)| chars.get(k + j) == Some(&c));
    if let Some(found) = super::cumulant::spelled(chars, k, claims, taken, &|t| rewritten(t, claims, taken).unwrap_or_else(|| t.trim().to_string())) {
        return Some(found);
    }
    let h = HEADS.iter().find(|h| starts(h.text))?;
    // 前が添字・波括弧の名前の続き（`vec_E` など）なら、別の名前。`2E[X]`・`aE[X]` は掛け算
    if h.text.starts_with(char::is_alphabetic) && k > 0 {
        let word = chars[..k].iter().rposition(|c| !c.is_alphabetic());
        let within = matches!(chars[k - 1], '_' | '{' | '@') || chars[k - 1].is_alphabetic() && (h.text.len() > 1 || word.is_some_and(|j| matches!(chars[j], '_' | '{' | '@')));
        if within {
            return None;
        }
    }
    if !h.name.is_empty() && taken(h.name) {
        return None;
    }
    let spaces = |mut j: usize| {
        while chars.get(j) == Some(&' ') {
            j += 1;
        }
        j
    };
    let mut open = spaces(k + h.text.chars().count());
    let mut what = h.what;
    // σ²(X)
    if what == What::Std && chars[open..].starts_with(&['^', '(', '2', ')']) {
        (open, what) = (spaces(open + 4), What::Var);
    }
    let letters = |s: &str| h.text.starts_with('{') && s.chars().count() > 2;
    let (inner, next) = match chars.get(open) {
        Some(c) if h.open.contains(*c) => {
            let end = matching(chars, open)?;
            (chars[open + 1..end].iter().collect::<String>(), end + 1)
        }
        // 括弧の無い Var X
        Some(c) if letters(h.text) && h.text != "{vec_E}" && h.text != "{vec_V}" && c.is_alphabetic() && matches!(what, What::Var) => {
            let mut end = open + 1;
            if chars.get(end) == Some(&'_') {
                end = if chars.get(end + 1) == Some(&'(') { matching(chars, end + 1)? + 1 } else { end + 1 + chars[end + 1..].iter().take_while(|c| c.is_ascii_digit()).count() };
            }
            (chars[open..end].iter().collect(), end)
        }
        _ => return None,
    };
    // 前からある命令は、条件の `∣` がある所だけを直す
    if h.name.is_empty() && !inner.contains('∣') {
        return None;
    }
    let clear = h.text.starts_with('{') && h.name.starts_with(char::is_uppercase);
    if !clear && !mentions(&inner, claims) {
        return None;
    }
    let own = |t: &str| rewritten(t, claims, taken).unwrap_or_else(|| t.trim().to_string());
    let (body, cond) = sides(&inner)?;
    let count = split_outside(&body, ',').map_or(0, |v| v.len());
    let body = own(&body);
    if matches!(what, What::Cov | What::Corr) {
        // 点の並びの共分散行列 Cov(P)
        let points = count == 1 && what == What::Cov && clear;
        return ((count == 2 || points) && cond.is_none()).then(|| (format!(" @{}({body})", if what == What::Cov { "cov" } else { "corr" }), next));
    }
    // 掛け算の V(a, b)・σ(…) などは、ほかの意味
    if count != 1 {
        return None;
    }
    let name = if what == What::Mean { "mean" } else { "var" };
    let call = match cond {
        None => format!("@{name}({body})"),
        Some(c) if is_condition(&c) => {
            let all: Vec<String> = split_outside(&c, ',')?.into_iter().map(|a| own(&a.text)).collect();
            let all = if all.len() == 1 { all[0].clone() } else { all.iter().map(|c| format!("({c})")).collect::<Vec<_>>().join("∧") };
            format!("@{name}({body},@cases(1,{all};0))")
        }
        // 条件の側にも乱数が要る
        Some(c) if names_only(&c, claims) => format!("@{name}given({body},{})", own(&c)),
        Some(_) => return None,
    };
    Some((if what == What::Std { format!(" sqrt({call})") } else { format!(" {call}") }, next))
}

/// `∣` の右が乱数の量か（`E[X∣Y]`・`E[X∣Y,Z]`・`E[X∣X+Y]`）
fn names_only(text: &str, claims: &Claims) -> bool {
    split_outside(text, ',').is_some_and(|v| v.iter().all(|a| crate::parser::tokenize(&a.text).is_ok_and(|t| t.iter().any(|t| matches!(&t.tok, Tok::Var(v) if random_claim(claims, v))))))
}

/// 乱数を引数に取る定義の行 $\operatorname{Var}(X)=E[(X-E[X])^2]$・$S(X,Y)=E[XY]-E[X]E[Y]$ なら、名前・引数・命令に直した右辺。
/// 引数が決めた乱数でなく、右辺が引数の平均・分散を取るときだけ（$f(x)=E[(X-x)^2]$ は、ふつうの関数の定義）
pub(super) fn rule(line: &str, params: &Params, claims: &Claims, lines: &[&str]) -> Option<(String, Vec<String>, String)> {
    let (name, args) = crate::parser::definition_head(line)?;
    let right = line.split_once('=')?.1;
    if params.contains_key(&name) || claims.get(&name).is_some() || args.is_empty() || args.iter().any(|a| random_claim(claims, a)) || names_random(right, claims) {
        return None;
    }
    // 引数を、乱数の名前として読む
    let mut with = claims.clone();
    let names: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut c = crate::views::Claim::new(super::LABEL, "", &names);
    c.data = Some(std::rc::Rc::new(super::Held::Made(String::new())));
    with.list.push(c);
    let body = rewritten(right, &with, &|n| taken(n, line, params, claims, lines)).unwrap_or_else(|| right.trim().to_string());
    ["@mean(", "@var(", "@cov(", "@corr(", "@cumulant", "@prob("].iter().any(|m| body.contains(m)).then_some((name, args, body))
}

/// 文に、決めた乱数の名前があるか
fn names_random(text: &str, claims: &Claims) -> bool {
    crate::parser::tokenize(text).is_ok_and(|toks| toks.iter().any(|t| matches!(&t.tok, Tok::Var(v) if random_claim(claims, v))))
}
