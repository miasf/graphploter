//! 確率・統計の書き方のうち、ほかの行と合わせて初めて読めるものを、もう読める文に直す入口 [`open`]
//! （[`crate::generic::install`] が、分布を決める行 [`super::given`] の前に呼ぶ）。文字の並びだけを見る。
//!
//! | 書き方（届く文） | 直した文 |
//! |---|---|
//! | $P(A)=0.02,\ P(B\mid A)=0.8,\dots$ の $P(A\mid B)$ | 値の分数（[`super::events`]） |
//! | $X_{(2)}$（`X_((2))`） | `@ranked(2,X)`（[`super::ranks`]） |
//! | `X_1,X_2,X_3∼…` と、番号の動く $\sum_{k=1}^3X_k$ | 並び `X_1,…,X_(3)∼…` |
//! | $P(X=0,Y=1)=\frac18$ を 1 行ずつ | 同時分布 1 つの行 `p_(X,Y)(x,y)=…` |
//! | $P(X=1)=\frac14$ を 1 行ずつと、条件つきの確率・分位など | `p_(X)(x)=…` |
//! | 数の並び $L$ の $\bar L$・$\max L$・$\rho(L,M)$ | `@mean(L)`・`max(L_1,…)`・`@corr(L,M)` |
//! | $\lim_{n\to\infty}(P^n)_{1,2}$・$\lim_{n\to\infty}P^n=\dots$ | 極限の分数（[`super::power_limits`]） |
//! | $\operatorname{absorb}(T)_{2,1}$（`{absorb} @submat(T,2,1)`） | `@submat({absorb}(T),2,1)` |

use std::collections::BTreeMap;

use super::*;
use crate::views::{matching, split_outside, unwritten};

/// 直した一覧と、行に添える注
pub(crate) struct Opened {
    pub src: String,
    pub notes: Vec<String>,
    /// 書き直して文から消えた定義の名前（その定義が変わったら、行を計算し直すため）
    pub uses: Vec<String>,
}

pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<Opened> {
    let before: Vec<String> = rows.to_vec();
    let mut now: Vec<String> = src.lines().map(String::from).collect();
    let (mut notes, mut uses) = (Vec::new(), Vec::new());
    let mut changed = false;
    if let Some(e) = events::open(&now.join("\n"), rows, params) {
        now = e.src.lines().map(String::from).collect();
        notes = e.notes;
        if e.any {
            uses.push("P".to_string());
        }
        changed = true;
    }
    changed |= letter_pi(&mut now, rows, params, &mut notes);
    changed |= densities(&mut now, rows);
    changed |= shorthand(&mut now, rows, &mut notes);
    // 値の等式 median(X)=ln 2/3 は、関数 median を決める行でない
    for r in rows.iter_mut().filter(|_| now.iter().any(|l| l.contains('∼') || l.contains("_("))) {
        let Some(head) = ["{median} (", "{std} (", "{quantile} (", "{iqr} ("].into_iter().find(|h| r.trim_start().starts_with(h)) else { continue };
        let c: Vec<char> = r.trim_start().chars().collect();
        let Some(end) = matching(&c, head.len() - 1) else { continue };
        let after: String = c[end + 1..].iter().collect();
        if after.trim_start().starts_with('=') {
            *r = format!("({}){after}", c[..=end].iter().collect::<String>());
        }
    }
    changed |= given_moments::open(&mut now, rows, params, &mut notes);
    changed |= lists(&mut now, rows);
    changed |= parts(&mut now, rows);
    for r in rows.iter_mut() {
        while let Some((new, name)) = power_limits::opened(r, &now, params) {
            *r = new;
            uses.push(name);
            changed = true;
        }
    }
    changed |= one_line(&mut now, rows);
    changed |= tables(&mut now, rows, params);
    changed |= claims(&mut now, rows);
    changed |= runs(&mut now, rows);
    // 順序統計量: 宣言の行は、並びに直した後の文で見る
    let all: Vec<String> = now.iter().cloned().chain(rows.iter().cloned()).collect();
    let lines: Vec<&str> = all.iter().map(String::as_str).collect();
    for l in now.iter_mut().chain(rows.iter_mut()) {
        if let Some(new) = ranks::written(l, &lines) {
            *l = new;
            changed = true;
        }
    }
    (changed || rows.iter().zip(&before).any(|(a, b)| a != b)).then(|| Opened { src: now.join("\n"), notes, uses })
}

/// 命令の名前と、波括弧の名前をまたいで、文の全部を 1 か所ずつ直す
fn replaced(text: &str, f: &dyn Fn(&[char], usize) -> Option<(String, usize)>) -> Option<String> {
    let c: Vec<char> = text.chars().collect();
    let (mut out, mut k, mut changed) = (String::new(), 0, false);
    while k < c.len() {
        match f(&c, k) {
            Some((new, next)) => {
                out.push_str(&new);
                (k, changed) = (next, true);
            }
            None => {
                out.push(c[k]);
                k += 1;
            }
        }
    }
    changed.then_some(out)
}

/// 文の中の、大文字で始まる名前
pub(super) fn names_of(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|t| t.starts_with(char::is_uppercase)).map(String::from).collect()
}

/// 確率の行の書き方: $\Phi(z)$（標準正規分布の分布関数）・$X\sim\Gamma(3,2)$・$\bar X=\frac1n\sum X_k$ と決めた $\bar X$
fn shorthand(now: &mut [String], rows: &mut [String], notes: &mut Vec<String>) -> bool {
    let any = |t: &str| now.iter().chain(rows.iter()).any(|l| l.contains(t));
    let defined = |n: &str| now.iter().any(|l| crate::parser::assigns(l, n) || crate::parser::definition_head(l).is_some_and(|h| h.0 == n));
    let phi = any("{Phi} (") && !defined("Phi") && any("∼");
    let gamma = any("∼ gamma (");
    // X̄ を決めた行（右辺が X の式。D̄=2 は、並び D の平均の等式）と、代わりの名前
    // 上線の付いた集合の文 Ā=A⇔∂A⊆A・Ā=A∪∂A は、平均ではない
    let sets = |r: &str, n: &str| r.trim() == n || r.contains(['⇔', '⇒', '∪', '∩', '∖', '⊆', '⊂', '∅', '∂', '∧', '∨']) || r.contains("^(c)") || r.contains("@interior") || r.contains("@cl(");
    let own = |r: &str, n: &str| !sets(r, n) && (r.contains(&format!("{n}_")) || crate::textbook::index_rows::has_letter(r, n));
    let bars: Vec<String> = now.iter().chain(rows.iter()).filter_map(|l| l.trim().strip_prefix("conj(")?.split_once(") =").filter(|(n, r)| own(r, n.trim()) && !defined(n.trim())).map(|(n, _)| n.trim().to_string())).filter(|n| n.chars().count() == 1 && n.starts_with(char::is_uppercase)).collect();
    let mut free = ["M", "S", "Q", "R", "U", "H"].into_iter().filter(|n| !now.iter().chain(rows.iter()).any(|l| crate::textbook::index_rows::has_letter(l, n)));
    let mut named: BTreeMap<String, &str> = BTreeMap::new();
    for b in bars {
        if !named.contains_key(&b) {
            if let Some(f) = free.next() {
                named.insert(b, f);
            }
        }
    }
    // 乱数 W の W(W − 1) は積（W だけなら、ランベルトの W 関数の名前）
    let lambert = now.iter().chain(rows.iter()).any(|l| l.split_once('∼').is_some_and(|(h, _)| names_of(h).iter().any(|n| n == "W")));
    if !phi && !gamma && !lambert && named.is_empty() {
        return false;
    }
    let shown: Vec<String> = named.iter().map(|(b, m)| format!("{b} の標本平均 {b}̄ は、計算の中では {m} と書きます")).collect();
    if rows.iter().any(|r| r.contains("conj(")) {
        notes.extend(shown);
    }
    if phi && rows.iter().any(|r| r.contains("{Phi} (")) {
        notes.push("Φ は、標準正規分布の分布関数".into());
    }
    let fix = |c: &[char], k: usize| -> Option<(String, usize)> {
        if phi && starts(c, k, "{Phi} (") {
            let end = matching(c, k + 6)?;
            let inner: String = c[k + 7..end].iter().collect();
            return Some((format!("((1+ erf(({inner})/( sqrt(2))))/(2))"), end + 1));
        }
        if lambert && starts(c, k, "W(") && !(k > 0 && (c[k - 1].is_alphanumeric() || matches!(c[k - 1], '_' | '{'))) {
            return Some(("W*(".into(), k + 2));
        }
        if gamma && starts(c, k, "∼ gamma (") {
            return Some(("∼ {Gamma} (".into(), k + 9));
        }
        if starts(c, k, "conj(") && !(k > 0 && c[k - 1].is_alphanumeric()) {
            let end = matching(c, k + 4)?;
            let inner: String = c[k + 5..end].iter().collect();
            let to = named.get(inner.trim())?;
            // 定義の頭 `conj(X) =` は、名前のすぐ後に =
            let next = if c.get(end + 1) == Some(&' ') && c.get(end + 2) == Some(&'=') { end + 2 } else { end + 1 };
            return Some((to.to_string(), next));
        }
        None
    };
    apply(now, rows, &fix)
}

pub(super) fn starts(c: &[char], k: usize, t: &str) -> bool {
    t.chars().enumerate().all(|(j, x)| c.get(k + j) == Some(&x))
}

// ---------------------------------------------------------------------------
// 数の並び
// ---------------------------------------------------------------------------

/// 定常分布を $\pi=\begin{pmatrix}\frac25&\frac35\end{pmatrix}$ と決めた一覧の π は、円周率でなく、その行列・組
fn letter_pi(now: &mut [String], rows: &mut [String], params: &Params, notes: &mut Vec<String>) -> bool {
    let vector = |l: &String| {
        let Some(right) = l.trim().strip_prefix("pi").and_then(|r| r.trim_start().strip_prefix('=')).map(str::trim) else { return false };
        let c: Vec<char> = right.chars().collect();
        let whole = matching(&c, 0) == Some(c.len().saturating_sub(1));
        // 0 から 1 の数を 2 つ以上並べた行だけ（2 行の π は置換、(2,3,1) は並べ替え）
        let inner: String = c.get(1..c.len().saturating_sub(1)).unwrap_or_default().iter().collect();
        let share = |t: &str| crate::equation::eval_constant_with(t, params).is_ok_and(|v| (0.0..=1.0).contains(&v.0));
        whole && right.starts_with(['⟦', '(']) && split_outside(&inner, ',').is_some_and(|v| v.len() > 1 && v.iter().all(|a| share(&a.text)))
    };
    if !now.iter().chain(rows.iter()).any(vector) {
        return false;
    }
    // 一覧で使っていない文字
    let free = |n: &&str| !now.iter().chain(rows.iter()).any(|l| crate::textbook::index_rows::has_letter(l, n));
    let Some(name) = ["p", "q", "r", "s", "w", "m", "h"].into_iter().find(free) else { return false };
    let word = |c: Option<&char>| c.is_some_and(|c| c.is_alphanumeric() || matches!(c, '@'));
    let fix = |c: &[char], k: usize| -> Option<(String, usize)> {
        if starts(c, k, "{pi}") {
            return Some((name.to_string(), k + 4));
        }
        (starts(c, k, "pi") && !word(k.checked_sub(1).and_then(|k| c.get(k))) && !word(c.get(k + 2))).then(|| (name.to_string(), k + 2))
    };
    // 2πr のような、行列の無い行の π は円周率のまま
    let names: Vec<String> = now.iter().chain(rows.iter()).filter_map(|l| l.split_once('=')).filter(|(_, r)| r.trim().starts_with('⟦')).map(|(n, _)| n.trim().to_string()).collect();
    let about = |l: &String| vector(l) || l.contains("{pi}_") || names.iter().any(|n| n != "pi" && crate::textbook::index_rows::has_letter(l, n));
    let change = |l: &mut String| {
        let Some(new) = replaced(l, &fix).filter(|_| about(l)) else { return false };
        // 定義の頭は、名前のすぐ後に =
        *l = if vector(l) { new.replacen(&format!("{name} ="), &format!("{name}="), 1) } else { new };
        true
    };
    let told = rows.iter_mut().fold(false, |t, l| change(l) || t);
    let any = now.iter_mut().fold(told, |t, l| change(l) || t);
    if told {
        notes.push(format!("π は、一覧で決めた行列・組として読みました（円周率ではありません。計算の中の名前は {name}）"));
    }
    any
}

/// 密度の行 $f_T(x)=\frac2{x^3}\ (x\ge1)$ の引数の文字が、乱数の名前と違うとき: ほかの行が $E[T]$・$P(T\le2)$ と使っていれば、引数を t に
fn densities(now: &mut [String], rows: &mut [String]) -> bool {
    let mut changed = false;
    for k in 0..now.len() {
        let head = |l: &str| -> Option<(String, String, String)> {
            let kind = ['f', 'p', 'F'].into_iter().find(|c| l.starts_with(&format!("{c}_(")))?;
            let c: Vec<char> = l.chars().collect();
            let close = matching(&c, 2)?;
            let name: String = c[3..close].iter().collect();
            let end = matching(&c, close + 1)?;
            let letter: String = c[close + 2..end].iter().collect();
            let one = |t: &str, up: bool| t.chars().count() == 1 && t.chars().all(|c| c.is_alphabetic() && c.is_uppercase() == up);
            let body: String = c[end + 1..].iter().collect();
            (one(&name, true) && one(&letter, false) && !matches!(name.as_str(), "X" | "Y" | "Z" | "W") && name.to_lowercase() != letter && body.starts_with('=')).then(|| (format!("{kind}_({name})"), letter, body))
        };
        let Some((start, letter, body)) = head(&now[k]) else { continue };
        let name = start[3..start.len() - 1].to_string();
        let to = name.to_lowercase();
        let asked = |l: &String| {
            let c: Vec<char> = l.chars().collect();
            ["E[", "V[", "@mean(", "@var(", "@prob(", "{Var} (", "{median} (", "{quantile} (", "{std} (", "sigma("].iter().any(|h| {
                (0..c.len()).any(|j| starts(&c, j, h) && matching(&c, j + h.chars().count() - 1).is_some_and(|e| crate::textbook::index_rows::has_letter(&c[j + h.chars().count()..e].iter().collect::<String>(), &name)))
            })
        };
        if matches!(to.as_str(), "e" | "i") || crate::textbook::index_rows::has_letter(&body, &to) || now.iter().chain(rows.iter()).any(|l| l.contains('∼')) || !now.iter().chain(rows.iter()).any(asked) {
            continue;
        }
        let fix = |c: &[char], j: usize| -> Option<(String, usize)> {
            let word = |c: Option<&char>| c.is_some_and(|c| c.is_alphabetic() || matches!(c, '@' | '{'));
            let one = letter.chars().next()?;
            (c[j] == one && !word(j.checked_sub(1).and_then(|j| c.get(j))) && !c.get(j + 1).is_some_and(|c| c.is_alphabetic() && *c != ' ' && !c.is_uppercase() && *c != one)).then(|| (to.clone(), j + 1))
        };
        if let Some(body) = replaced(&body, &fix) {
            let new = format!("{start}({to}){body}");
            let old = std::mem::replace(&mut now[k], new.clone());
            rows.iter_mut().filter(|r| r.trim() == old.trim()).for_each(|r| *r = new.clone());
            changed = true;
        }
    }
    changed
}

/// 数の並びの行 `L=[1,2,4]` の、名前と要素
fn numbers(line: &str) -> Option<(String, Vec<String>)> {
    let (name, body) = line.split_once('=')?;
    let name = name.trim();
    if name.is_empty() || !name.chars().next()?.is_alphabetic() || name.contains(['(', ' ', ',']) {
        return None;
    }
    let inner = body.trim().strip_prefix('[')?.strip_suffix(']')?;
    let items: Vec<String> = split_outside(inner, ',')?.into_iter().map(|a| a.text).collect();
    // 数だけ（点の並び・範囲・文字の入った並びは、今までの道）
    items.iter().all(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit() || "+-*/^(). ".contains(c))).then(|| (name.into(), items))
}

/// 数の並びの $\bar L$・$\max L$・$\min L$・$\rho(L,M)$
fn lists(now: &mut [String], rows: &mut [String]) -> bool {
    let lists: BTreeMap<String, Vec<String>> = now.iter().filter_map(|l| numbers(l)).collect_tree();
    if lists.is_empty() {
        return false;
    }
    let defined = |n: &str| now.iter().any(|l| crate::parser::assigns(l, n) || crate::parser::definition_head(l).is_some_and(|h| h.0 == n));
    let corr = !["rho", "Cov", "Corr"].iter().any(|n| defined(n));
    let (sigma, r) = (!defined("sigma"), !defined("r"));
    let fix = |c: &[char], k: usize| -> Option<(String, usize)> {
        let inner = |head: &str| -> Option<(String, usize)> {
            let mut open = k + head.chars().count();
            while c.get(open) == Some(&' ') {
                open += 1;
            }
            if !starts(c, k, head) || c.get(open) != Some(&'(') {
                return None;
            }
            let end = matching(c, open)?;
            Some((c[open + 1..end].iter().collect::<String>().trim().to_string(), end + 1))
        };
        let own = |t: &str| lists.get(t.trim().trim_start_matches('(').trim_end_matches(')'));
        if k > 0 && (c[k - 1].is_alphabetic() || matches!(c[k - 1], '@' | '{' | '_')) {
            return None;
        }
        // 標準偏差 σ(L)・σ_L
        if sigma {
            if let Some((t, end)) = inner("sigma").or_else(|| inner("{sigma}")) {
                return own(&t).map(|_| (format!(" {{std}} ({t})"), end));
            }
            if let Some((l, _)) = lists.iter().find(|(l, _)| starts(c, k, &format!("{{sigma_{l}}}"))) {
                return Some((format!(" {{std}} ({l})"), k + 8 + l.chars().count()));
            }
        }
        // 相関係数 r_{AB}
        if r && starts(c, k, "r_(") {
            let end = matching(c, k + 2)?;
            let t: Vec<String> = c[k + 3..end].iter().filter(|c| **c != ' ' && **c != ',').map(char::to_string).collect();
            return (t.len() == 2 && t.iter().all(|n| lists.contains_key(n)) && c.get(end + 1) != Some(&'(')).then(|| (format!(" @corr({},{})", t[0], t[1]), end + 1));
        }
        if let Some((t, end)) = inner("conj") {
            // 座標の名前の並び x=[1,2,3] の x̄ は、`textbook/short_rows/data_lists.rs` が番号の付いた数として読む
            return own(&t).filter(|_| crate::equation::coord_index(t.trim()).is_none()).map(|_| (format!("@mean({t})"), end));
        }
        for (head, name) in [("@maxof", "max"), ("@minof", "min")] {
            if let Some((t, end)) = inner(head) {
                let v = own(&t)?;
                return Some((v.iter().skip(1).fold(format!("({})", v[0]), |a, b| format!("{name}({a},{b})")), end));
            }
        }
        if corr {
            for (head, name) in [("rho", "corr"), ("{rho}", "corr"), ("{Cov}", "cov"), ("{Corr}", "corr")] {
                if let Some((t, end)) = inner(head) {
                    let pair = split_outside(&t, ',')?;
                    return (pair.len() == 2 && pair.iter().all(|a| lists.contains_key(&a.text))).then(|| (format!(" @{name}({t})"), end));
                }
            }
        }
        None
    };
    apply(now, rows, &fix)
}

fn apply(now: &mut [String], rows: &mut [String], fix: &dyn Fn(&[char], usize) -> Option<(String, usize)>) -> bool {
    let mut changed = false;
    for l in now.iter_mut().chain(rows.iter_mut()) {
        if let Some(new) = replaced(l, fix) {
            *l = new;
            changed = true;
        }
    }
    changed
}

/// 行列を返す命令の成分 `{absorb} @submat(T,2,1)`・`{stationary} @falling(T,1)`
fn parts(now: &mut [String], rows: &mut [String]) -> bool {
    if !now.iter().chain(rows.iter()).any(|l| l.contains("} @submat(") || l.contains("} @falling(")) {
        return false;
    }
    let fix = |c: &[char], k: usize| -> Option<(String, usize)> {
        let name = ["absorbtime", "absorb", "stationary", "pinv", "forward", "posterior"].into_iter().find(|n| starts(c, k, &format!("{{{n}}} @")))?;
        let from = k + name.len() + 3;
        let head = ["@submat", "@falling"].into_iter().find(|h| starts(c, from, h))?;
        let open = from + head.len();
        let end = matching(c, open)?;
        let inner: String = c[open + 1..end].iter().collect();
        let args: Vec<String> = split_outside(&inner, ',')?.into_iter().map(|a| a.text).collect();
        let vector = matches!(name, "absorbtime" | "stationary");
        match (args.as_slice(), vector) {
            // 並びは縦 1 列の行列とみて取り出す
            ([m, i], true) => Some((format!("@submat(⟦{{{name}}}({m})⟧,{i},1)"), end + 1)),
            ([m, i, j], false) => Some((format!("@submat({{{name}}}({m}),{i},{j})"), end + 1)),
            _ => None,
        }
    };
    apply(now, rows, &fix)
}

// ---------------------------------------------------------------------------
// 確率を 1 つずつ書いた表
// ---------------------------------------------------------------------------

/// `@prob(@cases(1,(X=0)∧(Y=1);0)) =((1)/(8))` の、名前・値・確率の文
struct Cell {
    names: Vec<String>,
    at: Vec<String>,
    p: String,
}

fn plain_number(t: &str) -> bool {
    !t.is_empty() && t.chars().all(|c| c.is_ascii_digit() || "+-*/^(). ".contains(c))
}

fn cell(line: &str) -> Option<Cell> {
    let rest = line.trim().strip_prefix("@prob(@cases(1,")?;
    let (inside, right) = rest.split_once(";0))")?;
    let p = right.trim_start().strip_prefix('=')?.trim().to_string();
    if !plain_number(&p) {
        return None;
    }
    let (mut names, mut at) = (Vec::new(), Vec::new());
    for t in split_outside(inside, '∧')? {
        let t = t.text;
        let t = if t.starts_with('(') && t.ends_with(')') { &t[1..t.len() - 1] } else { t.as_str() };
        let (n, v) = t.split_once('=')?;
        let n = n.trim();
        let capital = n.chars().next().is_some_and(char::is_uppercase) && n.chars().skip(1).all(|c| c.is_ascii_digit() || c == '_');
        if !capital || !plain_number(v.trim()) || names.iter().any(|m| m == n) {
            return None;
        }
        names.push(n.to_string());
        at.push(v.trim().to_string());
    }
    Some(Cell { names, at, p })
}

/// 1 行に並べて書いた表 $P(X=1)=\frac15,\ P(X=2)=\frac45$ を、1 つずつの行に。自分の行は、分布 1 つの行に
fn one_line(now: &mut Vec<String>, rows: &mut [String]) -> bool {
    let split = |l: &String| -> Option<Vec<String>> {
        if l.matches("@prob(").count() < 2 {
            return None;
        }
        let v: Vec<String> = split_outside(l, ',')?.into_iter().map(|a| a.text).collect();
        let names: Vec<Vec<String>> = v.iter().map(|t| cell(t).map(|c| c.names)).collect::<Option<_>>()?;
        names.iter().all(|n| *n == names[0]).then_some(v)
    };
    let mut changed = false;
    for r in rows.iter_mut() {
        let Some(v) = split(r) else { continue };
        now.retain(|l| l.trim() != r.trim());
        let cells: Vec<Cell> = v.iter().filter_map(|t| cell(t)).collect();
        let names = &cells[0].names;
        let letters: Vec<String> = names.iter().map(|n| n.to_lowercase()).collect();
        let cases: Vec<String> = cells.iter().map(|c| format!("{},{}", c.p, letters.iter().zip(&c.at).map(|(l, v)| format!("{l}={v}")).collect::<Vec<_>>().join(","))).collect();
        let lists: Vec<String> = letters.iter().enumerate().map(|(k, l)| {
            let mut v: Vec<&str> = Vec::new();
            cells.iter().for_each(|c| if !v.contains(&c.at[k].as_str()) { v.push(&c.at[k]) });
            format!("{l}=[{}]", v.join(","))
        }).collect();
        *r = format!("p_({})({})= @cases({};0), {}", names.join(","), letters.join(","), cases.join(";"), lists.join(", "));
        changed = true;
    }
    let lines: Vec<String> = now.iter().flat_map(|l| split(l).unwrap_or_else(|| vec![l.clone()])).collect();
    if lines.len() != now.len() {
        *now = lines;
        changed = true;
    }
    changed
}

/// 同じ名前の組の確率の表を、同時分布 1 つの行に
fn tables(now: &mut Vec<String>, rows: &mut [String], params: &Params) -> bool {
    // 画面は、表の行には自分の行も含めた一覧を渡す
    let own: Vec<Option<Cell>> = rows.iter().map(|l| if now.iter().any(|n| n.trim() == l.trim()) { None } else { cell(l) }).collect();
    let inside: Vec<bool> = rows.iter().map(|l| cell(l).is_some() && now.iter().any(|n| n.trim() == l.trim())).collect();
    let cells: Vec<Option<Cell>> = now.iter().map(|l| cell(l)).collect();
    if cells.iter().chain(&own).flatten().count() < 2 {
        return false;
    }
    let mut groups: Vec<Vec<String>> = Vec::new();
    for c in cells.iter().chain(&own).flatten() {
        let mut key = c.names.clone();
        key.sort();
        if !groups.contains(&key) {
            groups.push(key);
        }
    }
    // 名前の多い組から（X, Y の表があれば、P(X=1)=3/7 は確かめる等式）
    groups.sort_by_key(|g| std::cmp::Reverse(g.len()));
    let mut changed = false;
    let mut done: Vec<String> = Vec::new();
    for g in groups {
        let sorted = |c: &Cell| {
            let mut k = c.names.clone();
            k.sort();
            k == g
        };
        let outside = |n: &String| params.contains_key(&unwritten(n)) || now.iter().chain(rows.iter()).any(|l| crate::parser::assigns(l, &unwritten(n)) || l.split_once('∼').is_some_and(|(a, _)| a.split(['(', ')', ',', ' ']).any(|t| t == n)) || l.contains(&format!("_({n})(")) && l.contains('='));
        if g.iter().any(|n| done.contains(n) || outside(n)) {
            continue;
        }
        let of = |c: &Cell| -> Option<(Vec<f64>, Vec<String>, f64, String)> {
            let at: Vec<String> = g.iter().map(|n| c.names.iter().position(|m| m == n).map(|k| c.at[k].clone())).collect::<Option<_>>()?;
            let value = |t: &str| crate::equation::eval_constant_with(t, params).ok().map(|v| v.0);
            Some((at.iter().map(|t| value(t)).collect::<Option<_>>()?, at, value(&c.p)?, c.p.clone()))
        };
        let whole = |l: &[(Vec<f64>, Vec<String>, f64, String)]| (l.iter().map(|c| c.2).sum::<f64>() - 1.0).abs() < 1e-9;
        // 上から順に、確率の和が 1 になるまで。その後の行は、確かめる等式
        let mut list: Vec<(Vec<f64>, Vec<String>, f64, String)> = Vec::new();
        let mut part: Vec<String> = Vec::new();
        for (l, c) in now.iter().zip(&cells) {
            if let Some(c) = c.as_ref().filter(|c| sorted(c) && !whole(&list)).and_then(of) {
                list.push(c);
                part.push(l.trim().to_string());
            }
        }
        // 確率の和がもう 1 なら、自分の行は確かめる等式。1 でなければ、表の続き
        let full = whole(&list);
        if !full {
            list.extend(own.iter().flatten().filter(|c| sorted(c)).filter_map(of));
        }
        if list.len() < 2 || (1..list.len()).any(|k| list[..k].iter().any(|c| c.0 == list[k].0)) {
            continue;
        }
        // 名前 1 つの表は、分数の和にする今までの道（`generic/laws.rs`）が読む。そこで読めない問いだけ、分布の行に直す
        if g.len() == 1 {
            let asks = |r: &String| ["∣", ";0),@cases(1,", "quantile", "median", "iqr", "sigma", "{Cov}", "{Corr}", "rho", "F_(", "p_("].iter().any(|m| r.contains(m)) && crate::textbook::index_rows::has_letter(r, &g[0]);
            if !whole(&list) || !rows.iter().any(asks) {
                continue;
            }
        }
        let letters: Vec<String> = g.iter().map(|n| n.to_lowercase()).collect();
        let cases: Vec<String> = list.iter().map(|(_, at, _, p)| format!("{p},{}", letters.iter().zip(at).map(|(l, v)| format!("{l}={v}")).collect::<Vec<_>>().join(","))).collect();
        let values: Vec<String> = (0..g.len()).map(|k| {
            let mut v: Vec<(f64, &String)> = Vec::new();
            for c in &list {
                if !v.iter().any(|w| w.0 == c.0[k]) {
                    v.push((c.0[k], &c.1[k]));
                }
            }
            v.sort_by(fieldnum::sorts::by_first);
            format!("{}=[{}]", letters[k], v.iter().map(|w| w.1.as_str()).collect::<Vec<_>>().join(","))
        }).collect();
        let law = format!("p_({})({})= @cases({};0), {}", g.join(","), letters.join(","), cases.join(";"), values.join(", "));
        let mut first = true;
        let mut k = 0;
        now.retain_mut(|l| {
            let mine = cells[k].as_ref().is_some_and(sorted);
            k += 1;
            if !mine {
                return true;
            }
            *l = law.clone();
            std::mem::take(&mut first)
        });
        for (r, _) in rows.iter_mut().zip(&inside).filter(|(_, i)| **i) {
            if cell(r).as_ref().is_some_and(sorted) && part.iter().any(|p| p == r.trim()) {
                *r = law.clone();
                now.retain(|l| *l != law);
            }
        }
        if !full {
            let mut told = false;
            for (r, _) in rows.iter_mut().zip(&own).filter(|(_, c)| c.as_ref().is_some_and(sorted)) {
                *r = law.clone();
                told = true;
            }
            if told {
                now.retain(|l| *l != law);
            }
        }
        done.extend(g);
        changed = true;
        // 番号がずれるので、組は 1 つずつ（ほかの組は次の回で）
        tables(now, rows, params);
        break;
    }
    changed
}

/// 別の行 `Z=X+Y` で決めた量の `Z∼N(0,2)` は、宣言でなく、分布の主張（括弧を付けて、宣言と読まない）
fn claims(now: &mut Vec<String>, rows: &mut [String]) -> bool {
    let all: Vec<String> = now.iter().chain(rows.iter()).cloned().collect();
    let claim = |l: &String| -> Option<String> {
        let (left, right) = l.split_once('∼')?;
        let name = left.trim();
        let made = laws::read(right.trim()).is_some() && named(name).is_some_and(|n| n.1.is_empty()) && all.iter().any(|o| o != l && o.split_once('=').is_some_and(|(a, b)| a.trim() == name && b.chars().any(char::is_uppercase)));
        made.then(|| format!("({name})∼{right}"))
    };
    let before = now.len();
    now.retain(|l| claim(l).is_none());
    let mut changed = now.len() != before;
    for r in rows.iter_mut() {
        if let Some(new) = claim(r) {
            *r = new;
            changed = true;
        }
    }
    changed
}

/// 1 つずつ名前を並べた宣言 `X_1,X_2,X_3∼…` を、番号の動く `X_(k)` を使う行があるときだけ、並び `X_1,…,X_(3)∼…` に
fn runs(now: &mut [String], rows: &mut [String]) -> bool {
    let mut changed = false;
    for k in 0..now.len() + rows.len() {
        let line = if k < now.len() { now[k].clone() } else { rows[k - now.len()].clone() };
        let Some((left, right)) = line.split_once('∼') else { continue };
        let Some(items) = split_outside(left, ',') else { continue };
        let Some((h, _)) = items.first().and_then(|a| a.text.split_once('_')) else { continue };
        let h = h.to_string();
        if items.len() < 2 || h.chars().count() != 1 || !items.iter().enumerate().all(|(j, a)| a.text == format!("{h}_{}", j + 1)) {
            continue;
        }
        let moving = |l: &String| {
            let c: Vec<char> = l.chars().collect();
            (0..c.len()).any(|j| starts(&c, j, &format!("{h}_(")) && c.get(j + 3).is_some_and(|c| c.is_alphabetic()))
        };
        if !now.iter().chain(rows.iter()).any(moving) {
            continue;
        }
        let new = format!("{h}_1,…,{h}_({})∼{right}", items.len());
        if k < now.len() { now[k] = new } else { let at = k - now.len(); rows[at] = new }
        changed = true;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(src: &[&str], row: &str) -> (Vec<String>, String) {
        let mut rows = [row.to_string()];
        let out = open(&src.join("\n"), &mut rows, &Params::new());
        (out.map_or_else(|| src.iter().map(|s| s.to_string()).collect(), |o| o.src.lines().map(String::from).collect()), rows[0].clone())
    }

    #[test]
    fn numbers_in_a_list() {
        assert_eq!(read(&["L=[1,2,5]"], "@sum(i,1,3) (L_(i)- conj(L) )^(2)").1, "@sum(i,1,3) (L_(i)- @mean(L) )^(2)");
        assert_eq!(read(&["L=[1,2,5]"], "@maxof(L) - @minof(L)").1, "max(max((1),2),5) - min(min((1),2),5)");
        assert_eq!(read(&["L=[1,2]", "M=[3,5]"], " rho (L,M)").1.trim(), "@corr(L,M)");
        // 複素数の共役・集合の最大は、そのまま
        assert_eq!(read(&["z=1+i"], " conj(z) ").1, " conj(z) ");
    }

    #[test]
    fn tables_of_a_pair() {
        let c = |x: i32, y: i32, p: &str| format!("@prob(@cases(1,(X={x})∧(Y={y});0)) ={p}");
        let all = [c(0, 0, "1/4"), c(0, 1, "1/4"), c(1, 0, "1/2")];
        let lines: Vec<&str> = all.iter().map(String::as_str).collect();
        let (src, row) = read(&lines, "E[XY]");
        assert_eq!(src, ["p_(X,Y)(x,y)= @cases(1/4,x=0,y=0;1/4,x=0,y=1;1/2,x=1,y=0;0), x=[0,1], y=[0,1]"]);
        assert_eq!(row, "E[XY]");
        // 表の最後の行も、同じ分布の行
        assert_eq!(read(&lines[..2], lines[2]).1, src[0]);
        assert_eq!(read(&lines, lines[1]), (Vec::new(), src[0].clone()));
        // 確率の和が 1 の表の後の行は、確かめる等式のまま
        assert_eq!(read(&lines, "@prob(@cases(1,X=1;0)) =1/2").1, "@prob(@cases(1,X=1;0)) =1/2");
    }

    #[test]
    fn names_with_moving_numbers() {
        assert_eq!(read(&["X_1,X_2,X_3∼U(0,1)"], "@sum(k,1,3) X_(k)").0, ["X_1,…,X_(3)∼U(0,1)"]);
        assert_eq!(read(&["X_1,X_2∼U(0,1)"], "X_1+X_2").0, ["X_1,X_2∼U(0,1)"]);
        assert_eq!(read(&["X_1,…,X_(5)∼U(0,1)"], "E[X_((2))]").1, "E[ @ranked(2,X)]");
        assert_eq!(read(&["X_1,X_2∼U(0,1)"], "E[X_((2))]").1, "E[ @ranked(2,X_1,X_2)]");
        assert_eq!(read(&["a_(n)=n"], "a_((2))").1, "a_((2))");
    }
}
