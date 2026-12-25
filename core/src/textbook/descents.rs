//! 商の写像 $q(x)=[x]$ と、商の上の写像 $\bar f([x])=f(x)$（文書 42 の ST7）。
//!
//! - $q(x)=[x]_{\sim}$（下付きが無ければ、一覧に商 $X/{\sim}$ があるとき）は、値が類の写像。使う所の $q(e)$ を $[e]_{\sim}$ にするので、
//!   $q(1)=q(4)$・$q(2)\in X/{\sim}$ は類の道が答える。商の行が無ければ、$q(x)=[x]$ は床関数のまま
//! - $\bar f([x])=f(x)$ の行は、**代表元の選び方によらないか**、つまり $\forall x\,\forall y\,(x\sim y\Rightarrow f(x)=f(y))$ の真偽を答える
//!   （値が類 $[x^2]$ なら $x^2\sim y^2$）。関係が差で決まる（$x-y\in L\mathbb Z$）なら、同じ意味の $\forall x\,\forall k\in\mathbb Z\ f(x)=f(x+Lk)$ も使う
//! - ほかの行の $\bar f([2])$ は $f(2)$。ただし、代表元によらないと確かめてから（`views/quotient/descents.rs`）

use std::cell::RefCell;

use super::classes::{brackets, tuple};
use super::memberships::{point_of, sides};
use super::{Read, Sheet};
use crate::views::quotient::{FINITE, PROJECTION};
use crate::views::set_of_sets::{matching, name_of, split};

/// 商の上の写像の行 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Descent {
    /// 見せる左辺 `f̄([x])` と右辺
    pub left: String,
    /// 代表元の文字（組なら成分ごと）と、値の文
    pub vars: Vec<String>,
    pub body: String,
    /// 値が類 $[e]$ なら真（`body` は e）
    pub class: bool,
    pub set: Option<String>,
    pub rel: String,
    /// 調べる文と、差で書いた同じ意味の文
    pub sentence: String,
    pub shifted: Option<String>,
}

thread_local! {
    /// 書き直した行の文と、その写像
    static ROWS: RefCell<Vec<(String, Descent)>> = const { RefCell::new(Vec::new()) };
    /// これから読む行の中で値を使った写像
    static REQUIRED: RefCell<Vec<Descent>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn forget() {
    ROWS.with(|r| r.borrow_mut().clear());
    REQUIRED.with(|r| r.borrow_mut().clear());
}

/// 行の文が、写像の行を書き直したものなら、その写像
pub(crate) fn of(line: &str) -> Option<Descent> {
    ROWS.with(|r| r.borrow().iter().find(|x| x.0 == line.trim()).map(|x| x.1.clone()))
}

/// 書き直しの後の文でも引けるように
pub(super) fn follow(from: &str, to: &str) {
    if let Some(d) = of(from) {
        ROWS.with(|r| r.borrow_mut().push((to.trim().into(), d)));
    }
}

/// これから読む行で値を使った写像
pub(crate) fn required() -> Vec<Descent> {
    REQUIRED.with(|r| r.borrow().clone())
}

/// 一覧の商（台と関係）の、違うもの
fn quotients(sheet: &Sheet) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut put = |q: Option<(String, String)>| {
        if let Some(q) = q.filter(|q| !out.contains(q)) {
            out.push(q);
        }
    };
    for l in &sheet.lines {
        for (k, _) in l.match_indices(FINITE) {
            let open = k + FINITE.len() - 1;
            put(matching(&l[open..]).and_then(|e| sides(&l[k..=open + e], sheet)));
        }
        // 数の集合の商 ℤ/∼ だけの行・名前を付けた行
        let right = l.split_once('=').filter(|(h, _)| name_of(h).is_some()).map_or(l.as_str(), |p| p.1);
        if right.contains('/') && !right.contains(FINITE) {
            put(sides(right, sheet));
        }
    }
    out
}

/// 文字（組なら成分）
fn letters(inner: &str) -> Option<Vec<String>> {
    let parts: Vec<&str> = if tuple(inner).is_some() { split(&inner[1..inner.len() - 1], |c| c == ',') } else { vec![inner] };
    parts.iter().all(|p| p.chars().count() == 1 && p.starts_with(|c: char| c.is_alphabetic())).then(|| parts.iter().map(|p| p.to_string()).collect())
}

/// 行の頭 `f([x])=`・`conj(f)([x])=` の、名前・角括弧の中身・下付き・右辺
struct Head<'a> {
    name: String,
    inner: String,
    rel: Option<String>,
    body: &'a str,
}

fn head(line: &str) -> Option<Head<'_>> {
    let (left, body) = line.split_once('=')?;
    let left = left.trim();
    let b = brackets(left).into_iter().last()?;
    if left[b.to..].trim() != ")" || body.trim().is_empty() || body.contains(['=', '≠', '⇔', '∈']) {
        return None;
    }
    let name = left[..b.from].trim_end().strip_suffix('(')?.trim_end();
    let plain = |t: &str| !t.is_empty() && t.starts_with(|c: char| c.is_alphabetic() || c == '{') && t.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}')) && t != "abs";
    let over = name.strip_prefix("conj(").and_then(|t| t.strip_suffix(')')).is_some_and(plain);
    let (inner, rel) = point_of(&b);
    (plain(name) || over).then(|| Head { name: name.into(), inner, rel, body: body.trim() })
}

/// 見せる名前（`conj(f)` は f̄）
fn shown_name(name: &str) -> String {
    match name.strip_prefix("conj(").and_then(|t| t.strip_suffix(')')) {
        Some(n) => format!("{n}\u{304}"),
        None => crate::expand::pretty_name(name),
    }
}

/// 右辺の全体が類 1 つなら、その中身
fn class_value(body: &str, rel: &str) -> Option<String> {
    let all = brackets(body);
    let [b] = all.as_slice() else { return None };
    let (p, own) = point_of(b);
    (body[..b.from].trim().is_empty() && body[b.to..].trim().is_empty() && own.is_none_or(|o| o == rel)).then_some(p)
}

fn descent(line: &str, sheet: &Sheet) -> Result<Option<Descent>, String> {
    let Some(h) = head(line) else { return Ok(None) };
    let Some(vars) = letters(&h.inner).filter(|v| v.iter().all(|v| !sheet.params.contains_key(v))) else { return Ok(None) };
    let known: Vec<_> = sheet.lines.iter().filter(|l| l.contains('⇔')).filter_map(|l| crate::parser::relation_head(l)).filter(|r| !"≼≺≽≻".contains(r.0.as_str())).collect();
    let all = quotients(sheet);
    let (set, rel) = match (&h.rel, all.as_slice()) {
        (Some(r), _) => (all.iter().find(|q| q.1 == *r).map(|q| q.0.clone()), r.clone()),
        (None, [one]) => (Some(one.0.clone()), one.1.clone()),
        (None, many) => {
            let mut fits: Vec<&String> = known.iter().filter(|r| r.1.len() == vars.len()).map(|r| &r.0).collect();
            fits.dedup();
            match fits.as_slice() {
                [r] if many.is_empty() => (None, r.to_string()),
                [] => return Ok(None),
                _ => return Err(format!("商か関係が 2 つ以上あるので、[{}] がどれの類か決められません。[…]_{{{}}} のように、下付きで書いてください", h.inner, crate::relation::sign_text(fits[0]))),
            }
        }
    };
    let relation = known.iter().find(|r| r.0 == rel);
    // もう 1 つの代表元の文字
    let mut others: Vec<String> = Vec::new();
    for v in &vars {
        let free = |n: &str| !sheet.params.contains_key(n) && !crate::generic::uses(h.body, n) && !vars.iter().any(|v| v == n);
        let next = match v.as_str() {
            "x" if vars.len() == 1 && free("y") => "y".to_string(),
            _ => super::letter(sheet, &format!("{line}{}", others.concat())),
        };
        others.push(next);
    }
    let class = class_value(h.body, &rel);
    if class.is_none() && !brackets(h.body).is_empty() {
        return Err("商の上の写像の値は、f(x) のような式か、[x^2] のような類 1 つで書いてください".into());
    }
    let body = class.clone().unwrap_or_else(|| h.body.to_string());
    let names: Vec<&String> = vars.iter().collect();
    let at = |args: &[String]| crate::algebra::put(&body, &names, args).ok_or_else(|| "商の上の写像の右辺を読めません".to_string());
    let symbol = !rel.starts_with(char::is_alphanumeric);
    let point = |v: &[String]| if v.len() == 1 { v[0].clone() } else { format!("({})", v.join(",")) };
    let related = |a: &str, b: &str| if symbol { format!("({a}{rel}{b})") } else { format!("(({a},{b})∈{rel})") };
    let equal = |a: String, b: String| if class.is_some() { related(&format!("({a})"), &format!("({b})")) } else { format!("{a}={b}") };
    // 差で決まる関係の周期
    let form = relation.filter(|_| vars.len() == 1).and_then(|r| super::class_sums::of_difference(&r.1[0], &r.2[0], &r.3));
    let whole = form.as_deref().and_then(super::class_sums::modulus).map(|n| n.trim().to_string());
    let period = match (&whole, form.as_deref().and_then(|f| f.strip_prefix("0∈")).and_then(|f| f.strip_suffix('ℤ'))) {
        (_, Some(l)) => Some(if l.trim().is_empty() { "1".to_string() } else { l.trim().to_string() }),
        (Some(n), None) => Some(n.clone()),
        _ => None,
    };
    let integers = form.as_deref().is_some_and(|f| !f.starts_with("0∈")) && whole.is_some();
    let range = match &set {
        Some(s) => format!("∈({s})"),
        None if integers => "∈ℤ".into(),
        None => String::new(),
    };
    let mut sentence = String::new();
    if vars.len() == 1 {
        for v in vars.iter().chain(&others) {
            sentence.push_str(&format!("@forall({v}{range}) "));
        }
        sentence.push_str(&related(&vars[0], &others[0]));
    } else {
        for v in vars.iter().chain(&others) {
            sentence.push_str(&format!("@forall({v}) "));
        }
        let inside = set.as_ref().map(|s| format!("({}∈({s}))∧({}∈({s}))∧", point(&vars), point(&others))).unwrap_or_default();
        sentence.push_str(&format!("({inside}{})", related(&point(&vars), &point(&others))));
    }
    sentence.push_str(&format!("⇒{}", equal(at(&vars)?, at(&others)?)));
    let shifted = period.filter(|_| range.is_empty() || matches!(range.as_str(), "∈ℤ" | "∈(ℤ)" | "∈(ℝ)")).map(|l| -> Result<String, String> {
        let k = super::letter(sheet, line);
        let moved = at(&[format!("({}+({l})*{k})", vars[0])])?;
        Ok(format!("@forall({}{range}) @forall({k}∈ℤ) {}", vars[0], equal(at(&vars)?, moved)))
    });
    let shifted = shifted.transpose()?;
    let left = format!("{}([{}])", shown_name(&h.name), point(&vars).replace(',', ", "));
    Ok(Some(Descent { left, vars, body, class: class.is_some(), set, rel, sentence, shifted }))
}

/// $q(x)=[x]$ の行の、名前・台・関係
fn projection(line: &str, sheet: &Sheet) -> Option<(String, Option<String>, String)> {
    let (left, right) = line.split_once('=')?;
    let (name, arg) = left.trim().strip_suffix(')')?.split_once('(')?;
    let (name, arg) = (name.trim(), arg.trim());
    let one = !name.is_empty() && name.chars().all(char::is_alphanumeric) && name.starts_with(char::is_alphabetic) && arg.chars().count() == 1 && arg.starts_with(char::is_alphabetic);
    let all = brackets(right);
    let [b] = all.as_slice() else { return None };
    let (p, rel) = point_of(b);
    if !one || p != arg || !right[..b.from].trim().is_empty() || !right[b.to..].trim().is_empty() {
        return None;
    }
    let known = quotients(sheet);
    match (rel, known.as_slice()) {
        (Some(r), k) => {
            // 商の名前 [x]_M・関係でない下付きは、ちがう
            let relation = sheet.lines.iter().filter(|l| l.contains('⇔')).filter_map(|l| crate::parser::relation_head(l)).any(|h| h.0 == r) || super::pair_classes::pairs(&r, sheet).is_some();
            relation.then(|| (name.into(), k.iter().find(|q| q.1 == r).map(|q| q.0.clone()), r))
        }
        (None, [(s, r)]) => Some((name.into(), Some(s.clone()), r.clone())),
        _ => None,
    }
}

/// `名前(引数)` を `new(引数)` に
fn replaced(line: &str, name: &str, new: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let mut out = String::new();
    let mut from = 0;
    for (k, _) in line.match_indices(name) {
        let before = line[..k].chars().next_back();
        let rest = &line[k + name.len()..];
        let skip = rest.len() - rest.trim_start().len();
        if k < from || before.is_some_and(|c| c.is_alphanumeric() || "_@{".contains(c)) || !rest.trim_start().starts_with('(') {
            continue;
        }
        let Some(end) = matching(&rest[skip..]) else { continue };
        let Some(t) = new(rest[skip + 1..skip + end].trim()) else { continue };
        out.push_str(&line[from..k]);
        out.push_str(&t);
        from = k + name.len() + skip + end + 1;
    }
    (from > 0).then(|| out + &line[from..])
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let quick = |l: &str| l.contains(")=") && l.contains(['[', '@']) || l.contains(") =") && l.contains(['[', '@']);
    if !sheet.lines.iter().any(|l| quick(l)) || crate::parser::relation_head(line).is_some() {
        return Ok(None);
    }
    if quick(line) {
        if let Some((name, set, rel)) = projection(line, sheet) {
            let new = format!("{PROJECTION}{name},{},{rel})", set.as_deref().unwrap_or_default());
            super::depends(&new, vec![rel]);
            return Ok(Some(new));
        }
        if let Some(d) = descent(line, sheet)? {
            let sign = crate::relation::sign_text(&d.rel);
            notes.push(format!("{}{} が代表元の選び方によらないか（x {sign} y なら値が同じか）を調べました", super::OWN, d.left));
            let text = d.sentence.clone();
            super::depends(&text, vec![d.rel.clone()]);
            ROWS.with(|r| r.borrow_mut().push((text.clone(), d)));
            return Ok(Some(text));
        }
    }
    let mut out: Option<String> = None;
    for l in sheet.lines.iter().filter(|l| quick(l) && *l != line) {
        let Some((name, set, rel)) = projection(l, sheet) else { continue };
        let now = out.clone().unwrap_or_else(|| line.to_string());
        let whole = |a: &str| set.as_deref().is_some_and(|s| s == a);
        let new = replaced(&now, &name, &|a: &str| if whole(a) { Some(format!("({FINITE}{a},{rel}))")) } else { Some(format!("@class({a},{rel})")) });
        if let Some(t) = new {
            super::depends(&t, vec![name.clone()]);
            notes.push(format!("{}{name}(x) は、x の類 [x] です（関係 {}）", super::OWN, crate::relation::sign_text(&rel)));
            out = Some(t);
        }
    }
    Ok(out)
}

/// これから読む行の $\bar f([2])$ を、値 $f(2)$ に
pub(super) fn used(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if of(line).is_some() {
        return Ok(None);
    }
    let all: Vec<(String, Descent)> = ROWS.with(|r| r.borrow().iter().map(|x| x.1.clone()).filter_map(|d| Some((d.left.clone(), d))).collect());
    let mut out: Option<String> = None;
    for (left, d) in all {
        let shown = left.split("([").next().unwrap_or_default().to_string();
        // f̄ は conj(f)
        let name = match shown.strip_suffix('\u{304}') {
            Some(n) => format!("conj({n})"),
            None => shown.clone(),
        };
        let now = out.clone().unwrap_or_else(|| line.to_string());
        let names: Vec<&String> = d.vars.iter().collect();
        let value = |a: &str| -> Option<String> {
            let b = brackets(a);
            let [b] = b.as_slice() else { return None };
            if !a[..b.from].trim().is_empty() || !a[b.to..].trim().is_empty() {
                return None;
            }
            let p = point_of(b).0;
            let args: Vec<String> = if d.vars.len() > 1 && tuple(&p).is_some() { split(&p[1..p.len() - 1], |c| c == ',').iter().map(|t| format!("({t})")).collect() } else { vec![format!("({p})")] };
            let body = if args.len() == names.len() { crate::algebra::put(&d.body, &names, &args)? } else { return None };
            Some(if d.class { format!("@class({body},{})", d.rel) } else { format!("({body})") })
        };
        if let Some(t) = replaced(&now, &name, &value) {
            REQUIRED.with(|r| r.borrow_mut().push(d.clone()));
            // 値が類なら、相手の角括弧 g([2])=[1] も類
            let t = if d.class { super::classes::read(&t, sheet, &mut Vec::new())?.unwrap_or(t) } else { t };
            super::depends(&t, vec![d.rel.clone()]);
            notes.push(format!("{}{} は代表元の選び方によらないので、代表元の値で計算しました", super::OWN, d.left));
            out = Some(t);
        }
    }
    Ok(out)
}
