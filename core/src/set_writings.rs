//! 集合の書き方を、計算エンジンがもう読める文に直す段。[`crate::generic::install`] が、定義を並べた行を分けたすぐ後に呼ぶ。
//!
//! | 段 | 書き方 | 直した文 |
//! |---|---|---|
//! | [`complements`] | $A^{c_X}$・$\complement_XA$ | $X\setminus A$ |
//! | [`staged`] | $K_{n+1}=\dots,\ K_0=\dots$（1 行に並べた集合の漸化式）・$K_1=\dots$・$\lambda(K_n)$ | 段の行と初めの段の行・主張・$n$ の式 |
//! | [`case_sets`] | 場合分けの集合の列 $A_n$ と $\limsup$・$\liminf$・$\bigcup$・$\bigcap$ | 番号を周期で分けた、場合分けの無い式 |
//! | [`pairs`] | $\{\{a,b\}\subseteq S\mid\dots\}$ | $\{\{a,b\}\mid a\in S,\ b\in S,\ \dots\}$ |
//! | [`erosion`] | $\{t\mid t+B\subseteq A\}$・$A\ominus B$・$A\oplus B$（一覧に $\ominus$ があるとき） | $\{t\mid\forall b\in B,\ t+b\in A\}$ と、その条件を解いた式 |
//! | [`quadratic`] | $\{A\in\mathbb R^{n\times n}\mid x^\top Ax\ge0\ \forall x\}$ | 成分の条件。属するかは、行列から厳密に（反例の $x$ つき） |
//! | [`polynomials`] | $\{p\in\mathbb R[x]\mid\deg p\le n,\ \dots\}$ | $\{p\in\mathbb R[x]_{\le n}\mid\dots\}$ |
//! | [`arrows`] | $\operatorname{dom}(x\mapsto\dots)$・$\operatorname{im}(x\mapsto\dots)$ | その写像に名前を付けた行と、その定義域・値域 |
//! | [`written_out`] | $\bigcap_{b\in B}(A-b)$・$\bigcup_{b\in B}(A+b)$・$A_n^c$ | $A\ominus B$・$A+B$・$\mathbb R\setminus A_n$ |
//! | [`composed`] | $\{(x,f(x))\}\circ\{(x,g(x))\}$ | $\{(x,f(g(x)))\}$（右を先に使う） |
//!
//! - どの段も、書いた定義のとおりの**同じ集合**に直すだけで、答えは今までの道（∈・⊆・=・図・測度）が出す。だから名前を付けて使っても同じ答え
//! - 形が合わなければ何もしない。形は合うが決められないときは、断る理由を言う（これから読む行だけ。ほかの行の誤りは、その行を読むときに出る）
//! - 読んだ決まりは [`Told::notes`]（行の注）、文から消えた名前は [`Told::names`]（その行が変わったら計算し直す）

use std::cell::RefCell;

use crate::eval::Params;
use crate::views::set_of_sets::{bare, braced, matching, name_of, outside, split};

mod arrows;
mod case_sets;
mod complements;
mod composed;
mod erosion;
mod pairs;
mod polynomials;
mod quadratic;
mod staged;
mod written_out;

/// 直した行に付けるもの
#[derive(Default)]
pub(crate) struct Told {
    pub notes: Vec<String>,
    /// 文から消えた名前（定義かスライダー）
    pub names: Vec<String>,
    /// 足す定義の行
    more: Vec<String>,
}

impl Told {
    fn note(&mut self, t: impl Into<String>) {
        let t = t.into();
        if !self.notes.contains(&t) {
            self.notes.push(t);
        }
    }

    fn uses(&mut self, name: &str) {
        if !self.names.iter().any(|n| n == name) {
            self.names.push(name.into());
        }
    }
}

/// 式の一覧
pub(crate) struct Page<'a> {
    /// 定義の行と、これから読む行
    lines: Vec<String>,
    params: &'a Params,
    /// この段が名前を付けた写像: 書いた文と名前
    named: RefCell<Vec<(String, String)>>,
}

/// 上から順に掛ける段。`erosion` は、名前 C=A⊖B を使う行が、C の計算の後に読めるように 3 度
type Step = fn(&str, &Page, &mut Told) -> Result<Option<String>, String>;
const STEPS: &[Step] = &[complements::read, written_out::read, staged::listed, staged::read, case_sets::read, polynomials::read, quadratic::read, arrows::read, composed::read, pairs::read, erosion::read, erosion::read, erosion::read, erosion::plain];

/// 行 `src`（改行区切り）とこれから読む行 `rows` を直す。返すのは、直した `src` と、これから読む行の注（どこも変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<(String, Told)>, String> {
    let mut told = Told::default();
    let mut lines: Vec<String> = src.lines().map(String::from).collect();
    let mut changed = false;
    for step in STEPS {
        let page = Page { lines: lines.iter().map(|l| l.trim().to_string()).chain(rows.iter().map(|r| r.trim().to_string())).collect(), params, named: RefCell::default() };
        let mut more = Vec::new();
        // 漸化式で決まった段の行 K_1=… は主張なので、定義の一覧からは外す（画面は、読む行そのものも一覧に入れて渡す）
        let kept = lines.len();
        lines.retain(|l| !staged::claimed(l.trim(), &page));
        changed |= lines.len() != kept;
        for l in lines.iter_mut() {
            let mut own = Told::default();
            if let Ok(Some(t)) = step(l.trim(), &page, &mut own) {
                *l = defined(t);
                more.extend(own.more);
                changed = true;
            }
        }
        for r in rows.iter_mut() {
            if let Some(t) = step(r.trim(), &page, &mut told)? {
                *r = defined(tidied(t, &page));
                more.append(&mut told.more);
                changed = true;
            }
        }
        for m in more {
            if !lines.iter().any(|l| l.trim() == m) {
                lines.push(m);
            }
        }
    }
    Ok(changed.then(|| (lines.join("\n"), told)))
}

/// 直した結果が、区間 1 つの定義 `C=[0,3]` か、区間だけの行なら、並び・組と読まれない形に
fn defined(line: String) -> String {
    let (head, right) = match line.split_once('=') {
        Some((h, r)) if name_of(h).is_some() => (format!("{h}="), r.trim()),
        Some(_) => return line,
        None => (String::new(), line.trim()),
    };
    if interval(right).is_some() { format!("{head}⦃x∣x∈({right})⦄") } else { line }
}

/// 集合にした辺の、等号の相手: 1 つだけの波括弧（小数部分の字で届く）を集合に、数 2 つの組を開区間に
fn tidied(line: String, page: &Page) -> String {
    let marks = outside(&line, |c| "=≠⊆⊂⊇⊃∈∉∧∨⇒⇔<>≤≥".contains(c));
    let [(k, mark @ ('=' | '≠'))] = marks[..] else { return line };
    let (l, r) = (line[..k].trim(), line[k + mark.len_utf8()..].trim());
    // 名前だけの左辺は、定義
    if name_of(l).is_some() || !page.is_set(l) && !l.starts_with("{dom}") && !l.starts_with("Im ") {
        return line;
    }
    if let Some(one) = crate::textbook::braces::as_set(r) {
        return format!("{l}{mark}{one}");
    }
    // 有限個の点の集合の相手の (3,4) は、保存した行の {3,4} かもしれないので、区間と決めない
    let few = crate::textbook::root_counts::pieces(l, &page.lines, page.params).is_some_and(|v| v.iter().all(|s| s.kind() == Some(Some(false))));
    let pair = !few && interval(r).is_some_and(|(_, a, _, b)| !a && !b) && (page.size(l, 0) == Some(1) || !page.is_set(l));
    if pair { format!("{l}{mark}⦃x∣x∈{r}⦄") } else { line }
}

impl Page<'_> {
    /// 名前 `name` の行 `name=右辺` の右辺（スライダーの名前は None）
    fn right(&self, name: &str) -> Option<&str> {
        if self.params.contains_key(name) {
            return None;
        }
        self.lines.iter().filter_map(|l| l.split_once('=')).find(|(h, _)| name_of(h).as_deref() == Some(name)).map(|p| p.1.trim())
    }

    /// 名前なら、その定義の右辺をたどった文（たどった名前を `told` に）
    fn spelled<'a>(&'a self, text: &'a str, told: &mut Told) -> &'a str {
        let mut t = bare(text);
        for _ in 0..8 {
            let Some(name) = name_of(t) else { break };
            let Some(r) = self.right(&name) else { break };
            told.uses(&name);
            t = bare(r);
        }
        t
    }

    /// 集合と分かる文か（名前は、その定義で）
    fn is_set(&self, text: &str) -> bool {
        self.set_within(text, 0)
    }

    fn set_within(&self, text: &str, depth: usize) -> bool {
        let t = bare(text);
        if depth > 8 || t.is_empty() {
            return false;
        }
        let parts = split(t, |c| "∪∩∖△×+-⊖⨹".contains(c));
        if parts.len() > 1 {
            return parts.iter().any(|p| !p.is_empty() && self.set_within(p, depth + 1)) && !t.starts_with('-');
        }
        if braced(t).is_some() || matches!(t, "ℝ" | "ℤ" | "ℕ" | "ℚ" | "ℂ" | "∅") || t.starts_with("ℝ^(") || t.starts_with("ℤ^(") || t.starts_with('∁') || ["@cl(", "@interior(", "@limsup(", "@liminf(", "@bigcup(", "@bigcap("].iter().any(|h| t.starts_with(h)) {
            return true;
        }
        if let Some(own) = complemented(t).filter(|_| !self.params.contains_key("c")) {
            return self.set_within(own, depth + 1) || interval(own).is_some();
        }
        if t.starts_with(['[', ']']) && split(t.get(1..t.len() - 1).unwrap_or(""), |c| c == ',').len() == 2 {
            return true;
        }
        name_of(t).is_some_and(|n| self.right(&n).is_some_and(|r| self.set_within(r, depth + 1) || n.starts_with(|c: char| c.is_ascii_uppercase()) && split(r, |c| c == '×').iter().all(|f| interval(f).is_some())))
    }

    /// 集合の元の成分の数（分からなければ None）
    fn size(&self, text: &str, depth: usize) -> Option<usize> {
        let t = bare(text);
        if depth > 8 {
            return None;
        }
        let parts = split(t, |c| "∪∩∖△+⊖⨹".contains(c));
        if parts.len() > 1 {
            return parts.iter().find_map(|p| self.size(p, depth + 1));
        }
        let factors = split(t, |c| c == '×');
        if factors.len() > 1 {
            return factors.iter().map(|p| self.size(p, depth + 1)).sum();
        }
        if let Some(own) = complemented(t) {
            return self.size(own, depth + 1);
        }
        if t.starts_with('@') {
            // ⋃_n A_n・limsup A_n の中身
            let open = t.find('(')?;
            let rest = t[open + matching(&t[open..])? + 1..].trim();
            return self.size(if rest.is_empty() { &t[open..] } else { rest }, depth + 1);
        }
        if let Some(inner) = braced(t) {
            let head = split(inner, |c| c == '∣')[0];
            let first = split(split(head, |c| c == '∈')[0], |c| c == ',')[0];
            if let Some((v, cond)) = inner.split_once('∣').filter(|(v, _)| name_of(v).is_some()) {
                // 点の文字 p∈A
                let own = split(cond, |c| c == '∧').into_iter().find_map(|p| bare(p).strip_prefix(v.trim()).and_then(|r| r.trim_start().strip_prefix('∈')).map(String::from));
                return own.and_then(|s| self.size(&s, depth + 1)).or(Some(1));
            }
            return Some(tuple(first).map_or(1, |v| v.len())).filter(|_| !first.is_empty());
        }
        if let Some(n) = t.strip_prefix("ℝ^(").or_else(|| t.strip_prefix("ℤ^(")).and_then(|r| r.strip_suffix(')')) {
            return n.trim().parse().ok();
        }
        if interval(t).is_some() || matches!(t, "ℝ" | "ℤ" | "ℕ" | "ℚ") {
            return Some(1);
        }
        self.right(&name_of(t)?).and_then(|r| self.size(r, depth + 1))
    }

    /// どの行・スライダーも使っていない名前か
    fn free(&self, name: &str) -> bool {
        !self.params.contains_key(name) && !self.lines.iter().any(|l| crate::generic::uses(l, name))
    }

    /// 束縛に使う文字（`busy` の中と、一覧に無いもの）
    fn letter(&self, busy: &str, from: &[&str]) -> Option<String> {
        from.iter().find(|l| !crate::generic::uses(busy, l) && self.free(l)).map(|l| l.to_string())
    }
}

/// 補集合 `A^(c)`・`Aᶜ`・`∁A` の、元の集合
fn complemented(text: &str) -> Option<&str> {
    text.strip_suffix("^(c)").or_else(|| text.strip_suffix('ᶜ')).or_else(|| text.strip_prefix('∁').filter(|r| !r.starts_with('_'))).map(bare)
}

/// 組 `(a,b)` の成分（1 つの式なら None）
fn tuple(text: &str) -> Option<Vec<&str>> {
    let t = text.trim();
    let inner = t.strip_prefix('(').filter(|_| matching(t) == Some(t.len() - 1)).map(|r| &r[..r.len() - 1])?;
    let v = split(inner, |c| c == ',');
    (v.len() > 1).then_some(v)
}

/// 区間 `[a,b]`・`(a,b]` の、両端の文と、端が入るか
fn interval(text: &str) -> Option<(&str, bool, &str, bool)> {
    let t = text.trim();
    let (first, last) = (t.chars().next()?, t.chars().last()?);
    if !matches!(first, '[' | '(' | ']') || !matches!(last, ']' | ')' | '[') || t.len() < 3 {
        return None;
    }
    if first != ']' && matching(t) != Some(t.len() - 1) {
        return None;
    }
    let [a, b] = split(&t[1..t.len() - 1], |c| c == ',')[..] else { return None };
    (!a.is_empty() && !b.is_empty()).then_some((a, first == '[', b, last == ']'))
}

/// 集合 1 つ分の文の長さ（`A_(i)^(c)`・`(X∖A)`・`⦃…⦄`・`[0,1]`・`@cl(A)`）
fn factor(text: &str) -> Option<usize> {
    let lead = text.len() - text.trim_start().len();
    let t = &text[lead..];
    let first = t.chars().next()?;
    let mut end = match first {
        '(' | '[' | '⦃' | '{' => {
            let e = matching(t)?;
            e + t[e..].chars().next()?.len_utf8()
        }
        '∁' => return factor(&t['∁'.len_utf8()..]).map(|e| lead + '∁'.len_utf8() + e),
        '∅' | 'ℝ' | 'ℤ' | 'ℕ' | 'ℚ' | 'ℂ' => first.len_utf8(),
        '@' => t[1..].char_indices().find(|(_, c)| !c.is_alphanumeric()).map_or(t.len(), |p| p.0 + 1),
        c if c.is_alphabetic() => t.char_indices().find(|(_, c)| !c.is_alphanumeric()).map_or(t.len(), |p| p.0),
        _ => return None,
    };
    // 後ろに続く添字・引数・肩
    let called = !matches!(first, '(' | '[' | '⦃');
    loop {
        let rest = &t[end..];
        let marked = usize::from(rest.starts_with(['_', '^']));
        if marked == 1 && !rest[1..].starts_with('(') {
            end += 1 + rest[1..].char_indices().find(|(_, c)| !c.is_alphanumeric()).map_or(rest.len() - 1, |p| p.0);
        } else if rest[marked..].starts_with('(') && (marked == 1 || called) {
            end += marked + matching(&rest[marked..])? + 1;
        } else if rest.starts_with('ᶜ') {
            end += 'ᶜ'.len_utf8();
        } else {
            break;
        }
    }
    Some(lead + end)
}

/// 文 `text` の終わりにある、集合 1 つ分の始まり
fn factor_before(text: &str) -> Option<usize> {
    let whole = text.trim_end();
    let mut at = whole.len();
    loop {
        let t = &whole[..at];
        let last = t.chars().last()?;
        if ")]⦄⟧}".contains(last) {
            // 対応する開き括弧
            let mut depth = 0i32;
            let open = t.char_indices().rev().find(|(_, c)| {
                depth += i32::from(")]⦄⟧}".contains(*c)) - i32::from("([⦃⟦{".contains(*c));
                depth == 0
            })?;
            at = open.0;
            let before = whole[..at].chars().last();
            match before {
                // 肩・添字の括弧なら、その前の名前まで
                Some('^' | '_') if open.1 == '(' => {
                    at -= 1;
                    continue;
                }
                Some(c) if open.1 == '(' && c.is_alphanumeric() => continue,
                _ => return Some(at),
            }
        }
        if last == 'ᶜ' {
            at -= last.len_utf8();
            continue;
        }
        if !last.is_alphanumeric() {
            return None;
        }
        let start = t.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric()).last()?.0;
        return Some(match t[..start].chars().last() {
            // A_1・@cl(…)
            Some('_') => factor_before(&t[..start - 1])?,
            Some('@') => start - 1,
            _ => start,
        });
    }
}

/// 条件を、`∧`・`,` で分けた 1 つずつ（括弧の中の並びも開く）
fn conditions(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for p in split(text, |c| c == '∧' || c == ',') {
        let own = p.trim();
        let inner = own.strip_prefix('(').filter(|_| matching(own) == Some(own.len() - 1)).map(|r| &r[..r.len() - 1]);
        match inner.filter(|i| split(i, |c| c == '∧' || c == ',').len() > 1) {
            Some(i) => out.extend(conditions(i)),
            None if own.is_empty() => {}
            None => out.push(bare(own)),
        }
    }
    out
}

/// `⦃v∣条件⦄` の v と条件
fn builder(text: &str) -> Option<(&str, &str)> {
    let inner = braced(bare(text))?;
    let (bar, _) = *outside(inner, |c| c == '∣').first()?;
    Some((inner[..bar].trim(), inner[bar + '∣'.len_utf8()..].trim()))
}

/// 文の中の `⦃…⦄` の、始まりと終わり（外側から）。`from` から先
fn sets_in(text: &str, from: usize) -> Option<(usize, usize)> {
    let a = from + text[from..].find('⦃')?;
    let b = a + matching(&text[a..])? + '⦄'.len_utf8();
    Some((a, b))
}

/// 集合 `new` を、文の `before` と `after` の間に置く形（辺の全部でなければ、括弧でくくる）
fn placed(before: &str, new: &str, after: &str) -> String {
    let whole = |c: Option<char>| c.is_none_or(|c| "=≠⊆⊂⊊⊇⊃⊋⊄⊈∈∉".contains(c));
    // もう括弧の中の全部なら、重ねない
    let within = before.trim_end().ends_with('(') && after.trim_start().starts_with(')');
    let own = within || split(new, |c| "∪∩∖△+".contains(c)).len() == 1 || whole(before.trim_end().chars().last()) && whole(after.trim_start().chars().next());
    if own { format!("{before}{new}{after}") } else { format!("{before}({new}){after}") }
}

/// 有理数の値の文（文字の無い式）。スライダーは値で
fn rational(text: &str, params: &Params) -> Option<crate::exact::num::Rat> {
    crate::exact::convert_source_with(text, params, 100_000).0.ok()?.term.as_rat().cloned()
}

/// 分数の、計算エンジンの文
fn fraction(q: &crate::exact::num::Rat) -> String {
    crate::exact::latex::to_engine(&crate::exact::term::Term::Num(q.clone()))
}

/// 分数の、説明の文
fn said(q: &crate::exact::num::Rat) -> String {
    fraction(q).trim_matches(['(', ')']).replace('-', "−")
}
