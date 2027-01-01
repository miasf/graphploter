//! どの可測集合でも成り立つかを聞く、測度の公式。集合 $A,B,\dots$・列 $A_n$・測度 $\mu$ を決める行が無いとき。
//!
//! | 書き方 | 決め方 |
//! |---|---|
//! | $\mu(A\cup B)\le\mu(A)+\mu(B)$・$A\subset B\Rightarrow\mu(A)\le\mu(B)$・$\mu(B\setminus A)=\mu(B)-\mu(A\cap B)$ | 集合を互いに重ならない部分に分け（[`super::chance::events::Space`]）、部分の測度 $m_i\ge0$ の 1 次式の係数を比べる |
//! | $\mu(\bigcup_nA_n)\le\sum_n\mu(A_n)$・$A_n\subset A_{n+1}$ の下の $\mu(\bigcup_nA_n)=\lim_n\mu(A_n)$ | $\mu(\bigcap)\le\mu(\liminf)\le\liminf\mu\le\limsup\mu$ と $\mu(\bigcup)\le\sum\mu$ の順（[`Limit`]）。等号は、列が重ならない・増える・減るとき |
//!
//! 測度の値は有限のときに計算する（$\mu(B)-\mu(A)$ のように引く式では、そのことを添える）。「偽」は、部分の測度を実際に決めた反例があるときだけ

use super::chance::events::{names, Space};
use super::chance::poly::{self, Frac, Poly};
use super::inner_products::{relation, told};
use super::{Read, Sheet};
use crate::exact::num::Rat;
use crate::views::set_of_sets::{bare, matching, split};

/// 測度と読む文字
pub(super) const MEASURES: [&str; 6] = ["mu", "{mu}", "nu", "{lambda}", "lambda", "m"];
const MOST: usize = 4;

/// 測度の記号 `mu (…)` を名前 `{hat_q0}` に替えた文と、中身の並び
pub(super) fn lifted(text: &str, name: &str, from: usize) -> Option<(String, Vec<String>)> {
    let (mut out, mut found, mut at) = (String::new(), Vec::new(), 0);
    while at < text.len() {
        let rest = &text[at..];
        let before = text[..at].chars().next_back();
        if let Some(after) = rest.strip_prefix(name).filter(|_| !before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '@'))) {
            let gap = after.len() - after.trim_start().len();
            if after[gap..].starts_with('(') {
                let end = matching(&after[gap..])?;
                out += &format!(" {{hat_q{}}} ", 9000 + from + found.len());
                found.push(after[gap + 1..gap + end].trim().to_string());
                at += name.len() + gap + end + 1;
                continue;
            }
        }
        let c = rest.chars().next()?;
        out.push(c);
        at += c.len_utf8();
    }
    Some((out, found))
}

/// 名前 `{hat_q9000+k}` の番号
pub(super) fn index(n: &str) -> Option<usize> {
    n.strip_prefix("hat_q")?.parse::<usize>().ok()?.checked_sub(9000)
}

/// 測度の名前（行の中で使っているもの 1 つだけ）
fn measure(t: &str, sheet: &Sheet) -> Option<&'static str> {
    let mut all = MEASURES.iter().copied().filter(|m| lifted(t, m, 0).is_some_and(|l| !l.1.is_empty()));
    let one = all.next()?;
    let plain = one.trim_matches(['{', '}']);
    (all.next().is_none() && !sheet.params.contains_key(plain) && !sheet.lines.iter().any(|l| l.trim() != t && decides(l, one))).then_some(one)
}

/// 測度 `m` を決める行 `mu=…`・`d mu=…`・`mu([a,b])=…`
fn decides(l: &str, m: &str) -> bool {
    let l = l.trim();
    let l = l.strip_prefix("d ").unwrap_or(l);
    l.strip_prefix(m).is_some_and(|r| {
        let r = r.trim_start();
        r.starts_with(['=', ':']) || r.starts_with('(') && matching(r).is_some_and(|e| r[e + 1..].trim_start().starts_with('=') && !names_of(&r[1..e]))
    })
}

/// 大文字の集合の式か
fn names_of(t: &str) -> bool {
    let mut v = Vec::new();
    names(t, &mut v);
    !v.is_empty() && !t.contains(['[', '⦃'])
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !MEASURES.iter().any(|m| t.contains(m)) || t.contains(['⦃', '⟦', '[', '∀', '∃', '∣', '×']) || t.contains("@forall") || t.contains("@lebint") || t.contains("@intset") {
        return Ok(None);
    }
    Ok(measure(t, sheet).and_then(|m| sequence(t, m, sheet, notes).or_else(|| finite(t, m, sheet, notes))))
}

/// 条件 $A\cap B=\emptyset$・$A\subset B$: 空になる部分
fn empty(text: &str) -> Option<String> {
    let t = bare(text);
    if let Some((l, r)) = t.split_once(['⊆', '⊂']) {
        return (!r.contains(['⊆', '⊂'])).then(|| format!("({l})∖({r})"));
    }
    if let Some((l, r)) = t.split_once(['⊇', '⊃']) {
        return (!r.contains(['⊇', '⊃'])).then(|| format!("({r})∖({l})"));
    }
    let (l, r) = t.split_once('=')?;
    (r.trim() == "∅" && l.contains('∩')).then(|| l.trim().to_string())
}

fn shown(t: &str) -> String {
    t.replace('⊆', "⊂").trim().to_string()
}

fn finite(t: &str, m: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let parts = split(t, |c| c == '⇒');
    let (given, last) = match parts.as_slice() {
        [c] => (Vec::new(), *c),
        [p, c] => (split(p, |c| c == ',' || c == '∧'), *c),
        _ => return None,
    };
    let (left, sign, right) = relation(bare(last))?;
    let (_, inside) = lifted(&format!("{left}={right}"), m, 0)?;
    if inside.is_empty() || inside.iter().any(|i| i.contains('_') || i.contains('@')) {
        return None;
    }
    let mut list = Vec::new();
    inside.iter().for_each(|i| names(i, &mut list));
    // 全体の集合 X
    let whole = list.iter().any(|n| n == "X") && !crate::derivatives::taken(sheet, "X");
    list.retain(|n| n != "X");
    list.sort();
    let taken = |n: &String| sheet.params.contains_key(n) || sheet.lines.iter().any(|l| l.trim() != t && l.split_once(['=', '∈', ':']).is_some_and(|(h, _)| crate::views::set_of_sets::name_of(h).as_ref() == Some(n)));
    if list.is_empty() && !whole && !inside.iter().all(|i| i == "∅") || list.len() > MOST || list.iter().any(taken) {
        return None;
    }
    let space = Space { names: &list };
    let set = |s: &str| {
        let s = s.replace('X', "{Omega}");
        space.set(&s)
    };
    let mut nothing = 0u32;
    let mut facts = Vec::new();
    // 測度の値の条件 μ(A)=0・μ(A)=μ(B)
    let mut equal: Vec<String> = Vec::new();
    for g in &given {
        facts.push(shown(g));
        if lifted(g, m, 0).is_some_and(|x| !x.1.is_empty()) {
            equal.push(g.trim().to_string());
            continue;
        }
        nothing |= set(&empty(g)?)?;
    }
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    for l in &sheet.lines[..end] {
        let Some(e) = empty(l).filter(|e| {
            let mut v = Vec::new();
            names(e, &mut v);
            !e.contains('_') && !v.is_empty() && v.iter().all(|n| list.contains(n))
        }) else {
            // 測度 0 の条件の行。ほかの値を与えた行 μ(A)=2 があれば、公式ではない
            let null = l.rsplit_once('=').is_some_and(|(_, r)| r.trim() == "0") && lifted(l, m, 0).is_some_and(|x| x.1.len() == 1 && names_of(&x.1[0]) && !x.1[0].contains('_'));
            if null {
                equal.push(l.trim().to_string());
                facts.push(shown(l));
                notes.push("上の行を条件にしました".into());
                continue;
            }
            if lifted(l, m, 0).is_some_and(|x| x.1.iter().any(|i| names_of(i))) {
                return None;
            }
            continue;
        };
        nothing |= set(&e)?;
        facts.push(shown(l));
        notes.push("上の行を条件にしました".into());
    }
    let count = 1usize << list.len();
    let letter = |a: usize| format!("m{a}");
    let weights: Vec<Poly> = (0..count).map(|a| if nothing >> a & 1 == 1 { Poly::num(Rat::ZERO) } else { Poly::var(&letter(a)) }).collect();
    let side = |t: &str| -> Option<Poly> {
        let (text, inside) = lifted(t, m, 0)?;
        let found: Vec<Poly> = inside.iter().map(|i| Some(space.sum(set(i)?, &weights))).collect::<Option<_>>()?;
        let Frac(p, q) = poly::read(&crate::parser::parse(&text).ok()?, &|n| index(n).and_then(|k| found.get(k)).map(|p| Frac::of(p.clone())))?;
        q.letters().is_empty().then(|| q.eval(&|_| None)).flatten().filter(|q| *q != Rat::ZERO).map(|q| p.scale(&(Rat::ONE / q)))
    };
    // 条件の等式: 係数の符号がそろっていれば、その部分は全部 0
    let mut by: Vec<(String, Poly)> = Vec::new();
    for e in &equal {
        let (a, sign, b) = relation(bare(e))?;
        if sign != '=' {
            return None;
        }
        let mut gap = side(&b)?.sub(&side(&a)?);
        for (n, p) in &by {
            gap = gap.put(&|x| (x == n).then(|| p.clone()))?;
        }
        let parts: Vec<(String, Rat)> = gap.0.iter().map(|(k, c)| (k.len() == 1 && k.values().all(|e| *e == 1)).then(|| (k.keys().next().cloned().unwrap_or_default(), c.clone()))).collect::<Option<_>>()?;
        if parts.iter().all(|p| p.1 > Rat::ZERO) || parts.iter().all(|p| p.1 < Rat::ZERO) {
            by.extend(parts.into_iter().map(|p| (p.0, Poly::num(Rat::ZERO))));
        } else {
            let (n, c) = parts.first()?.clone();
            let rest = gap.sub(&Poly::var(&n).scale(&c)).scale(&(Rat::from(-1) / c));
            by.push((n, rest));
        }
    }
    let under_values = |p: Poly| by.iter().try_fold(p, |p, (n, q)| p.put(&|x| (x == n).then(|| q.clone())));
    let (l, r) = (under_values(side(&left)?)?, under_values(side(&right)?)?);
    let gap = r.sub(&l);
    let whose = if list.is_empty() { String::new() } else { format!("。どの可測集合 {} でも", list.join("・")) };
    let under = if facts.is_empty() { String::new() } else { format!("（条件 {} のもとで）", facts.join("、")) };
    let minus = if t.contains('-') || t.contains('−') { "。測度が有限のとき" } else { "" };
    if gap.is_zero() && sign != '<' || sign == '≤' && gap.0.values().all(|c| *c >= Rat::ZERO) {
        return told(format!("成り立つ（真）{whose}{under}（互いに重ならない部分に分けて比べました{minus}）"));
    }
    // 反例: 部分の測度を 0, 1, 2 で
    let alive: Vec<usize> = (0..count).filter(|a| nothing >> a & 1 == 0).collect();
    for k in 0..3usize.pow(alive.len().min(9) as u32) {
        let mut rest = k;
        let at: std::collections::BTreeMap<String, Rat> = alive.iter().enumerate().map(|(j, a)| {
            // 外側の部分は、後で
            let d = if j < 9 { let d = rest % 3; rest /= 3; d } else { 0 };
            (letter(*a), Rat::from([1, 0, 2][d]))
        }).collect();
        // 条件の等式に合わせる
        let mut at = at;
        for (n, p) in by.iter().rev() {
            let v = p.eval(&|x| at.get(x).cloned()).unwrap_or(Rat::ZERO);
            at.insert(n.clone(), v);
        }
        if at.values().any(|v| *v < Rat::ZERO) {
            continue;
        }
        let look = |n: &str| at.get(n).cloned();
        let (Some(x), Some(y)) = (l.eval(&look), r.eval(&look)) else { continue };
        let bad = match sign { '=' => x != y, '<' => x >= y, _ => x > y };
        if !bad {
            continue;
        }
        let of = |s: u32| space.sum(s, &weights).eval(&look).map_or(String::new(), |v| v.to_string());
        let mut said: Vec<String> = list.iter().filter_map(|n| Some(format!("μ({n}) = {}", of(space.set(n)?)))).collect();
        for (i, a) in list.iter().enumerate() {
            for b in &list[i + 1..] {
                said.push(format!("μ({a}∩{b}) = {}", of(space.set(a)? & space.set(b)?)));
            }
        }
        let (x, y) = if last.contains(">=") || last.contains(['>', '≥']) { (y, x) } else { (x, y) };
        let hint = if facts.is_empty() && list.len() == 2 && sign == '=' {
            let both = space.set(&list[0])? & space.set(&list[1])?;
            let apart: Vec<Poly> = (0..count).filter(|a| both >> a & 1 == 1).map(|a| Poly::var(&letter(a))).collect();
            let rest = gap.put(&|n| apart.iter().any(|p| p.letters().iter().any(|m| m == n)).then(|| Poly::num(Rat::ZERO)))?;
            if rest.is_zero() { format!("。{} と {} が重ならなければ成り立ちます", list[0], list[1]) } else { String::new() }
        } else {
            String::new()
        };
        return told(format!("一般には成り立たない（偽）{under}。反例: {} のとき、左辺 {x}・右辺 {y}{hint}", said.join("、")));
    }
    told("真か偽か、この方法では決められません".into())
}

// ---- 集合の列 ----

/// 列 $A_n$ の測度の量。小さい順
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Limit {
    /// $\mu(\bigcap_nA_n)$
    Meet,
    /// $\mu(\liminf A_n)$
    Lower,
    /// $\liminf\mu(A_n)$・$\lim\mu(A_n)$・$\limsup\mu(A_n)$（極限があるとき）
    Value,
    /// $\mu(\limsup A_n)$
    Upper,
    /// $\mu(\bigcup_nA_n)$
    Join,
    /// $\sum_n\mu(A_n)$
    Sum,
}

fn quantity(text: &str, m: &str) -> Option<(Limit, String)> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let m = m.trim();
    // 列の名前と番号: A_(n)
    let member = |s: &str| -> Option<String> {
        let (n, i) = s.split_once("_(")?;
        (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) && i.len() == 2 && i.ends_with(')')).then(|| n.to_string())
    };
    let inside = |s: &str| s.strip_prefix(m)?.strip_prefix('(')?.strip_suffix(')').map(String::from);
    let head = |s: &str, op: &str| -> Option<String> {
        let r = s.strip_prefix(op)?;
        let e = matching(r)?;
        Some(r[e + 1..].to_string())
    };
    if let Some(s) = inside(&t) {
        for (op, k) in [("@bigcap", Limit::Meet), ("@liminf", Limit::Lower), ("@limsup", Limit::Upper), ("@bigcup", Limit::Join)] {
            if let Some(n) = head(&s, op) {
                return member(bare(&n)).map(|n| (k, n));
            }
        }
        return None;
    }
    if let Some(s) = head(&t, "@sum") {
        return t.contains(",∞)").then(|| inside(&s)).flatten().and_then(|s| member(&s)).map(|n| (Limit::Sum, n));
    }
    ["@lim", "@liminf", "@limsup"].iter().find_map(|op| head(&t, op)).and_then(|s| inside(&s)).and_then(|s| member(&s)).map(|n| (Limit::Value, n))
}

#[derive(Default)]
struct Facts {
    apart: bool,
    up: bool,
    down: bool,
    said: Vec<String>,
}

impl Facts {
    /// $A_i\cap A_j=\emptyset$・$A_n\subset A_{n+1}$・$A_1\subset A_2\subset\cdots$
    fn learn(&mut self, line: &str, name: &str) -> bool {
        let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
        let t = t.replace('⊆', "⊂").replace('⊇', "⊃");
        let core = t.split("(i≠j)").next().unwrap_or(&t).trim_end_matches(',').to_string();
        let index = |s: &str| s.strip_prefix(name).and_then(|r| r.strip_prefix('_')).map(|r| r.trim_matches(['(', ')']).to_string());
        let mut hit = false;
        if let Some((a, b)) = core.strip_suffix("=∅").and_then(|l| l.split_once('∩')) {
            if let (Some(i), Some(j)) = (index(a), index(b)) {
                hit = i != j && i.len() == 1 && j.len() == 1;
                self.apart |= hit;
            }
        }
        for (c, up) in [('⊂', true), ('⊃', false)] {
            let parts: Vec<&str> = core.split(c).collect();
            let chain = match parts.as_slice() {
                [a, b] => index(a).zip(index(b)).and_then(|(i, j)| if j == format!("{i}+1") { Some(true) } else if i == format!("{j}+1") { Some(false) } else { None }),
                [a, b, .., z] if *z == "…" => index(a).zip(index(b)).and_then(|(i, j)| (i == "1" && j == "2").then_some(true)),
                _ => None,
            };
            if let Some(same) = chain {
                hit = true;
                if same == up { self.up = true } else { self.down = true }
            }
        }
        if hit {
            self.said.push(line.trim().replace("_(n+1)", "ₙ₊₁").replace("_(n)", "ₙ"));
        }
        hit
    }

    fn equal(&self, a: Limit, b: Limit) -> bool {
        use Limit::*;
        let (a, b) = (a.min(b), a.max(b));
        a == b || self.apart && (a, b) == (Join, Sum) || self.up && a >= Lower && b <= Join || self.down && a <= Upper && b <= Upper
    }
}

fn sequence(t: &str, m: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains("_(") {
        return None;
    }
    let parts = split(t, |c| c == '⇒');
    let (given, last) = match parts.as_slice() {
        [c] => (Vec::new(), *c),
        [p, c] => (split(p, |c| c == ',' || c == '∧'), *c),
        _ => return None,
    };
    let (left, sign, right) = relation(bare(last))?;
    // ボレル–カンテリ: Σμ(A_n)<∞ ⇒ μ(limsup A_n)=0
    if let ([g], Some((Limit::Upper, n)), "0") = (given.as_slice(), quantity(&left, m), right.trim()) {
        let (a, _, b) = relation(bare(g))?;
        if b.trim() == "∞" && quantity(&a, m) == Some((Limit::Sum, n.clone())) && !crate::derivatives::taken(sheet, &n) && sign == '=' {
            return told(format!("成り立つ（真）。どの可測集合の列 {n}ₙ でも（ボレル–カンテリの補題: μ(limsup {n}ₙ) ≤ Σ_(k≥n) μ({n}ₖ) → 0）"));
        }
    }
    // μ(⋂E_k) ≤ μ(E_1) ≤ μ(⋃E_k)
    let member = |s: &str| -> Option<String> {
        let t: String = s.chars().filter(|c| !c.is_whitespace()).collect();
        let i = t.strip_prefix(m)?.strip_prefix('(')?.strip_suffix(')')?;
        let (n, k) = i.split_once('_').or_else(|| (i.len() > 1).then(|| i.split_at(1)))?;
        (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) && !k.is_empty() && k.trim_matches(['(', ')']).chars().all(|c| c.is_ascii_alphanumeric())).then(|| n.to_string())
    };
    if let (Some(n), Some((q, k)), '≤') = (member(&right), quantity(&left, m), sign) {
        if n == k && q == Limit::Meet {
            return told(format!("成り立つ（真）。どの可測集合の列 {n}ₙ でも（⋂ は、どの {n}ₙ にも含まれます）"));
        }
    }
    if let (Some(n), Some((q, k)), '≤') = (member(&left), quantity(&right, m), sign) {
        if n == k && q >= Limit::Join {
            return told(format!("成り立つ（真）。どの可測集合の列 {n}ₙ でも（⋃ は、どの {n}ₙ も含みます）"));
        }
    }
    let ((a, n), (b, k)) = (quantity(&left, m)?, quantity(&right, m)?);
    if n != k || crate::derivatives::taken(sheet, &n) || sheet.lines.iter().any(|l| l.trim() != t && l.split_once('=').is_some_and(|(h, _)| h.trim().starts_with(&format!("{n}_(")) && !h.contains('∩'))) {
        return None;
    }
    let mut facts = Facts::default();
    for g in &given {
        if !facts.learn(g, &n) {
            return None;
        }
    }
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    for l in &sheet.lines[..end] {
        if facts.learn(l, &n) {
            notes.push("上の行を条件にしました".into());
        }
    }
    let under = if facts.said.is_empty() { String::new() } else { format!("（条件 {} のもとで）", facts.said.join("、")) };
    let finite = if facts.down && a.max(b) >= Limit::Value && a != b || a == Limit::Value && b == Limit::Upper { format!("。μ({n}₁) が有限のとき") } else { String::new() };
    let whose = format!("。どの可測集合の列 {n}ₙ でも");
    if sign != '<' && facts.equal(a, b) || sign == '≤' && a <= b {
        return told(format!("成り立つ（真）{whose}{under}{finite}"));
    }
    // 反例の列: A_1=[0,1]、ほかは [0,2] など
    let text = match (facts.apart, facts.up, facts.down) {
        (true, _, _) => format!("{n}₁ = [0,1), {n}₂ = [1,3)、ほかは ∅"),
        (_, true, _) => format!("{n}₁ = [0,1)、ほかは [0,2)"),
        (_, _, true) => format!("{n}₁ = [0,2)、ほかは [0,1)"),
        _ => format!("{n}₁ = [0,2), {n}₂ = [0,3), {n}ₖ = [0,1) (k が 3 以上の奇数), [1,2) (k が 4 以上の偶数)"),
    };
    // その列での値
    let of = |q: Limit| -> f64 {
        use Limit::*;
        match (facts.apart, facts.up, facts.down) {
            (true, _, _) => if q >= Join { 3.0 } else { 0.0 },
            (_, true, _) => match q { Meet => 1.0, Sum => f64::INFINITY, _ => 2.0 },
            (_, _, true) => match q { Join => 2.0, Sum => f64::INFINITY, _ => 1.0 },
            _ => match q { Meet | Lower => 0.0, Value => 1.0, Upper => 2.0, Join => 3.0, Sum => f64::INFINITY },
        }
    };
    let (x, y) = (of(a), of(b));
    let bad = match sign { '=' => x != y, '<' => x >= y, _ => x > y };
    if !bad {
        return told("真か偽か、この方法では決められません".into());
    }
    let num = |v: f64| if v.is_infinite() { "∞".to_string() } else { crate::critical::num_text(v) };
    let (x, y) = if last.contains(">=") || last.contains(['>', '≥']) { (y, x) } else { (x, y) };
    told(format!("一般には成り立たない（偽）{under}。反例: 長さ μ と {text} で、左辺 {}・右辺 {}", num(x), num(y)))
}
