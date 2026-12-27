//! 集合の非交和 $\coprod_{i=1}^3A_i$・$\bigsqcup_{i\in\{1,2\}}A_i$・$A\sqcup B$・$A\amalg B$（文書 44）。
//!
//! 定義のまま $\coprod_{i\in I}A_i=\{(i,a)\mid i\in I,\ a\in A_i\}=\bigcup_{i\in I}\{i\}\times A_i$ に開く。どの集合から来たかを番号 $i$ で区別するので、
//! 同じ元も別々に数える（$\lvert A\sqcup B\rvert=\lvert A\rvert+\lvert B\rvert$）。番号の無い $A\sqcup B$ は $\coprod_{i=1}^2$ と同じ、番号 1・2。
//! 開いた後の図・個数・所属・等号は、今までの集合の道が答える。
//!
//! - $\sqcup$ を自分で決めた行（$x\sqcup y=\dots$）・束 $(L,\sqcap,\sqcup)$ のあるページでは、$\sqcup$ はその演算のまま。両側が集合と分かる所だけを読む
//! - 番号が終わりの無い $\coprod_{i\in\mathbb N}$ は、書き並べられないので断る

use super::{Read, Sheet};
use crate::views::matching;

/// 並べる番号の数の上限
const MOST: usize = 200;

/// k から始まる集合の部品 1 つ（名前 `A`・`A_1`・`A_(i)`・`{cal_A}`、波括弧、丸括弧、区間、ℕ など）の終わり
fn piece(c: &[char], k: usize) -> Option<usize> {
    let mut end = match c.get(k)? {
        '(' | '[' | '⦃' => return matching(c, k).map(|e| e + 1),
        '∅' | 'ℕ' | 'ℤ' | 'ℚ' | 'ℝ' | 'ℂ' => return Some(k + 1),
        '{' => (k..c.len()).find(|j| c[*j] == '}')? + 1,
        x if x.is_alphabetic() => k + 1,
        _ => return None,
    };
    if c.get(end) == Some(&'_') {
        end = if c.get(end + 1) == Some(&'(') { matching(c, end + 1)? + 1 } else { (end + 1..c.len()).find(|j| !c[*j].is_ascii_alphanumeric()).unwrap_or(c.len()) };
    }
    Some(end)
}

fn bare(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 文の中の文字 `v` を数 `n` に（名前の一部・命令の字は除く）
fn put(text: &str, v: &str, n: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let name: Vec<char> = v.chars().collect();
    let (mut out, mut k) = (String::new(), 0);
    while k < c.len() {
        let word = |x: Option<&char>| x.is_some_and(|x| x.is_ascii_alphabetic());
        if c[k] == '@' || c[k] == '{' && name[0] != '{' {
            // 命令 @sum・名前 {alpha} は飛ばす
            let end = if c[k] == '{' { (k..c.len()).find(|j| c[*j] == '}').unwrap_or(c.len() - 1) + 1 } else { (k + 1..c.len()).find(|j| !c[*j].is_ascii_alphabetic()).unwrap_or(c.len()) };
            out.extend(&c[k..end]);
            k = end;
            continue;
        }
        if c[k].is_ascii_alphabetic() {
            let end = (k..c.len()).find(|j| !c[*j].is_ascii_alphabetic()).unwrap_or(c.len());
            let run: String = c[k..end].iter().collect();
            // 1 文字だけの名前か、関数の名前でない積の並び（ij・in）
            if run == v || run.contains(v) && v.len() == 1 && !crate::functions::Func::all().any(|f| f.names().contains(&run.as_str())) && !word(c.get(end)) && c.get(end) != Some(&'(') {
                let parts: Vec<String> = run.chars().map(|x| if x.to_string() == v { format!("({n})") } else { x.to_string() }).collect();
                out.push_str(&parts.join(if run == v { "" } else { "*" }));
            } else {
                out.push_str(&run);
            }
            k = end;
            continue;
        }
        if c[k..].starts_with(&name) {
            out.push_str(&format!("({n})"));
            k += name.len();
            continue;
        }
        out.push(c[k]);
        k += 1;
    }
    out
}

pub(super) struct Reading<'a, 'b> {
    sheet: &'a Sheet<'b>,
    used: Vec<String>,
    /// 番号の札を付けずに ∪ でつなぐ（交わらない和 $\{1,2\}\sqcup\{3\}=\{1,2,3\}$）。つないだ集合は `parts` に残す
    plain: bool,
    parts: std::cell::RefCell<Vec<String>>,
}

impl<'a, 'b> Reading<'a, 'b> {
    pub(super) fn new(sheet: &'a Sheet<'b>) -> Self {
        Reading { sheet, used: Vec::new(), plain: false, parts: Default::default() }
    }

    /// 開いた行の名前
    pub(super) fn used(self) -> Vec<String> {
        self.used
    }

    /// ほかの行の、名前 `A`・`A_1`・`A_(n)` の右辺
    fn rows(&self) -> impl Iterator<Item = (String, &str)> + '_ {
        self.sheet.others.iter().filter_map(|l| l.split_once('=')).map(|(h, r)| (bare(h), r.trim()))
    }

    /// 名前 1 つを、決めた行の右辺に開く。集合の行が無ければ None
    fn opened(&mut self, name: &str) -> Option<String> {
        let name = bare(name);
        let whole = |r: &str| format!("({r})");
        // A_(2) は、A_2 の行か、A_(n) の行の n = 2
        let at = name.strip_suffix(')').and_then(|t| t.split_once("_(")).map(|(b, i)| (b.to_string(), i.trim_matches(['(', ')']).to_string()));
        let plain = at.as_ref().map_or(name.clone(), |(b, i)| format!("{b}_{i}"));
        let own = crate::expand::set_def_name(&plain);
        let row = self.rows().find(|(h, _)| *h == plain || crate::expand::set_def_name(h) == own && !h.contains('(')).map(|(_, r)| whole(r));
        if let Some(r) = row {
            self.used.push(own);
            return Some(r);
        }
        let (base, index) = at?;
        let (letter, right) = self.rows().find_map(|(h, r)| {
            let v = h.strip_prefix(&format!("{base}_("))?.strip_suffix(')')?.to_string();
            v.starts_with(char::is_alphabetic).then(|| (v, r.to_string()))
        })?;
        self.used.push(crate::expand::set_def_name(&base));
        Some(whole(&put(&right, &letter, &index)))
    }

    /// 部品の文が集合か。集合なら、名前を開いた文
    pub(super) fn set(&mut self, text: &str) -> Option<String> {
        let t = text.trim();
        let c: Vec<char> = t.chars().collect();
        match c.first()? {
            '⦃' | '∅' | 'ℕ' | 'ℤ' | 'ℚ' | 'ℝ' | 'ℂ' | '[' => Some(t.to_string()),
            '(' if matching(&c, 0) == Some(c.len() - 1) => {
                let inner: String = c[1..c.len() - 1].iter().collect();
                if inner.contains(['⦃', '∅', '[', 'ℕ', 'ℤ', 'ℚ', 'ℝ', 'ℂ']) {
                    return Some(t.to_string());
                }
                // (A∪B)・(A) の中の名前
                let ic: Vec<char> = inner.chars().collect();
                let end = piece(&ic, 0)?;
                let first: String = ic[..end].iter().collect();
                if end == ic.len() || "∪∩∖△×".contains(ic[end]) { self.set(&first).map(|s| if end == ic.len() { s } else { t.to_string() }) } else { None }
            }
            _ if piece(&c, 0) == Some(c.len()) => {
                let r = self.opened(t)?;
                let inner = r.trim_start_matches('(');
                let set = inner.starts_with(['⦃', '∅', '[', 'ℕ', 'ℤ', 'ℚ', 'ℝ', 'ℂ']) || r.contains(['∪', '∩', '∖', '×', '⦃']);
                set.then_some(r)
            }
            _ => None,
        }
    }

    /// 番号の並び。終わりが無い・数にならないなら誤り
    fn indices(&mut self, v: &str, conds: &str) -> Result<Vec<String>, String> {
        let number = |t: &str| crate::equation::eval_constant_with(t.trim(), self.sheet.params).ok().map(|v| v.0).filter(|v| v.fract() == 0.0 && v.abs() < 1e9).map(|v| v as i64);
        let b = bare(conds);
        let ends: Vec<&str> = b.split("<=").collect();
        if let [lo, m, hi] = ends.as_slice() {
            if *m == v {
                if hi.contains('∞') || lo.contains('∞') {
                    return Err("番号に終わりの無い非交和は、元を書き並べられません（番号の範囲を有限にしてください）".into());
                }
                let (Some(lo), Some(hi)) = (number(lo), number(hi)) else { return Err(format!("非交和の番号 {v} の範囲は、整数にしてください")) };
                if hi - lo >= MOST as i64 {
                    return Err(format!("非交和の番号は {MOST} 個までにしてください"));
                }
                for l in self.sheet.params.keys().filter(|n| b.contains(n.as_str())) {
                    self.used.push(l.clone());
                }
                return Ok((lo..=hi).map(|k| k.to_string()).collect());
            }
        }
        if let Some(set) = b.strip_prefix(&format!("{v}∈")) {
            let text = self.set(set).ok_or_else(|| format!("非交和の番号の集合 {set} が決まっていません"))?;
            let inner = text.trim_start_matches('(').trim_end_matches(')').to_string();
            if let Some(list) = inner.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')).filter(|t| !t.contains('∣') && !t.contains('…')) {
                let items: Vec<String> = crate::views::split_args(list).unwrap_or_default().iter().map(|a| a.text.trim().to_string()).filter(|t| !t.is_empty()).collect();
                if items.len() > MOST {
                    return Err(format!("非交和の番号は {MOST} 個までにしてください"));
                }
                let mut out: Vec<String> = Vec::new();
                for i in items {
                    if !out.contains(&i) {
                        out.push(i);
                    }
                }
                return Ok(out);
            }
            if inner == "∅" {
                return Ok(Vec::new());
            }
            return Err("非交和の番号は、有限個を並べた集合 {1, 2, 3} か、1 から n までの形で書いてください".into());
        }
        Err("非交和の番号は、i = 1 から 3 まで、または i ∈ {1, 2, 3} の形で書いてください".into())
    }

    /// $\bigcup\{i\}\times A_i$ の文
    fn union(&self, parts: &[(String, String)]) -> String {
        // 空の集合は、札を付けても空
        let empty = |t: &str| t.trim_matches(['(', ')', ' ']) == "∅" || bare(t).trim_matches(['(', ')']) == "⦃⦄";
        if self.plain {
            let own: Vec<String> = parts.iter().filter(|(_, a)| !empty(a)).map(|(_, a)| a.clone()).collect();
            self.parts.borrow_mut().extend(own.iter().cloned());
            return if own.is_empty() { "∅".into() } else { format!("({})", own.join("∪")) };
        }
        let mut v: Vec<String> = parts.iter().filter(|(_, a)| !empty(a)).map(|(i, a)| format!("(⦃{i}⦄×{a})")).collect();
        // 1 つだけなら、同じものとの和（括弧の中の直積だけの式は、集合の読み手が要素の数・等式で読まない）
        if let [one] = v.as_slice() {
            let one = one.clone();
            v.push(one);
        }
        if v.is_empty() { "∅".into() } else { format!("({})", v.join("∪")) }
    }

    /// 1 つの行の `@coprod(i; 条件) A_(i)` を開く。定義のまま書いた `@bigcup(i; 条件) ⦃i⦄×A_(i)` も（`tagged`）
    fn indexed(&mut self, line: &str, tagged: bool) -> Result<Option<String>, String> {
        let c: Vec<char> = line.chars().collect();
        let head: Vec<char> = if tagged { "@bigcup(" } else { "@coprod(" }.chars().collect();
        // 内側から
        let Some(at) = (0..c.len()).rev().find(|k| c[*k..].starts_with(&head)) else { return Ok(None) };
        let open = at + head.len() - 1;
        let bad = || "非交和 ∐ は、∐_{i=1}^{3} A_i の形で書いてください".to_string();
        let end = matching(&c, open).ok_or_else(bad)?;
        let inner: String = c[open + 1..end].iter().collect();
        let (v, conds) = inner.split_once(';').ok_or_else(bad)?;
        let v = v.trim();
        let mut from = end + 1;
        while c.get(from) == Some(&' ') {
            from += 1;
        }
        let whole = c.get(from) == Some(&'(') && matching(&c, from).is_some_and(|e| c[from..e].contains(&'×'));
        if tagged {
            // ⦃i⦄×A_(i)・(⦃i⦄×A_(i)) の、番号の札
            let tag: Vec<char> = format!("⦃{v}⦄×").chars().collect();
            let at = from + usize::from(whole);
            if !c[at..].starts_with(&tag) || !c.get(at + tag.len()).is_some_and(|x| x.is_alphabetic() || *x == '{') {
                return Ok(None);
            }
            from = at + tag.len();
        }
        // 中身は、× でつないだ部品
        let mut to = piece(&c, from).ok_or_else(|| "非交和 ∐ の右に、集合（A_i・{i, i+1}・[0, i] など）を書いてください".to_string())?;
        while c.get(to) == Some(&'×') {
            to = piece(&c, to + 1).ok_or_else(bad)?;
        }
        let body: String = c[from..to].iter().collect();
        let mut parts = Vec::new();
        for i in self.indices(v, conds)? {
            let own = put(&body, v, &i);
            // 並べた番号の括弧 (2) は、名前の添字では要らない
            let own = own.replace(&format!("_(({i}))"), &format!("_({i})"));
            let set = if own.contains('×') { Some(own.clone()) } else { self.set(&own) };
            let set = set.ok_or_else(|| format!("{} という集合の行がありません（{} = {{…}} の行を足してください）", shown(&own), shown(&own)))?;
            parts.push((i, set));
        }
        if tagged && whole {
            if c.get(to) != Some(&')') {
                return Ok(None);
            }
            to += 1;
        }
        let new = self.union(&parts);
        self.counted(&c[..at], c.get(to), &parts)?;
        Ok(Some(joined(&c[..at], &new, &c[to..])))
    }

    /// 要素の数 $\lvert\coprod A_i\rvert$ は、どれも元を並べた集合のときだけ（区間の面積 0 を、個数と言わない）
    fn counted(&self, before: &[char], after: Option<&char>, parts: &[(String, String)]) -> Result<(), String> {
        let head: String = before.iter().collect();
        if !head.trim_end().ends_with("abs(") || after.is_some_and(|c| *c != ')') {
            return Ok(());
        }
        let listed = |t: &str| {
            let t = t.trim_matches(['(', ')', ' ']);
            !(t.contains(['[', 'ℚ', 'ℝ', 'ℂ']) || matches!(t, "ℕ" | "ℤ") || t.contains('∣') && !t.contains(['ℕ', 'ℤ']))
        };
        if parts.iter().all(|p| listed(&p.1)) { Ok(()) } else { Err("元が無限個あるかもしれない集合の非交和なので、個数は決められません（元を並べた有限集合のときだけ数えます）".into()) }
    }

    /// `A⊔B⊔C`（両側が集合の所だけ）
    fn pairs(&mut self, line: &str) -> Result<Option<String>, String> {
        let c: Vec<char> = line.chars().collect();
        let is = |k: usize| matches!(c.get(k), Some('⊔' | '⨿'));
        let mut starts: Vec<usize> = (0..c.len()).filter(|k| piece(&c, *k).is_some()).collect();
        starts.retain(|k| *k == 0 || !(c[*k - 1].is_alphanumeric() || c[*k - 1] == '_'));
        for from in starts {
            let mut ends = vec![(from, piece(&c, from).unwrap_or(from))];
            while is(ends[ends.len() - 1].1) {
                let next = ends[ends.len() - 1].1 + 1;
                let Some(e) = piece(&c, next) else { break };
                ends.push((next, e));
            }
            let to = ends[ends.len() - 1].1;
            if ends.len() < 2 || is(to) || from > 0 && is(from - 1) {
                continue;
            }
            let before = self.used.len();
            let sets: Option<Vec<String>> = ends.iter().map(|(a, b)| self.set(&c[*a..*b].iter().collect::<String>())).collect();
            let Some(sets) = sets else {
                self.used.truncate(before);
                continue;
            };
            let parts: Vec<(String, String)> = sets.into_iter().enumerate().map(|(k, s)| ((k + 1).to_string(), s)).collect();
            self.counted(&c[..from], c.get(to), &parts)?;
            return Ok(Some(joined(&c[..from], &self.union(&parts), &c[to..])));
        }
        Ok(None)
    }
}

/// 開いた集合を元の所に。等式の片側の全部なら、外の括弧を外す（集合の等式の読み手は、括弧で囲んだ和を集合と見ない）
fn joined(before: &[char], set: &str, after: &[char]) -> String {
    let (before, after): (String, String) = (before.iter().collect(), after.iter().collect());
    let (b, a) = (before.trim(), after.trim());
    let named = b.strip_suffix('=').is_some_and(|n| n.trim().chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}')));
    let side = (b.is_empty() || b.ends_with('=') && !named) && (a.is_empty() || a.starts_with('=')) && !(b.is_empty() && a.is_empty());
    let inner = set.strip_prefix('(').and_then(|s| s.strip_suffix(')')).filter(|_| side);
    format!("{before}{}{after}", inner.unwrap_or(set))
}

/// 画面での名前
fn shown(t: &str) -> String {
    t.replace("_(", "_").replace([')', '('], "")
}

/// 画面が小数部分 `@fracpart(5)` と書く、1 つだけの波括弧 {5} を、集合 ⦃5⦄ に（非交和の行だけ）
fn singletons(line: &str) -> String {
    const HEAD: &str = "@fracpart(";
    let mut out = line.to_string();
    while let Some(k) = out.find(HEAD) {
        let c: Vec<char> = out[k + HEAD.len() - 1..].chars().collect();
        let Some(end) = matching(&c, 0) else { break };
        let (inner, rest): (String, String) = (c[1..end].iter().collect(), c[end + 1..].iter().collect());
        out = format!("{}⦃{inner}⦄{rest}", out[..k].trim_end());
    }
    out
}

/// ⊔ を自分で決めているページか（$x\sqcup y=\dots$・$(L,\sqcap,\sqcup)$・$\sqcup_K$）
fn lattice(sheet: &Sheet) -> bool {
    sheet.lines.iter().map(|l| bare(l)).any(|l| {
        let own = l.split_once('=').is_some_and(|(h, _)| h.split_once('⊔').is_some_and(|(a, b)| [a, b].iter().all(|t| t.chars().count() <= 3 && t.starts_with(char::is_lowercase))));
        own || l.contains("⊔_(") || l.contains(",⊔") || l.contains("(⊔") || l.contains("⊔(x") || l.contains("@op(⊔")
    })
}

/// 集合の等式の片側が ⊔・∐ で、もう片側の元に番号の札が無い $\{1,2\}\sqcup\{3\}=\{1,2,3\}$・$[0,1)\sqcup[1,2]=[0,2]$:
/// 集合が 2 つずつ交わらないと確かめられれば、⊔ は ∪ と同じ。その文と、使った名前。ほかは None（札を付けた組の集合と読む）
fn disjoint(line: &str, sheet: &Sheet) -> Option<(String, Vec<String>)> {
    use crate::views::set_of_sets::{outside, split};
    let marked = |t: &str| t.contains(['⊔', '⨿']) || t.contains("@coprod(");
    if outside(line, |c| c == '=').len() != 1 || !outside(line, |c| "≠<>≤≥∈⊆⊂⊇⊃∧∨⇒⇔,;:".contains(c)).is_empty() {
        return None;
    }
    let line = singletons(line);
    let sides = split(&line, |c| c == '=');
    let [left, right] = sides.as_slice() else { return None };
    let other = match (marked(left), marked(right)) {
        (true, false) => right,
        // A = B ⊔ C は、A の定義の行かもしれない
        (false, true) if left.contains(['⦃', '[', '∪']) => left,
        _ => return None,
    };
    if lattice(sheet) {
        return None;
    }
    let mut r = Reading { plain: true, ..Reading::new(sheet) };
    // もう片側の、名前を開いた文
    let own = { let c: Vec<char> = bare(other).chars().collect(); if piece(&c, 0) == Some(c.len()) { r.set(&bare(other)) } else { Some(other.to_string()) } }?;
    let mut now = line.clone();
    while let Some(t) = r.indexed(&now, false).ok()? {
        now = t;
    }
    now = bare(&now);
    while let Some(t) = r.pairs(&now).ok()? {
        now = t;
    }
    if marked(&now) {
        return None;
    }
    let parts = r.parts.borrow().clone();
    let dims = |t: &str| crate::logic::arity(&crate::parser::parse_set(t, &[]).ok()?, &|_| None).ok();
    let whole = dims(&own)?;
    if parts.is_empty() || !parts.iter().all(|p| dims(p) == Some(whole)) {
        return None;
    }
    let apart = |a: &str, b: &str| -> Option<bool> {
        let both = crate::parser::parse_set(&format!("({a})∩({b})"), &[]).ok()?;
        Some(crate::views::set_size::elements(&both, sheet.params)?.is_empty())
    };
    for (k, a) in parts.iter().enumerate() {
        for b in &parts[..k] {
            if apart(a, b) != Some(true) {
                return None;
            }
        }
    }
    Some((now, r.used))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let (sum, pair) = (line.contains("@coprod("), line.contains(['⊔', '⨿']));
    let tagged = line.contains("@bigcup(") && line.contains("⦄×");
    if !sum && !pair && !tagged {
        return Ok(None);
    }
    if let Some((t, used)) = disjoint(line, sheet) {
        notes.push("⊔ は、交わらない集合の和（元の重ならない和集合 ∪）と読みました".into());
        super::depends(&t, used);
        return Ok(Some(t));
    }
    let mut r = Reading::new(sheet);
    let mut now = if sum || !lattice(sheet) { singletons(line) } else { line.to_string() };
    let mut hit = false;
    while let Some(t) = r.indexed(&now, false)? {
        now = t;
        hit = true;
    }
    let read = hit;
    while tagged {
        let Ok(Some(t)) = r.indexed(&now, true) else { break };
        now = t;
        hit = true;
    }
    if pair && !lattice(sheet) {
        now = bare(&now.replace(" in ", "\u{1}")).replace('\u{1}', " in ");
        while let Some(t) = r.pairs(&now)? {
            now = t;
            hit = true;
        }
    }
    if !hit {
        return if pair && line.contains('⨿') { Err("A ⨿ B（非交和）の両側は、集合（ほかの行で決めた名前か {1, 2, 3}）にしてください".into()) } else { Ok(None) };
    }
    if read || pair {
        notes.push("非交和: どの集合から来た元かを番号 i で区別した、組 (i, a) の集合と読みました".into());
    }
    super::depends(&now, r.used);
    Ok(Some(now))
}
