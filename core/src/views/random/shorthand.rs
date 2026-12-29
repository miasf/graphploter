//! 添字で書いた分布の量を、命令・平均の文に直す [`opened`]。
//!
//! | 書き方（届く文） | 直した文 |
//! |---|---|
//! | `F_(X)(v)`・`F_(X,Y)(a,b)`・`F_(X∣X>1)(v)` | `@prob(@cases(1,X<=v;0))` など |
//! | `f_(X)(v)`・`p_(X)(v)`・`f_(X,Y)(a,b)` | `@pdf(1,X,v)`・`@pdf(2,X,Y,a,b)`（離散の乱数なら確率。[`super::density`]） |
//! | `f_(Y∣X)(b∣a)`・`f_(Y∣X=a)(b)` | `@pdfgiven(1,1,Y,X,b,a)` |
//! | `G_(X)(s)`・`M_(X)(t)`（確率母関数・積率母関数） | `@mean((s)^(X))`・`@mean(e^((t)(X)))` |
//! | `f_(X∣X>1)(v)` | `@pdfwithin(X,@cases(1,X>1;0),v)` |
//! | `{mu_X}`・`{mu}_(X+Y)`・`{sigma_X}`・`{sigma_X} ^(2)`・`{rho}_(X,Y)`・`{sigma}_(XY)` | `@mean(X)`・`sqrt(@var(X))`・`@var(X)`・`@corr(X,Y)`・`@cov(X,Y)` |
//! | `P(…)` の行の、決めていない ` mu `・` sigma ` | 行に出る乱数がただ 1 つなら、その平均と標準偏差 |
//!
//! 直すのは、添字に決めた乱数の名前があるときだけ（$f_n(x)$・$a_k$ は今までの読み）。同じ書き方で始まる行（`f_(X)(x)=…`）があれば、そちらが勝つ

use super::words::is_condition;
use super::{mentions, random_claim};
use crate::parser::Tok;
use crate::views::{matching, split_outside, Claims};

/// 名前の列の文 `X`・`XY`・`X_1` が、決めた乱数の名前の並びなら、その名前の文
fn names(text: &str, claims: &Claims) -> Option<Vec<String>> {
    let one = |t: &str| random_claim(claims, &crate::views::unwritten(t));
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    if one(t) {
        return Some(vec![t.to_string()]);
    }
    let letters: Vec<String> = t.chars().map(String::from).collect();
    (letters.len() == 2 && letters.iter().all(|l| one(l))).then_some(letters)
}

/// 平均・標準偏差・相関の添字の書き方が始まる所なら、直した文と次の位置
fn moment(c: &[char], k: usize, claims: &Claims, taken: &dyn Fn(&str) -> bool) -> Option<(String, usize)> {
    if c[k] != '{' {
        return None;
    }
    let end = c[k..].iter().position(|c| *c == '}')? + k;
    let word: String = c[k + 1..end].iter().collect();
    let (head, inner, mut next) = match word.split_once('_') {
        Some((h, s)) => (h.to_string(), s.to_string(), end + 1),
        None => {
            if c.get(end + 1) != Some(&'_') || c.get(end + 2) != Some(&'(') {
                return None;
            }
            let close = matching(c, end + 2)?;
            (word.clone(), c[end + 3..close].iter().collect(), close + 1)
        }
    };
    if !matches!(head.as_str(), "mu" | "sigma" | "rho") || taken(&word) {
        return None;
    }
    let parts: Vec<String> = match names(&inner, claims) {
        Some(n) => n,
        None => split_outside(&inner, ',')?.into_iter().map(|a| a.text).collect(),
    };
    if parts.is_empty() || !parts.iter().all(|p| mentions(p, claims)) {
        return None;
    }
    let text = match (head.as_str(), parts.as_slice()) {
        ("mu", [x]) => format!(" @mean({x})"),
        ("sigma", [x]) => {
            let mut at = next;
            while c.get(at) == Some(&' ') {
                at += 1;
            }
            if c[at..].starts_with(&['^', '(', '2', ')']) {
                next = at + 4;
                format!(" @var({x})")
            } else {
                format!(" sqrt(@var({x}))")
            }
        }
        ("sigma", [x, y]) => format!(" @cov({x},{y})"),
        ("rho", [x, y]) => format!(" @corr({x},{y})"),
        _ => return None,
    };
    Some((text, next))
}

/// 行が、同じ書き方の関数・数列の定義か: `f_(n)=…`・`f_(X)(x)=…`（括弧の中が文字だけ。値を入れた `f_(X)(1)=2` は等式）
fn defines(line: &str, head: char) -> bool {
    let Some((left, _)) = line.split_once('=') else { return false };
    let c: Vec<char> = left.trim().chars().collect();
    if c.first() != Some(&head) || c.get(1) != Some(&'_') || c.get(2) != Some(&'(') || left.ends_with(['<', '>', '!', ':']) {
        return false;
    }
    let Some(close) = matching(&c, 2) else { return false };
    let rest: String = c[close + 1..].iter().collect();
    let rest = rest.trim();
    rest.is_empty() || rest.strip_prefix('(').and_then(|r| r.strip_suffix(')')).is_some_and(|a| a.split([',', '∣']).all(|v| v.trim().chars().count() == 1 && v.trim().chars().all(char::is_alphabetic)))
}

/// ほかの行 `X∼…` で決めた乱数の密度・分布関数の等高線 `f_(X,Y)(x,y)=0.05` か: 右辺が括弧の中の文字を使わない（使えば、関数の定義）。
/// `X∼f_(X)` と、その名前の密度で乱数を決める行があれば、定義
pub(crate) fn is_level(line: &str, lines: &[&str]) -> bool {
    let c: Vec<char> = line.trim().chars().collect();
    let Some(head) = c.first().filter(|h| matches!(h, 'f' | 'F' | 'p') && c.get(1) == Some(&'_') && c.get(2) == Some(&'(')) else { return false };
    let Some((left, right)) = line.trim().split_once('=').filter(|(l, r)| !l.ends_with(['<', '>', '!', ':']) && !r.contains('=')) else { return false };
    let Some(close) = matching(&c, 2) else { return false };
    let sub: String = c[3..close].iter().collect();
    let args: String = left.chars().skip(close + 1).collect();
    let Some(args) = args.trim().strip_prefix('(').and_then(|a| a.strip_suffix(')')) else { return false };
    let args: Vec<&str> = args.split(',').map(str::trim).collect();
    let names: Vec<&str> = sub.split(',').map(str::trim).collect();
    let declared = |n: &str| lines.iter().filter_map(|l| l.split_once('∼')).any(|(l, _)| l.split(|c: char| matches!(c, ',' | '(' | ')' | ' ')).any(|w| w == n)) || lines.iter().any(|l| super::given::declares(l, n));
    let own = format!("{head}_({sub})");
    names.len() == args.len()
        && args.iter().all(|a| a.chars().count() == 1 && !crate::textbook::index_rows::has_letter(right, a))
        && names.iter().all(|n| declared(n))
        && !lines.iter().filter_map(|l| l.split_once('∼')).any(|(_, r)| r.contains(&own))
}

/// 等式の左辺が、決めた乱数の密度・分布関数の値 `f_(X)(1)` か（関数の定義でない）
pub(super) fn is_value(left: &str, claims: &Claims) -> bool {
    let c: Vec<char> = left.trim().chars().collect();
    !c.is_empty() && law(&c, 0, claims).is_some()
}

/// `f_(X)(v)` の形が始まる所なら、直した文と次の位置
fn law(c: &[char], k: usize, claims: &Claims) -> Option<(String, usize)> {
    let head = *c.get(k).filter(|c| matches!(c, 'f' | 'F' | 'p' | 'G' | 'M'))?;
    if c.get(k + 1) != Some(&'_') || c.get(k + 2) != Some(&'(') {
        return None;
    }
    // 語の途中（`@if_(`・`{pdf_(`）でないこと。前の文字との積 xf_X(x) は読む
    let before = c[..k].iter().rposition(|c| !c.is_alphabetic());
    if before.is_some_and(|j| matches!(c[j], '@' | '{' | '_')) {
        return None;
    }
    let close = matching(c, k + 2)?;
    let sub: String = c[k + 3..close].iter().collect();
    let mut open = close + 1;
    while c.get(open) == Some(&' ') {
        open += 1;
    }
    if c.get(open) != Some(&'(') {
        return None;
    }
    let end = matching(c, open)?;
    let given: String = c[open + 1..end].iter().collect();
    let lines = claims.lines();
    let all: Vec<&str> = lines.iter().map(|l| l.as_ref()).collect();
    // 決めた乱数についての主張 f_{Y∣X}(y∣x)=…・G_X(s)=… は、別の関数の定義でない
    let about = |l: &str| l.trim().split_once("_(").and_then(|(_, r)| r.split_once(")(")).is_some_and(|(sub, _)| sub.split(['∣', ',']).all(|q| mentions(q, claims)));
    if all.iter().any(|l| defines(l, head) && !is_level(l, &all) && !about(l)) {
        return None;
    }
    let list = |t: &str| Some(split_outside(t, ',')?.into_iter().map(|a| a.text.trim().to_string()).collect::<Vec<_>>());
    let halves: Vec<String> = split_outside(&sub, '∣')?.into_iter().map(|a| a.text).collect();
    let quantities = list(halves.first()?)?;
    let fine = |v: &[String]| !v.is_empty() && v.iter().all(|q| mentions(q, claims) && !is_condition(q));
    if !fine(&quantities) {
        return None;
    }
    let values: Vec<String> = split_outside(&given, '∣')?.into_iter().map(|a| a.text).collect();
    let below = |q: &[String], v: &[String]| {
        let all: Vec<String> = q.iter().zip(v).map(|(q, v)| format!("{q}<={v}")).collect();
        if all.len() == 1 { all[0].clone() } else { all.iter().map(|t| format!("({t})")).collect::<Vec<_>>().join("∧") }
    };
    let k = quantities.len();
    // 確率母関数 G_X(s)=E[s^X]・積率母関数 M_X(t)=E[e^{tX}]
    if matches!(head, 'G' | 'M') {
        let ([_], [q], [v]) = (halves.as_slice(), quantities.as_slice(), values.as_slice()) else { return None };
        let own = all.iter().any(|l| l.split_once('=').is_some_and(|(a, _)| a.trim() == head.to_string()));
        return (!own).then(|| (if head == 'G' { format!(" @mean(({v})^({q}))") } else { format!(" @mean(e^(({v})({q})))") }, end + 1));
    }
    let text = match halves.as_slice() {
        [_] => {
            let v = list(values.first()?).filter(|v| values.len() == 1 && v.len() == k)?;
            if head == 'F' { format!(" @prob(@cases(1,{};0))", below(&quantities, &v)) } else { format!(" @pdf({k},{},{})", quantities.join(","), v.join(",")) }
        }
        [_, cond] => {
            let conds = list(cond)?;
            if conds.iter().all(|c| mentions(c, claims) && !is_condition(c)) {
                // f_{Y∣X}(y∣x)（カンマで続けて書いてもよい）
                let mut v = Vec::new();
                for t in &values {
                    v.extend(list(t)?);
                }
                if head == 'F' || v.len() != k + conds.len() {
                    return None;
                }
                format!(" @pdfgiven({k},{},{},{},{})", conds.len(), quantities.join(","), conds.join(","), v.join(","))
            } else {
                let v = list(values.first()?).filter(|v| values.len() == 1 && v.len() == k)?;
                let equal: Option<Vec<(String, String)>> = conds.iter().map(|c| c.split_once('=').filter(|(a, b)| !a.ends_with(['<', '>', '!']) && !b.contains('=') && mentions(a, claims)).map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))).collect();
                let all = if conds.len() == 1 { conds[0].clone() } else { conds.iter().map(|c| format!("({c})")).collect::<Vec<_>>().join("∧") };
                match equal {
                    _ if head == 'F' => format!(" @prob(@cases(1,{};0),@cases(1,{all};0))", below(&quantities, &v)),
                    Some(e) => {
                        let (a, b): (Vec<_>, Vec<_>) = e.into_iter().unzip();
                        format!(" @pdfgiven({k},{},{},{},{},{})", a.len(), quantities.join(","), a.join(","), v.join(","), b.join(","))
                    }
                    None if k == 1 => format!(" @pdfwithin({},@cases(1,{all};0),{})", quantities[0], v[0]),
                    None => return None,
                }
            }
        }
        _ => return None,
    };
    Some((text, end + 1))
}

/// 行に出る、決めた乱数の名前（1 つだけのとき）
fn alone(text: &str, claims: &Claims) -> Option<String> {
    let mut found: Vec<String> = Vec::new();
    for t in crate::parser::tokenize(text).ok()? {
        if let Tok::Var(v) = t.tok {
            if random_claim(claims, &v) && !found.contains(&v) {
                found.push(v);
            }
        }
    }
    found.pop().filter(|n| found.is_empty() && n.chars().count() == 1)
}

/// `P(…)` のある行の、決めていない μ・σ を、ただ 1 つの乱数の平均と標準偏差に
fn plain_moments(text: &str, claims: &Claims, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    if !text.contains("@prob(") || !(text.contains("mu") || text.contains("sigma")) {
        return None;
    }
    let who = alone(text, claims)?;
    let c: Vec<char> = text.chars().collect();
    let (mut out, mut k, mut read) = (String::new(), 0, Vec::new());
    'next: while k < c.len() {
        for (word, shown, value) in [("mu", "μ", format!("@mean({who})")), ("sigma", "σ", format!("sqrt(@var({who}))"))] {
            let n = word.len();
            let plain = |j: Option<&char>| !j.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '@'));
            let here = word.chars().enumerate().all(|(j, w)| c.get(k + j) == Some(&w)) && plain(k.checked_sub(1).and_then(|j| c.get(j))) && plain(c.get(k + n));
            let after = c[(k + n).min(c.len())..].iter().find(|c| **c != ' ');
            // σ(X) は標準偏差の書き方
            if here && !taken(word) && !(word == "sigma" && after == Some(&'(')) {
                out.push_str(&format!(" {value} "));
                if !read.contains(&shown) {
                    read.push(shown);
                }
                k += n;
                continue 'next;
            }
        }
        out.push(c[k]);
        k += 1;
    }
    if read.is_empty() {
        return None;
    }
    let what: Vec<&str> = read.iter().map(|s| if *s == "μ" { "平均" } else { "標準偏差" }).collect();
    crate::expand::add_note(&format!("{} は、{who} の{}と読みました", read.join("・"), what.join("・")));
    Some(out)
}

/// 文に、この書き方があるか
pub(super) fn written(text: &str, claims: &Claims) -> bool {
    if claims.is_empty() || !["{mu", "{sigma", "{rho", "f_(", "F_(", "p_(", "G_(", "M_("].iter().any(|t| text.contains(t)) {
        return false;
    }
    let c: Vec<char> = text.chars().collect();
    (0..c.len()).any(|k| law(&c, k, claims).is_some() || moment(&c, k, claims, &|_| false).is_some())
}

/// 添字の書き方を直した文。直す所が無ければ `None`
pub(super) fn opened(text: &str, claims: &Claims, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    if claims.is_empty() || !["mu", "sigma", "{rho", "f_(", "F_(", "p_(", "G_(", "M_("].iter().any(|t| text.contains(t)) {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let (mut out, mut k, mut changed) = (String::new(), 0, false);
    // 行の頭の f_X(x)=… の左辺は、名前のまま
    while k < c.len() {
        match law(&c, k, claims).or_else(|| moment(&c, k, claims, taken)) {
            Some((t, next)) => {
                out.push_str(&t);
                (k, changed) = (next, true);
            }
            None => {
                out.push(c[k]);
                k += 1;
            }
        }
    }
    let plain = plain_moments(&out, claims, taken);
    plain.or(changed.then_some(out))
}
