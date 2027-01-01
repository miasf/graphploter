//! 数列の収束・発散と、1 点での連続・微分可能を言葉で書いた行。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $a_n\text{ は収束する}$・$\text{数列 }\{a_n\}\text{ は発散する}$（式 $\frac1n$ でも） | $\lim_{n\to\infty}a_n$ が値を持つか |
//! | $a_n\text{ は }0\text{ に収束する}$・$n^2\text{ は }\infty\text{ に発散する}$ | $\lim_{n\to\infty}a_n=0$・$=\infty$ |
//! | $f\text{ は }x=0\text{ で連続}$ | $\lim_{t\to0}f(t)=f(0)$ |
//! | $f\text{ は }x=0\text{ で微分可能}$ | $\lim_{h\to0}\frac{f(0+h)-f(0)}h$ が値を持つか |
//!
//! 極限は厳密値の道（[`crate::exact::evaluate`]）で求める。値も、無いことも示せなければ、行はそのまま（ほかの段で「決められません」）

use super::*;
use crate::exact::{evaluate, without_guess, Outcome};
use crate::views::set_of_sets::matching;

/// 極限の様子
pub(super) enum Found {
    Value(Term),
    /// 無い（理由）
    Nothing(String),
}

/// 式の文の値か、無いことか
pub(super) fn value(page: &Page, text: &str) -> Option<Found> {
    page.with(text, |t| {
        Ok(match without_guess(|| evaluate(t, page.params)).outcome {
            Outcome::Found(v) => Some(Found::Value(v)),
            // 同じ理由のくり返しと $ を除く
            Outcome::NotExist(why) => Some(Found::Nothing(why.split('。').next().unwrap_or_default().replace('$', "").replace('-', "−"))),
            _ => None,
        })
    })
    .ok()
    .flatten()
}

/// 番号 `n` の式 `body` の極限
fn tail(page: &Page, body: &str, n: &str) -> Option<Found> {
    value(page, &format!("@lim({n},∞) ({body})")).or_else(|| match value(page, &format!("@lim({n},∞) abs({body})")) {
        // |a_n| → 0 なら a_n → 0
        Some(Found::Value(v)) if crate::exact::values::real_sign(&v) == Some(0) => Some(Found::Value(v)),
        _ => None,
    })
}

/// 「数列 {a_n}」の中身
pub(super) fn inside(subject: &str) -> &str {
    let mut s = subject.trim();
    for w in ["数列", "点列", "関数", "級数"] {
        s = s.strip_prefix(w).unwrap_or(s).trim_start();
    }
    for open in ["@fracpart(", "("] {
        if let Some(rest) = s.strip_prefix(open) {
            if matching(&s[open.len() - 1..]).is_some_and(|k| open.len() - 1 + k + 1 == s.len()) {
                return rest[..rest.len() - 1].trim();
            }
        }
    }
    s
}

/// 動く番号の文字
pub(super) fn index(body: &str) -> Option<String> {
    let mut found = names(body).into_iter().filter(|v| matches!(v.as_str(), "n" | "m" | "k" | "j" | "l"));
    let n = found.next()?;
    found.next().is_none().then_some(n)
}

pub(super) fn verdict(truth: bool, why: String) -> String {
    said(format!("{}（{why}）", if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), String::new())
}

/// 「…は収束する」「…は V に収束する」「…は ∞ に発散する」
fn sequence(page: &Page, line: &str) -> Option<String> {
    const TAILS: [(&str, bool); 8] = [("収束しない", false), ("収束する", true), ("収束します", true), ("収束", true), ("発散しない", true), ("発散する", false), ("発散します", false), ("発散", false)];
    let (subject, said) = line.split_once('は').or_else(|| line.split_once('が'))?;
    let said = said.trim();
    let (rest, converges) = TAILS.iter().find_map(|(w, c)| Some((said.strip_suffix(w)?.trim(), *c)))?;
    let body = inside(subject);
    if body.is_empty() || body.contains(['=', '<', '>', '∀', '∃', '⇒', '⇔', '∧', '∨']) || body.contains("@forall") || body.contains("@exists") {
        return None;
    }
    // 座標の文字が残るもの（列の列 $x^{(n)}$・関数の列 $x^n$）は、数列ではない
    if crate::parser::parse(body).is_ok_and(|e| ["x", "y", "z"].iter().any(|v| e.uses_var(v))) {
        return None;
    }
    if let Some(to) = rest.strip_suffix('に') {
        let to = to.trim().trim_start_matches('+');
        // 「収束しない」「発散しない」に行き先があれば、読みが分かれる
        if to.is_empty() || said.ends_with("しない") || converges == to.contains('∞') {
            return None;
        }
        return Some(match index(body) {
            Some(n) if !body.starts_with("@sum") && !body.starts_with("@prod") => format!("@lim({n},∞) ({body})={to}"),
            _ if converges && body.starts_with('@') => format!("{body}={to}"),
            _ => return None,
        });
    }
    if !rest.is_empty() || body.starts_with("@sum") || body.starts_with("@prod") || body.starts_with("@int") {
        return None;
    }
    let n = index(body)?;
    let shown = if let Some(name) = body.strip_suffix(&format!("_({n})")).filter(|s| s.chars().all(char::is_alphanumeric)) { format!("{name}_{n}") } else { "この数列".into() };
    let Some(found) = tail(page, body, &n) else {
        // 前の項だけで決まる数列は、漸化式の右辺の傾きで
        let name = body.strip_suffix(&format!("_({n})"))?;
        let fate = page.with(&format!("{body}=0"), |_| Ok(crate::judge::settling::fate(name, page.params))).ok()??;
        return Some(verdict(fate.converges()? == converges, fate.why(&crate::expand::screen_name(name))));
    };
    Some(match found {
        Found::Value(v) => verdict(converges, format!("{shown} の極限は {} です", words(&neat(&v)))),
        Found::Nothing(why) => verdict(!converges, format!("{shown} の極限はありません。{why}")),
    })
}

/// 「f は x=0 で連続」「f は 0 で微分可能」
fn local(page: &Page, line: &str) -> Result<Option<String>, String> {
    let Some((head, said)) = line.split_once('は') else { return Ok(None) };
    let (said, negated) = ["ではない", "でない"].iter().find_map(|w| said.trim().strip_suffix(w)).map_or((said.trim(), false), |s| (s.trim(), true));
    let said = said.trim_end_matches("である").trim_end_matches("です").trim();
    let Some((place, word)) = said.split_once('で') else { return Ok(None) };
    let (word, place) = (word.trim(), place.trim());
    let (smooth, negated) = match word {
        "連続" => (false, negated),
        "不連続" => (false, !negated),
        "微分可能" => (true, negated),
        "微分不可能" => (true, !negated),
        _ => return Ok(None),
    };
    let head = inside(head);
    let Some(name) = crate::views::set_of_sets::name_of(head.split_once('(').map_or(head, |(f, _)| f)) else { return Ok(None) };
    let Some((args, _)) = page.function(&name) else { return Ok(None) };
    if args.len() > 1 {
        return Ok(plane(page, &name, &args, place, smooth, negated));
    }
    let at = match place.split_once('=') {
        Some((x, a)) if x.trim() == args[0] => a.trim(),
        Some(_) => return Ok(None),
        None => place.trim_start_matches('点').trim(),
    };
    // 区間 [0,1] での連続は、ほかの段で
    if at.is_empty() || at.contains(['[', ']', ',', '∈', 'ℝ', '∞', '⦃']) {
        return Ok(None);
    }
    let f = crate::views::written(&name);
    let Some(h) = ["h", "t", "s", "u"].into_iter().find(|v| page.free(v) && *v != name && !names(at).iter().any(|n| n == v)) else { return Ok(None) };
    let shown = crate::expand::screen_name(&name);
    let limit = if smooth { format!("@lim({h},0) (({f}(({at})+{h})-{f}({at}))/({h}))") } else { format!("@lim({h},{at}) {f}({h})") };
    let here = value(page, &format!("{f}({at})"));
    let mut both = value(page, &limit);
    // $\lfloor x\rfloor$・$\lvert x\rvert$ のように左右で式が変わる所は、片側ずつ
    if !matches!(both, Some(Found::Value(_))) {
        let side = |s: &str| value(page, &limit.replacen(&if smooth { format!("@lim({h},0)") } else { format!("@lim({h},{at})") }, &if smooth { format!("@lim({h},0,{s})") } else { format!("@lim({h},{at},{s})") }, 1));
        if let (Some(Found::Value(l)), Some(Found::Value(r))) = (side("-1"), side("1")) {
            match crate::exact::values::real_sign(&neat(&crate::exact::term::sub(l.clone(), r.clone()))) {
                Some(0) => both = Some(Found::Value(l)),
                Some(_) => {
                    let what = if smooth { "差の商の極限" } else { "極限" };
                    return Ok(Some(verdict(negated, format!("左からの{what}は {}、右からの{what}は {} です", words(&neat(&l)), words(&neat(&r))))));
                }
                None => {}
            }
        }
    }
    let (truth, why) = match (both, here) {
        (_, Some(Found::Nothing(why))) => return Err(format!("{shown}({at}) の値が無いので、そこで{word}かを決められません（{why}）")),
        (Some(Found::Nothing(why)), _) => (false, if smooth { format!("差の商の極限がありません。{why}") } else { format!("極限がありません。{why}") }),
        (Some(Found::Value(v)), _) if smooth => (true, format!("微分係数は {} です", words(&neat(&v)))),
        (Some(Found::Value(v)), Some(Found::Value(w))) => {
            let gap = neat(&crate::exact::term::sub(v.clone(), w.clone()));
            let Some(sign) = crate::exact::values::real_sign(&gap) else { return Ok(None) };
            (sign == 0, format!("極限は {}、値は {} です", words(&neat(&v)), words(&neat(&w))))
        }
        _ => return Ok(None),
    };
    Ok(Some(verdict(truth != negated, why)))
}

/// 1 変数の関数 `f` は、点 `at` で微分可能か（真偽と理由。決められなければ None）
pub(crate) fn differentiable(page: &Page, f: &str, at: &str) -> Option<(bool, String)> {
    let (args, _) = page.function(f)?;
    let line = format!("{} は {}={at} で微分可能", crate::views::written(f), args.first()?);
    let kind = crate::derivatives::answered(&local(page, &line).ok()??)?.kind;
    let why = kind.split_once("（真）（").or_else(|| kind.split_once("（偽）（")).and_then(|(_, w)| w.strip_suffix('）')).unwrap_or_default().to_string();
    Some((kind.starts_with("成り立つ（真）"), why))
}

/// 2 変数・3 変数の関数の、1 点での連続と（全）微分可能:
/// $\lim_{h\to0}\frac{\lvert f(a+h)-f(a)-\nabla f(a)\cdot h\rvert}{\lvert h\rvert}=0$
fn plane(page: &Page, name: &str, args: &[String], place: &str, smooth: bool, negated: bool) -> Option<String> {
    let place = match place.split_once('=') {
        Some((v, a)) => {
            let same = v.trim().strip_prefix('(')?.strip_suffix(')')?.split(',').map(str::trim).eq(args.iter().map(String::as_str));
            if !same {
                return None;
            }
            a.trim()
        }
        None => place.trim_start_matches('点').trim(),
    };
    let inner = place.strip_prefix('(')?.strip_suffix(')')?;
    let at = crate::views::set_of_sets::split(inner, |c| c == ',');
    if at.len() != args.len() || args.len() > 3 || inner.contains(['∈', '∞', '⦃', '[']) {
        return None;
    }
    let taken: Vec<String> = at.iter().flat_map(|a| names(a)).collect();
    let steps: Vec<&str> = ["h", "k", "s", "t", "u", "v"].into_iter().filter(|v| page.free(v) && *v != name && !taken.iter().any(|n| n == v)).take(args.len()).collect();
    if steps.len() < args.len() {
        return None;
    }
    let f = crate::views::written(name);
    let shown = crate::expand::screen_name(name);
    let here = format!("{f}({})", at.join(","));
    let moved = |on: &dyn Fn(usize) -> bool| format!("{f}({})", at.iter().zip(&steps).enumerate().map(|(k, (a, h))| if on(k) { format!("({a})+{h}") } else { a.to_string() }).collect::<Vec<_>>().join(","));
    let all = format!("({}),({})", steps.join(","), vec!["0"; steps.len()].join(","));
    let Some(Found::Value(own)) = value(page, &here) else { return None };
    if !smooth {
        let (truth, why) = match value(page, &format!("@mlim({all}) ({}-{here})", moved(&|_| true)))? {
            Found::Value(v) => (crate::exact::values::real_sign(&v)? == 0, format!("極限と値の差は {} です", words(&neat(&v)))),
            Found::Nothing(why) => (false, format!("極限がありません。{why}")),
        };
        return Some(verdict(truth != negated, why));
    }
    let mut slopes = Vec::new();
    for (k, h) in steps.iter().enumerate() {
        match value(page, &format!("@lim({h},0) (({}-{here})/({h}))", moved(&|j| j == k)))? {
            Found::Value(v) => slopes.push(neat(&v)),
            Found::Nothing(why) => return Some(verdict(negated, format!("{} についての偏微分係数がありません。{why}", crate::expand::screen_name(&args[k])))),
        }
    }
    let _ = own;
    let linear: String = slopes.iter().zip(&steps).map(|(p, h)| format!("-({})*{h}", text(p))).collect();
    let size = steps.iter().map(|h| format!("{h}^(2)")).collect::<Vec<_>>().join("+");
    let slope = slopes.iter().map(words).collect::<Vec<_>>().join(", ");
    let (truth, why) = match value(page, &format!("@mlim({all}) ((abs({}-{here}{linear}))/(sqrt({size})))", moved(&|_| true)))? {
        Found::Value(v) => (crate::exact::values::real_sign(&v)? == 0, format!("偏微分係数は ({slope})、一次近似との差を |h| で割った極限は {} です", words(&neat(&v)))),
        Found::Nothing(why) => (false, format!("偏微分係数は ({slope}) ですが、一次近似との差を |h| で割ったものは 0 に近づきません（{shown} の極限: {why}）")),
    };
    Some(verdict(truth != negated, why))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        let told = ["収束", "発散", "converges", "一様", "各点", "uniformly", "pointwise"].iter().any(|w| line.contains(w)) || line.starts_with("@unif(") && line.contains(" on ");
        let text = if told {
            sequence(page, line).or_else(|| function_limits::read(page, line))
        } else if line.contains("連続") || line.contains("微分") {
            local(page, line)?
        } else {
            None
        };
        if let Some(text) = text {
            let used = names(line).into_iter().chain(names(line).into_iter().map(|n| format!("{n}_"))).filter(|n| page.taken(n)).collect();
            edit.rows.push((r, text, Told { names: used, ..Told::default() }));
        }
    }
    Ok(edit)
}
