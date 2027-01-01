//! 中身を決めていない集合の族の文: $\bigcap_{i\in I}A_i\subset\bigcup_{i\in I}A_i$・$\bigcup_i(A_i\cap B_i)\subset(\bigcup_iA_i)\cap(\bigcup_iB_i)$・
//! $\forall i\in I\ (A_i\subset B)\Rightarrow\bigcup_{i\in I}A_i\subset B$。
//!
//! どの文も「どの元 $x$ でも」の条件で、$x$ について要るのは
//!
//! - 番号の無い集合 $B$ に入るか（$k$ 個なら $2^k$ 通り）
//! - 番号ごとに「$A_i$・$B_i$ に入るか」の型のうち、どれが現れるか（族が $m$ 個なら、$2^m$ 種類の型の選び方 $2^{2^m}$ 通り）
//!
//! だけ。全部の場合を調べるので、真なら証明、偽なら元が 1 つの反例になる。「ならば」の条件も同じ元の条件なので、元ごとに調べれば足りる。
//! 両辺の等しい決まりの真は、前からの道（`views/pairwise.rs`）が答える。中身を決めた族・2 重の添字は読まない

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::views::set_of_sets::{bare, matching, outside, split};

#[derive(Debug, Clone)]
enum S {
    Name(usize),
    Member(usize),
    Empty,
    Not(Box<S>),
    Join(Box<S>, Box<S>),
    Meet(Box<S>, Box<S>),
    Minus(Box<S>, Box<S>),
    Differ(Box<S>, Box<S>),
    /// ⋃ か
    Big(bool, Box<S>),
}

enum F {
    Within(S, S),
    Same(S, S),
    Not(Box<F>),
    And(Vec<F>),
    /// どの番号でも
    Each(Box<F>),
}

struct Reader<'a> {
    sheet: &'a Sheet<'a>,
    row: &'a str,
    names: Vec<String>,
    families: Vec<String>,
    /// 添字の範囲（どれも同じ文でなければ読まない）
    range: Option<String>,
    complement: bool,
}

/// 集合の式の残り
struct Text<'t> {
    rest: &'t str,
    index: Option<&'t str>,
}

impl<'t> Text<'t> {
    fn eat(&mut self, w: &str) -> bool {
        self.rest = self.rest.trim_start();
        self.rest.strip_prefix(w).map(|r| self.rest = r).is_some()
    }

    fn group(&mut self) -> Option<&'t str> {
        let end = matching(self.rest)?;
        let inner = &self.rest[1..end];
        self.rest = &self.rest[end + 1..];
        Some(inner)
    }
}

impl Reader<'_> {
    fn known(&self, n: &str) -> bool {
        self.sheet.params.contains_key(n) || crate::expand::is_defined(n) || self.sheet.lines.iter().any(|l| l.trim() != self.row && crate::views::unnamed_sets::settles(l, n))
    }

    fn place(list: &mut Vec<String>, n: &str) -> usize {
        list.iter().position(|m| m == n).unwrap_or_else(|| {
            list.push(n.into());
            list.len() - 1
        })
    }

    /// `i; i∈I`・`n; 1<=n<=∞` の添字。範囲は、添字の文字を除いた文で比べる
    fn head<'t>(&mut self, inner: &'t str) -> Option<&'t str> {
        let (i, over) = inner.split_once(';')?;
        let i = i.trim();
        let range: String = over.chars().filter(|c| !c.is_whitespace()).collect::<String>().replace(i, "·");
        if i.len() != 1 || *self.range.get_or_insert_with(|| range.clone()) != range || !(range.contains('·')) {
            return None;
        }
        // 添字の集合は、空でない: 決めていない文字か、終わりの無い番号
        let set = range.strip_prefix("·∈");
        let open = set.is_some_and(|s| s == "ℕ" || s == "ℤ" || s.len() == 1 && s.starts_with(|c: char| c.is_ascii_uppercase()) && !self.known(s)) || range.ends_with("<=·<=∞");
        open.then_some(i)
    }

    fn set(&mut self, t: &mut Text) -> Option<S> {
        let mut a = self.meet(t)?;
        let mut seen: Option<char> = None;
        loop {
            let Some(c) = ['∪', '∖', '△'].into_iter().find(|c| t.eat(&c.to_string())) else { return Some(a) };
            // 違う演算を並べると、順で意味が変わる
            if seen.is_some_and(|s| s != c) {
                return None;
            }
            seen = Some(c);
            let from = t.rest;
            let b = self.meet(t)?;
            if c == '∖' && !outside(&from[..from.len() - t.rest.len()], |c| c == '∩').is_empty() {
                return None;
            }
            let (x, y) = (Box::new(a), Box::new(b));
            a = match c {
                '∪' => S::Join(x, y),
                '∖' => S::Minus(x, y),
                _ => S::Differ(x, y),
            };
        }
    }

    fn meet(&mut self, t: &mut Text) -> Option<S> {
        let mut a = self.post(t)?;
        while t.eat("∩") {
            a = S::Meet(Box::new(a), Box::new(self.post(t)?));
        }
        Some(a)
    }

    fn post(&mut self, t: &mut Text) -> Option<S> {
        for (head, join) in [("@bigcup", true), ("@bigcap", false)] {
            if t.eat(head) {
                let i = self.head(t.group()?)?;
                if t.index.is_some() {
                    return None;
                }
                let mut inside = Text { rest: t.rest, index: Some(i) };
                let body = self.post(&mut inside)?;
                t.rest = inside.rest;
                // ⋃ A_i ∩ B_i の添字が後ろにも残るなら、どこまでが中身か決まらない
                if t.rest.contains(&format!("_({i})")) && outside(t.rest, |c| matches!(c, '=' | '⊂' | '⊆' | '⊃' | '⊇' | '⇒')).first().is_none_or(|(k, _)| t.rest[..*k].contains(&format!("_({i})"))) && !t.rest.contains("@big") {
                    return None;
                }
                return Some(S::Big(join, Box::new(body)));
            }
        }
        let mut a = if t.eat("∅") {
            S::Empty
        } else if t.eat("@cl") || t.eat("conj") {
            self.complement = true;
            let mut inside = Text { rest: t.group()?, index: t.index };
            let s = self.set(&mut inside)?;
            inside.rest.trim().is_empty().then_some(())?;
            S::Not(Box::new(s))
        } else if t.rest.starts_with('(') {
            let mut inside = Text { rest: t.group()?, index: t.index };
            let s = self.set(&mut inside)?;
            inside.rest.trim().is_empty().then_some(s)?
        } else {
            let c = t.rest.chars().next().filter(char::is_ascii_uppercase)?;
            t.rest = &t.rest[1..];
            let n = c.to_string();
            if self.known(&n) {
                return None;
            }
            if t.rest.starts_with("_(") {
                t.rest = &t.rest[1..];
                if Some(t.group()?.trim()) != t.index {
                    return None;
                }
                S::Member(Self::place(&mut self.families, &n))
            } else if t.rest.starts_with(['_', '(']) || t.rest.starts_with(|c: char| c.is_ascii_alphanumeric()) {
                return None;
            } else {
                S::Name(Self::place(&mut self.names, &n))
            }
        };
        while t.eat("^(c)") || t.eat("ᶜ") {
            self.complement = true;
            a = S::Not(Box::new(a));
        }
        Some(a)
    }

    fn whole(&mut self, text: &str, index: Option<&str>) -> Option<S> {
        let mut t = Text { rest: text, index };
        let s = self.set(&mut t)?;
        t.rest.trim().is_empty().then_some(s)
    }

    /// 関係 1 つか、`∀i∈I` の付いた関係、「かつ」で結んだもの
    fn relation(&mut self, text: &str, index: Option<&str>) -> Option<F> {
        let t = bare(text);
        let parts = split(t, |c| c == '∧');
        if parts.len() > 1 && !t.starts_with("@forall(") {
            return Some(F::And(parts.iter().map(|p| self.relation(p, index)).collect::<Option<_>>()?));
        }
        if let Some(r) = t.strip_prefix("@forall") {
            let end = matching(r)?;
            let (i, over) = r[1..end].split_once('∈')?;
            let head = format!("{i};{i}∈{over}");
            if index.is_some() {
                return None;
            }
            self.head(&head)?;
            return Some(F::Each(Box::new(self.relation(&r[end + 1..], Some(i.trim()))?)));
        }
        let marks = outside(t, |c| "=≠⊂⊆⊃⊇∈<>".contains(c));
        let [(at, c)] = marks[..] else { return None };
        let (l, r) = (self.whole(&t[..at], index)?, self.whole(&t[at + c.len_utf8()..], index)?);
        Some(match c {
            '=' => F::Same(l, r),
            '≠' => F::Not(Box::new(F::Same(l, r))),
            '⊂' | '⊆' => F::Within(l, r),
            '⊃' | '⊇' => F::Within(r, l),
            _ => return None,
        })
    }
}

/// 元 1 つ: 番号の無い集合に入るか、現れる型、今の型
struct Spot<'a> {
    own: u32,
    types: &'a [u32],
    at: u32,
}

impl Spot<'_> {
    fn inside(&self, s: &S) -> bool {
        match s {
            S::Name(k) => self.own >> k & 1 == 1,
            S::Member(k) => self.at >> k & 1 == 1,
            S::Empty => false,
            S::Not(a) => !self.inside(a),
            S::Join(a, b) => self.inside(a) || self.inside(b),
            S::Meet(a, b) => self.inside(a) && self.inside(b),
            S::Minus(a, b) => self.inside(a) && !self.inside(b),
            S::Differ(a, b) => self.inside(a) != self.inside(b),
            S::Big(join, a) => {
                let mut each = self.types.iter().map(|t| Spot { own: self.own, types: self.types, at: *t }.inside(a));
                if *join { each.any(|x| x) } else { each.all(|x| x) }
            }
        }
    }

    fn holds(&self, f: &F) -> bool {
        match f {
            F::Within(a, b) => !self.inside(a) || self.inside(b),
            F::Same(a, b) => self.inside(a) == self.inside(b),
            F::Not(a) => !self.holds(a),
            F::And(v) => v.iter().all(|a| self.holds(a)),
            F::Each(a) => self.types.iter().all(|t| Spot { own: self.own, types: self.types, at: *t }.holds(a)),
        }
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(row: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !row.contains("@big") || !row.contains("_(") || row.contains(['⦃', '[', '⇔', '∨', '¬', '≠', '×', 'ℝ', 'ℚ']) {
        return None;
    }
    let mut r = Reader { sheet, row, names: Vec::new(), families: Vec::new(), range: None, complement: false };
    let parts = split(row, |c| c == '⇒');
    let (given, goal) = match parts[..] {
        [g] => (None, r.relation(g, None)?),
        [a, g] => (Some(r.relation(a, None)?), r.relation(g, None)?),
        _ => return None,
    };
    let (k, m) = (r.names.len(), r.families.len());
    if m == 0 || m > 3 || k > 6 {
        return None;
    }
    let all = 1u32 << m;
    let mut bad: Option<(u32, Vec<u32>)> = None;
    'search: for chosen in 1u32..1 << all {
        let types: Vec<u32> = (0..all).filter(|t| chosen >> t & 1 == 1).collect();
        for own in 0..1u32 << k {
            let spot = Spot { own, types: &types, at: 0 };
            if given.as_ref().is_none_or(|g| spot.holds(g)) && !spot.holds(&goal) && bad.as_ref().is_none_or(|b| b.1.len() > types.len()) {
                bad = Some((own, types.clone()));
                if types.len() == 1 {
                    break 'search;
                }
            }
        }
    }
    let list = r.families.iter().map(|f| format!("{f}ᵢ")).chain(r.names.iter().cloned()).collect::<Vec<_>>().join(", ");
    // 名前 1 つだけの左辺は、その名前を決める行
    if matches!(goal, F::Same(S::Name(_), _)) && given.is_none() {
        return None;
    }
    let Some((own, types)) = bad else {
        if given.is_none() && matches!(goal, F::Same(..)) {
            return None;
        }
        notes.push("元がどの集合に入るかと、番号ごとの入り方の、全部の場合を調べました（証明）。添字の集合は空でないとしています".into());
        return Some(answer(Answer { kind: format!("成り立つ（真）。どの集合の族 {list} でも成り立ちます"), latex: String::new() }));
    };
    let set = |yes: bool| if yes { "{1}" } else { "∅" };
    let low = ["₁", "₂", "₃", "₄", "₅", "₆", "₇", "₈"];
    let mut out: Vec<String> = Vec::new();
    if r.complement {
        out.push("全体集合 {1}".into());
    }
    if r.range.as_deref().is_some_and(|s| s.ends_with("∈ℕ") || s.ends_with('∞')) && types.len() > 1 {
        notes.push("反例の番号は、初めのいくつかだけを書きました。残りの番号の集合は、最後のものと同じです".into());
    }
    for (j, f) in r.families.iter().enumerate() {
        out.extend(types.iter().enumerate().map(|(i, t)| format!("{f}{} = {}", low[i], set(t >> j & 1 == 1))));
    }
    out.extend(r.names.iter().enumerate().map(|(j, n)| format!("{n} = {}", set(own >> j & 1 == 1))));
    Some(answer(Answer { kind: format!("成り立たない（偽）。反例: {}", out.join("、")), latex: String::new() }))
}
