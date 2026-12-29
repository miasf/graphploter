//! 集合の計算（文書 26 の SN18）の書き方を見つけて、名前 1 つ `⟪A+B⟫` に包む。
//!
//! 解析器は `⟪…⟫` を名前 1 つ（集合）と読み、中身は使う所で [`super::calc`] が計算する（定義・スライダーが変わっても、いつも今の値）。
//! ここは文字の並びと、名前が集合かどうかだけで決める。迷うもの（$[0,1]+[2,3]$・$A+1$ など、今までの読み方があるもの）は包まない

use super::{wrapped, CLOSE, CLOSE_VALUE, OPEN, OPEN_VALUE};
use crate::parser::{Expr, SetE, Tok, Token};

/// 名前の見分け（行を描くときは今の定義から、定義を集めているときは行の文から）
pub(super) struct Names<'a> {
    /// 集合の名前なら、その中身
    pub set: &'a dyn Fn(&str) -> Option<SetE>,
    /// スライダー・値の定義の名前か
    pub known: &'a dyn Fn(&str) -> bool,
    /// 関数の名前なら、引数の数
    pub function: &'a dyn Fn(&str) -> Option<usize>,
    /// 保存した行の波括弧の並び `P=⦃(0,0),(2,0)⦄` の名前か（式の中では今までどおりベクトルなので、ほかに集合があるときだけ集合）
    pub listed: &'a dyn Fn(&str) -> bool,
    /// 新しい行の印があるか（$[0,1]+[2,3]$ を区間の和と読む）
    pub marked: bool,
    /// 点の並びの凸包 {hull}(P) も包む（同じ行に、ほかの集合の計算があるとき。包んだ集合と並べて使えるように）
    pub hulls: bool,
    /// 宣言 $f:X\to Y$ のある写像の、定義域 X の文（ℝ の全体・宣言の無い写像は None）
    pub domain: &'a dyn Fn(&str) -> Option<String>,
    /// 数の並び・点を渡した呼び出し `f([0,2])`・`f((0,1))` の文が、要素ごとの計算か、計算できないか（像と読んでよい）。
    /// 並びの合計を返す関数・点を受ける関数の値になるときは偽
    pub whole: &'a dyn Fn(&str) -> bool,
    /// [`Names::kind`] の答え（[`Names::marked`] と文ごと）。項を分けるたびに同じ部分の文を見分け直すので、この見分けの間だけ覚える
    pub kinds: &'a Kinds,
}

pub(super) type Kinds = std::cell::RefCell<std::collections::HashMap<(bool, String), Kind>>;

/// 式の置かれている所
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Place {
    /// 行・定義の右辺の全体
    Row,
    /// ∈ の右・∪ の隣など、集合しか来ない所
    Set,
    /// 等号の隣（反対側も集合なら集合）
    Equal,
    /// 式の中（集合の計算は包まない。距離だけ）
    Value,
}

/// 項の種類
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kind {
    /// 集合でない
    No,
    /// ほかに集合があれば集合とも読めるもの: 閉区間 [a, b]・点 (a, b)・要素 1 つの集合の名前
    Maybe,
    /// 集合
    Sure,
}

/// ± で分けた項
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Term {
    /// 倍率（文。無ければ 1。`false` なら掛け算、`true` なら割り算）と集合の文
    Set { minus: bool, by: Vec<(String, bool)>, set: String },
    /// 点か数
    Point { minus: bool, text: String },
}

pub(super) const RELATIONS: &str = "=<>≤≥≠∈∉∋⊂⊆⊊⊃⊇⊋⊄⊈⊅⊉";
pub(super) const JOINS: &str = "∪∩∖△";
const LOGIC: &str = "∧∨¬⇒⇐⇔⊕⊙⊼⊽∼≈,;∣";
/// 集合を作る名前
const KEYWORDS: [&str; 7] = ["{dom}", "{ran}", "{conv}", "{argmin}", "{argmax}", "{polar}", "{supp}"];
const QUANTIFIED: [&str; 7] = ["@exists", "@forall", "@unique", "@bigcup", "@bigcap", "@bigvee", "@bigwedge"];

pub(super) fn text(c: &[char]) -> String {
    c.iter().collect::<String>().trim().to_string()
}

/// `at` の開き括弧に合う閉じ括弧の位置（`⟪…⟫` も括弧）
pub(super) fn close(c: &[char], at: usize) -> Option<usize> {
    let mut depth = 0;
    (at..c.len()).find(|&k| {
        match c[k] {
            '(' | '[' | '⟦' | '⦃' | OPEN | OPEN_VALUE => depth += 1,
            ')' | ']' | '⟧' | '⦄' | CLOSE | CLOSE_VALUE => depth -= 1,
            _ => {}
        }
        depth == 0
    })
}

fn is_open(c: char) -> bool {
    matches!(c, '(' | '[' | '⟦' | '⦃' | OPEN | OPEN_VALUE)
}

/// 括弧の外の位置を順に
pub(super) fn outside(c: &[char]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut k = 0;
    while k < c.len() {
        out.push(k);
        k = if is_open(c[k]) { close(c, k).map_or(c.len(), |e| e + 1) } else { k + 1 };
    }
    out
}

/// 全体をくくる括弧の中身
pub(super) fn unwrapped(c: &[char], open: char) -> Option<&[char]> {
    let end = match open {
        '(' => ')',
        '[' => ']',
        '⦃' => '⦄',
        _ => CLOSE,
    };
    (c.first() == Some(&open) && c.last() == Some(&end) && close(c, 0) == Some(c.len() - 1)).then(|| &c[1..c.len() - 1])
}

pub(super) fn trimmed(mut c: &[char]) -> &[char] {
    while c.first().is_some_and(|x| x.is_whitespace()) {
        c = &c[1..];
    }
    while c.last().is_some_and(|x| x.is_whitespace()) {
        c = &c[..c.len() - 1];
    }
    c
}

pub(super) fn split<'c>(c: &'c [char], by: &str) -> Vec<&'c [char]> {
    let mut from = 0;
    let mut out = Vec::new();
    for k in outside(c) {
        if by.contains(c[k]) {
            out.push(trimmed(&c[from..k]));
            from = k + 1;
        }
    }
    out.push(trimmed(&c[from..]));
    out
}

pub(super) fn tokens(c: &[char]) -> Option<Vec<Token>> {
    crate::parser::tokenize(&c.iter().collect::<String>()).ok()
}

/// 名前 1 つだけの文なら、その名前
pub(super) fn single(c: &[char]) -> Option<String> {
    let t = tokens(c)?;
    match t.as_slice() {
        [Token { tok: Tok::Var(n), .. }, Token { tok: Tok::Eof, .. }] => Some(n.clone()),
        _ => None,
    }
}

fn starts(c: &[char], word: &str) -> bool {
    let mut at = c.iter();
    word.chars().all(|w| at.next() == Some(&w))
}

/// 頭の、集合を作る名前と、その後ろ。`Im f`（値域。虚部と同じ文）は、後ろが関数の名前だけのとき
pub(super) fn keyword<'c>(c: &'c [char], names: &Names) -> Option<(&'static str, &'c [char])> {
    let c = trimmed(c);
    if let Some(k) = KEYWORDS.iter().find(|k| starts(c, k)) {
        let name = &k[1..k.len() - 1];
        return (!(names.known)(name) && (names.function)(name).is_none()).then(|| (name, trimmed(&c[k.chars().count()..])));
    }
    if !starts(c, "Im") {
        return None;
    }
    let rest = trimmed(&c[2..]);
    let f = single(unwrapped(rest, '(').unwrap_or(rest))?;
    (names.function)(&f).map(|_| ("ran", rest))
}

impl Names<'_> {
    /// 数・点の式として読めて、集合・座標・知らない関数を使っていないか
    fn is_value(&self, c: &[char]) -> bool {
        let Ok(e) = crate::parser::parse_with(&text(c), &[]) else { return false };
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        let toks = tokens(c).unwrap_or_default();
        // 関数の値 γ(2) は点・数。関数の名前だけ（f + A の f）は違う
        let called = |v: &str| toks.windows(2).all(|w| !matches!(&w[0].tok, Tok::Var(n) if n == v) || w[1].tok == Tok::LParen);
        !vars.iter().any(|v| {
            let coordinate = crate::equation::coord_index(v).is_some() || crate::equation::is_param_var(v);
            let function = (self.function)(v).is_some() && !called(v);
            v.starts_with(OPEN) || (self.listed)(v) || !(self.known)(v) && (coordinate || function || (self.set)(v).is_some())
        })
    }

    /// 倍率として読めるか（測度 λ(A)・関数 f(A) を倍率と間違えない）
    fn is_factor(&self, c: &[char]) -> bool {
        let last = tokens(c).and_then(|t| t.into_iter().rev().nth(1));
        let measure = matches!(last, Some(Token { tok: Tok::Var(n), .. }) if crate::parser::notation::MEASURE_NAMES.contains(&n.as_str()) && !(self.known)(&n));
        !measure && !c.is_empty() && self.is_value(c)
    }

    /// 決めていない名前があるか（確率 `P(A)`・外容積 `conj(J)(A)`・積測度 `(mu×nu)(A)` を、倍率と間違えない）
    fn has_unknown(&self, c: &[char]) -> bool {
        tokens(c).into_iter().flatten().any(|t| matches!(t.tok, Tok::Var(n) if !(self.known)(&n)))
    }

    fn all(&self, c: &[char], by: &str) -> Kind {
        let kinds: Vec<Kind> = split(c, by).into_iter().map(|p| self.kind(p)).collect();
        if kinds.contains(&Kind::No) { Kind::No } else { Kind::Sure }
    }

    /// 点の並びの凸包 `{hull}(P)` か
    fn is_hull(&self, c: &[char]) -> bool {
        starts(c, "{hull}") && !(self.known)("hull") && (self.function)("hull").is_none() && unwrapped(trimmed(&c["{hull}".len()..]), '(').is_some()
    }

    /// 項 1 つが集合か
    pub(super) fn kind(&self, c: &[char]) -> Kind {
        let c = trimmed(c);
        if c.is_empty() {
            return Kind::No;
        }
        let key = (self.marked, c.iter().collect::<String>());
        if let Some(k) = self.kinds.borrow().get(&key) {
            return *k;
        }
        let kind = self.look(c);
        self.kinds.borrow_mut().insert(key, kind);
        kind
    }

    /// [`Names::kind`] の中身（`c` は空でなく、前後の空白も無い）
    fn look(&self, c: &[char]) -> Kind {
        if keyword(c, self).is_some() || unwrapped(c, OPEN).is_some() {
            return Kind::Sure;
        }
        let top = outside(c);
        if top.iter().any(|&k| JOINS.contains(c[k])) {
            return self.all(c, JOINS);
        }
        if top.iter().any(|&k| c[k] == '×') {
            let parts = split(c, "×");
            // (1,2)×(3,4) は外積
            return if parts.iter().all(|p| p.first() == Some(&'(')) && !parts.iter().any(|p| self.kind(p) == Kind::Sure) { Kind::No } else { self.all(c, "×") };
        }
        if unwrapped(c, '⦃').is_some() {
            return Kind::Sure;
        }
        if let [symbol] = c {
            if "ℝℤℕℚℂ∅".contains(*symbol) {
                return Kind::Sure;
            }
        }
        for suffix in ["ᶜ", "^(c)", "^(°)", "°"] {
            let n = suffix.chars().count();
            if c.len() > n && c[c.len() - n..].iter().collect::<String>() == suffix {
                return self.kind(&c[..c.len() - n]);
            }
        }
        for head in ["∂", "∁", "@cl", "@interior", "@ext", "@relcl", "@relint", "@relbd", "@relext", "conj"] {
            if starts(c, head) {
                return self.kind(&c[head.chars().count()..]);
            }
        }
        // 番号・点ごとの集合の 1 つ F_2・F(3)（SN16）・点の並びの凸包 {hull}(P)（文書 25 の FV12）
        if let Some(t) = tokens(c) {
            if let Some(own) = crate::views::families::whole(&t) {
                return if own { Kind::Sure } else { Kind::Maybe };
            }
            // その 1 つの像 f(C_n)（集合の漸化式。SN17）
            if let [Token { tok: Tok::Var(f), .. }, Token { tok: Tok::LParen, .. }, inner @ .., Token { tok: Tok::RParen, .. }, Token { tok: Tok::Eof, .. }] = t.as_slice() {
                if (self.function)(f).is_some() && crate::views::families::whole(inner).is_some() {
                    return Kind::Sure;
                }
            }
        }
        if self.is_hull(c) {
            return Kind::Sure;
        }
        if let Some(n) = single(c) {
            if (self.listed)(&n) {
                return Kind::Maybe;
            }
            return match (self.set)(&n) {
                Some(_) if (self.known)(&n) => Kind::No,
                Some(s) => if one(&s) { Kind::Maybe } else { Kind::Sure },
                None => Kind::No,
            };
        }
        // 区間・点・括弧
        let last = c[c.len() - 1];
        if matches!(c[0], '(' | '[') && matches!(last, ')' | ']') && close(c, 0) == Some(c.len() - 1) {
            let inner = &c[1..c.len() - 1];
            let ends = split(inner, ",");
            if ends.len() == 1 {
                return if c[0] == '(' && last == ')' { self.arithmetic(inner, Place::Row).map_or_else(|| self.kind(inner), |_| Kind::Sure) } else { Kind::No };
            }
            if listed_points(c).is_some() {
                return Kind::Maybe;
            }
            let numbers = ends.len() == 2 && ends.iter().all(|e| e.first() != Some(&'(') || unwrapped(e, '(').is_some_and(|i| split(i, ",").len() == 1));
            if !numbers || !ends.iter().all(|e| e.contains(&'∞') || self.is_value(e)) {
                return Kind::No;
            }
            let half = (c[0] == '(') != (last == ')');
            return if half || inner.contains(&'∞') { Kind::Sure } else { Kind::Maybe };
        }
        Kind::No
    }

    /// 項を、倍率と集合に分ける
    fn factor(&self, c: &[char], by: &mut Vec<(String, bool)>) -> Option<(String, Kind)> {
        let c = trimmed(c);
        match self.kind(c) {
            Kind::No => {}
            k => return Some((text(c), k)),
        }
        // 割り算 A/2・(A+B)/(2)
        if let Some(k) = outside(c).into_iter().rev().find(|&k| c[k] == '/') {
            if self.is_factor(&c[k + 1..]) {
                by.push((text(&c[k + 1..]), true));
                return self.factor(&c[..k], by);
            }
        }
        // 2A・a(A+B)・((1)/(2))A
        let top = outside(c);
        for t in tokens(c)?.iter().filter(|t| t.pos > 0 && top.contains(&t.pos)) {
            let mut head = trimmed(&c[..t.pos]);
            if let [h @ .., '*' | '·'] = head {
                head = trimmed(h);
            }
            let rest = &c[t.pos..];
            let kind = self.kind(rest);
            // 2(0,1) は点の 2 倍
            if (kind == Kind::Sure || kind == Kind::Maybe && rest[0] != '(') && !self.has_unknown(head) && self.is_factor(head) {
                by.push((text(head), false));
                return Some((text(rest), kind));
            }
        }
        // (A+B)·2
        let k = outside(c).into_iter().rev().find(|&k| matches!(c[k], '*' | '·'))?;
        self.is_factor(&c[k + 1..]).then(|| by.push((text(&c[k + 1..]), false)))?;
        self.factor(&c[..k], by)
    }

    /// 集合の和・差・倍（`A+B`・`2A-(1,2)`）なら、その項。今までの読み方のある形は None
    pub(super) fn arithmetic(&self, c: &[char], place: Place) -> Option<Vec<Term>> {
        let c = trimmed(c);
        if keyword(c, self).is_some_and(|(k, _)| k.starts_with("arg")) {
            return Some(vec![Term::Set { minus: false, by: Vec::new(), set: text(c) }]);
        }
        let mut cuts = vec![(0, false)];
        let mut ready = false;
        for k in outside(c) {
            if ready && matches!(c[k], '+' | '-' | '−') {
                cuts.push((k + 1, c[k] != '+'));
                ready = false;
            } else if !c[k].is_whitespace() {
                // 前が演算の記号なら、符号
                ready = !matches!(c[k], '+' | '-' | '−' | '*' | '·' | '/' | '^');
            }
        }
        let (mut terms, mut kinds) = (Vec::new(), Vec::new());
        let mut texts = Vec::new();
        for (i, &(from, mut minus)) in cuts.iter().enumerate() {
            let to = cuts.get(i + 1).map_or(c.len(), |n| n.0 - 1);
            let mut part = trimmed(&c[from..to]);
            while let [s @ ('+' | '-' | '−'), rest @ ..] = part {
                minus ^= *s != '+';
                part = trimmed(rest);
            }
            let mut by = Vec::new();
            match self.factor(part, &mut by) {
                Some((set, kind)) => {
                    kinds.push(kind);
                    texts.push(set.clone());
                    terms.push(Term::Set { minus, by, set });
                }
                None if self.is_value(part) => terms.push(Term::Point { minus, text: text(part) }),
                None => return None,
            }
        }
        let sure = kinds.contains(&Kind::Sure) || kinds.len() > 1 && self.marked && texts.iter().filter(|t| t.starts_with('[')).count() == kinds.len();
        let list = |t: &String| single(&t.chars().collect::<Vec<_>>()).is_some_and(|n| (self.listed)(&n));
        let written = kinds.contains(&Kind::Maybe) && !texts.iter().all(|t| t.starts_with('(') || list(t));
        if !(sure || place == Place::Set && written) {
            return None;
        }
        // 保存した行の {0,2}+[0,1) は (0,2)+[0,1) と届き、開区間 (0,2) と見分けられないので読まない（新しく打った行は印が付く）
        let bracket = |t: &String| t.starts_with(['(', '[']);
        let braces = |t: &String| t.starts_with('(') && listed_points(&t.chars().collect::<Vec<_>>()).is_none();
        if place == Place::Row && !self.marked && texts.iter().zip(&kinds).any(|(t, k)| *k == Kind::Maybe && braces(t)) && texts.iter().all(bracket) {
            return None;
        }
        // 1 つの集合だけ
        if let [Term::Set { minus: false, by, set }] = terms.as_slice() {
            if by.is_empty() {
                let c: Vec<char> = set.chars().collect();
                return keyword(&c, self).is_some().then_some(terms);
            }
        }
        // 今までの集合の書き方と、数の集合だけの 2ℤ+1・ℤ+√2ℤ・2(ℤ×ℤ)（views/numbers/scaled.rs）
        // ℝ+iℝ は複素数の式の集合（views/numbers/strips.rs）
        if texts.iter().all(|t| t.contains(['ℤ', 'ℕ', 'ℚ'])) || crate::views::numbers::is_strip(&text(c)) || crate::parser::parse_set(&text(c), &[]).is_ok() {
            return None;
        }
        // 要素ごとの計算 A+1・2A（views/lines.rs）
        if place == Place::Row && texts.len() == 1 && self.elementwise(&texts[0]) {
            return None;
        }
        Some(terms)
    }

    /// 要素ごとの計算の道が読む集合か: 数の集合の名前と、書き並べた有限集合
    fn elementwise(&self, set: &str) -> bool {
        let c: Vec<char> = set.chars().collect();
        match single(&c) {
            Some(n) => (self.set)(&n).is_some_and(|s| self.dims(&s) == Some(1)),
            None => unwrapped(&c, '⦃').is_some_and(|i| !i.contains(&'∣')),
        }
    }

    /// 集合の成分の数
    pub(super) fn dims(&self, s: &SetE) -> Option<usize> {
        let look = |n: &str| -> Option<SetE> {
            let k = match super::content(n) {
                Some(t) => self.dims_of(t)?,
                None if crate::views::data::plane::is_hull(n) => 2,
                None => return (self.set)(n),
            };
            Some(SetE::Builder { point: crate::logic::standard_point(k).ok()?, cond: Box::new(crate::parser::Formula::True) })
        };
        crate::logic::arity(s, &look).ok()
    }

    /// 集合の計算の文の、成分の数
    pub(super) fn dims_of(&self, t: &str) -> Option<usize> {
        let c: Vec<char> = t.chars().collect();
        let c = trimmed(&c);
        if let Some(list) = listed_points(c) {
            return self.dims(&crate::parser::parse_set(&list, &[]).ok()?);
        }
        if let Some((k, rest)) = keyword(c, self) {
            let inner = unwrapped(rest, '(').unwrap_or(rest);
            return match k {
                "dom" | "supp" => Some(single(inner).map_or(1, |f| (self.function)(&f).unwrap_or(1))),
                "ran" => Some(1),
                "conv" => self.dims_of(&text(inner)).or(Some(2)),
                "polar" => Some(2),
                _ => {
                    let head = split(unwrapped(&rest[1..=close(rest, 1)?], '(')?, "∈");
                    self.dims_of(&text(head.get(1)?))
                }
            };
        }
        if let Some(terms) = self.arithmetic(c, Place::Set) {
            return terms.iter().find_map(|t| if let Term::Set { set, .. } = t { self.dims_of(set) } else { None });
        }
        self.dims(&crate::parser::parse_set(&self.mark(c, Place::Set, &[]).ok()?, &[]).ok()?)
    }

    /// 文の中の集合の計算を `⟪…⟫` に、距離 `d(p,A)` を `@setdist(p,⟪A⟫)` に替える。`bound` は、外で束縛している名前
    pub(super) fn mark(&self, c: &[char], place: Place, bound: &[String]) -> Result<String, String> {
        let mut bound = bound.to_vec();
        // 括弧の外の区切りで分ける
        let mut pieces: Vec<(usize, usize, Option<char>)> = Vec::new();
        let (mut from, mut before) = (0, None);
        let mut skip = 0;
        for k in outside(c) {
            if k < skip {
                continue;
            }
            if let Some(q) = (c[k] == '@').then(|| QUANTIFIED.iter().find(|q| starts(&c[k..], q))).flatten() {
                let open = (k + q.len()..c.len()).find(|&j| !c[j].is_whitespace()).filter(|&j| c[j] == '(');
                if let Some(end) = open.and_then(|o| close(c, o)) {
                    let head = &c[open.unwrap_or(k)..=end];
                    bound.extend(tokens(head).into_iter().flatten().find_map(|t| if let Tok::Var(v) = t.tok { Some(v) } else { None }));
                    pieces.push((from, k, before));
                    // 頭はそのまま
                    pieces.push((k, end + 1, Some('@')));
                    from = end + 1;
                    before = Some(if q.starts_with("@big") { '∪' } else { ',' });
                    skip = end + 1;
                }
                continue;
            }
            // ∂A + B は (∂A) + B: 境界の印は、和の項の中身（文書 26 の SN22）
            let summed = c[k] == '∂' && {
                let stop = outside(&c[k..]).into_iter().find(|&j| RELATIONS.contains(c[k + j]) || JOINS.contains(c[k + j]) || LOGIC.contains(c[k + j])).map_or(c.len(), |j| k + j);
                outside(&c[k..stop]).into_iter().any(|j| matches!(c[k + j], '+' | '-' | '−'))
            };
            // 2∂A の ∂A は、倍率の掛かる項
            let scaled = c[k] == '∂' && c[..k].iter().rev().find(|c| !c.is_whitespace()).is_some_and(|p| p.is_alphanumeric() || matches!(p, ')' | '}' | '*' | '·'));
            if summed || scaled {
                continue;
            }
            if RELATIONS.contains(c[k]) || JOINS.contains(c[k]) || LOGIC.contains(c[k]) || "∂∁ᶜ".contains(c[k]) {
                pieces.push((from, k, before));
                // ≤ は `<=` でも届く
                let two = matches!(c[k], '<' | '>') && c.get(k + 1) == Some(&'=');
                (from, before) = (k + 1 + usize::from(two), Some(c[k]));
                skip = from;
            }
        }
        pieces.push((from, c.len(), before));
        let whole = pieces.iter().filter(|p| p.0 < p.1).count() == 1;
        let mut out = String::new();
        let mut done = 0;
        for (i, &(from, to, before)) in pieces.iter().enumerate() {
            out.extend(&c[done..from]);
            done = to;
            let part = &c[from..to];
            if before == Some('@') {
                out.extend(part);
                continue;
            }
            let after = pieces.get(i + 1).and_then(|p| p.2);
            let joins = |x: Option<char>, set: &str| x.is_some_and(|x| JOINS.contains(x) || set.contains(x));
            let here = if joins(before, "∈∉⊂⊆⊊⊃⊇⊋⊄⊈⊅⊉∂∁") || joins(after, "∋⊂⊆⊊⊃⊇⊋⊄⊈⊅⊉ᶜ") {
                Place::Set
            } else if before == Some('=') || after == Some('=') {
                let other = if before == Some('=') { pieces.get(i.wrapping_sub(1)) } else { pieces.get(i + 1) };
                let sets = other.is_some_and(|p| self.kind(&c[p.0..p.1]) == Kind::Sure || self.arithmetic(&c[p.0..p.1], Place::Row).is_some() || unwrapped(trimmed(&c[p.0..p.1]), '[').is_some());
                if sets { Place::Equal } else { Place::Value }
            } else if whole {
                place
            } else {
                Place::Value
            };
            out.push_str(&self.mark_piece(part, here, &bound)?);
        }
        Ok(out)
    }

    fn mark_piece(&self, c: &[char], place: Place, bound: &[String]) -> Result<String, String> {
        let inner = trimmed(c);
        if inner.is_empty() || inner.contains(&OPEN) && unwrapped(inner, OPEN).is_some() {
            return Ok(c.iter().collect());
        }
        if place != Place::Value && (self.arithmetic(inner, place).is_some() || self.hulls && self.is_hull(inner)) {
            let used = free_names(inner);
            if let Some(b) = bound.iter().find(|b| used.contains(b)) {
                return Err(format!("集合の計算 {} の中で、外側の番号・要素の名前 {b} は、まだ使えません", shown(&text(inner))));
            }
            return Ok(wrapped(&text(inner), false));
        }
        if let Some(i) = unwrapped(inner, '(') {
            return Ok(format!("({})", self.mark(i, place, bound)?));
        }
        let mut out = String::new();
        let mut k = 0;
        let toks = tokens(c).unwrap_or_default();
        while k < c.len() {
            if let Some((s, end)) = self.supporting(&toks, c, k, bound)? {
                out.push_str(&s);
                k = end;
                continue;
            }
            let made = matches!(c[k], OPEN | OPEN_VALUE);
            if !is_open(c[k]) || made {
                let end = if made { close(c, k).map_or(c.len(), |e| e + 1) } else { k + 1 };
                out.extend(&c[k..end]);
                k = end;
                continue;
            }
            let Some(end) = close(c, k) else {
                out.extend(&c[k..]);
                break;
            };
            let body = &c[k + 1..end];
            if c[k] == '(' {
                if let Some(d) = self.distance(&toks, k, body, bound)? {
                    // 頭の `d`・`@dist` を外す
                    let head = toks.iter().rev().find(|t| t.pos < k).map_or(k, |t| t.pos);
                    out.truncate(out.char_indices().nth(out.chars().count() - (k - head)).map_or(out.len(), |x| x.0));
                    out.push_str(&d);
                    k = end + 1;
                    continue;
                }
            }
            // 測度 λ(A+B) の中は集合
            let head = toks.iter().rev().find(|t| t.pos < k);
            let measured = matches!(head, Some(Token { tok: Tok::Var(n), .. }) if (crate::parser::notation::MEASURE_NAMES.contains(&n.as_str()) || matches!(n.as_str(), "length" | "area" | "volume")) && !(self.known)(n));
            // 大きさ |A+B| の中も
            let sized = matches!(head, Some(Token { tok: Tok::Op(n), .. }) if matches!(n.as_str(), "measure" | "length" | "area" | "volume" | "size")) || matches!(head, Some(Token { tok: Tok::Func(crate::functions::Func::Abs), .. }));
            // 閉包・内部・外部 conj(A+B)・@interior(A+B) の中も、集合の計算なら（共役 conj(z+1) は集合が無いので、そのまま）
            let near = matches!(head, Some(Token { tok: Tok::Op(n), .. }) if crate::parser::TOPOLOGY_OPS.contains(&n.as_str())) || matches!(head, Some(Token { tok: Tok::Func(crate::functions::Func::Conj), .. }));
            // 後ろに付ける内部・補集合 (A+B)^(°)・(A+B)^(c)
            let after: String = c[end + 1..].iter().filter(|x| !x.is_whitespace()).take(4).collect();
            let near = near || matches!(after.as_str(), "^(°)" | "^(c)") || after.starts_with('ᶜ');
            let near = near && c[k] == '(' && self.arithmetic(body, Place::Row).is_some();
            let mut inside = bound.to_vec();
            if c[k] == '⦃' {
                if let [point, _, ..] = split(body, "∣").as_slice() {
                    inside.extend(free_names(point));
                }
            }
            let marked = self.mark(body, if measured || sized || near { Place::Row } else { Place::Value }, &inside)?;
            out.push(c[k]);
            out.push_str(&if c[k] == '⦃' { self.opened_point(marked) } else { marked });
            out.push(c[end]);
            k = end + 1;
            // 集合の計算の肩の c は補集合（集合の c 乗は無い）
            if near && after == "^(c)" {
                out.push('ᶜ');
                k += c[k..].iter().position(|x| *x == ')').map_or(0, |p| p + 1);
            }
        }
        Ok(out)
    }

    /// `at` から始まる支持関数 `h_(A)(向き)`・幅 `w_(A)(向き)`・`{width}(A,向き)`・`{width}(A)`（A が集合で、名前を利用者が決めていないとき）を
    /// `@supportof(向き,⟬A⟭)`・`@widthof(…)` に。2 つ目は、その後ろの位置（文書 30 の DF10）
    fn supporting(&self, toks: &[Token], c: &[char], at: usize, bound: &[String]) -> Result<Option<(String, usize)>, String> {
        const WIDTH: &str = "{width}";
        let mine = |n: &str| (self.known)(n) || (self.function)(n).is_some() || (self.set)(n).is_some();
        let next = |k: usize| (k..c.len()).find(|&j| !c[j].is_whitespace()).filter(|&j| c[j] == '(');
        let (set, to, op, end) = if starts(&c[at..], WIDTH) && !mine("width") {
            let Some(open) = next(at + WIDTH.len()) else { return Ok(None) };
            let Some(end) = close(c, open) else { return Ok(None) };
            match split(&c[open + 1..end], ",").as_slice() {
                [a] => (*a, None, "widthof", end),
                [a, to @ ..] if to.len() <= 2 => (*a, Some(trimmed(&c[open + 1 + a.len()..end])), "widthof", end),
                _ => return Ok(None),
            }
        } else {
            let name = match c[at] {
                'h' => "h",
                'w' => "w",
                _ => return Ok(None),
            };
            if !starts(&c[at + 1..], "_(") || !toks.iter().any(|t| t.pos == at && matches!(&t.tok, Tok::Var(v) if v == name)) || mine(name) {
                return Ok(None);
            }
            let Some(inner) = close(c, at + 2) else { return Ok(None) };
            let set = trimmed(&c[at + 3..inner]);
            if single(set).is_some_and(|s| mine(&format!("{name}{s}")) || mine(&format!("{name}_{s}"))) {
                return Ok(None);
            }
            let Some(open) = next(inner + 1) else { return Ok(None) };
            let Some(end) = close(c, open) else { return Ok(None) };
            (set, Some(&c[open + 1..end]), if name == "h" { "supportof" } else { "widthof" }, end)
        };
        if set.is_empty() || !(self.kind(set) != Kind::No || self.arithmetic(set, Place::Set).is_some()) {
            return Ok(None);
        }
        let used = free_names(set);
        if let Some(b) = bound.iter().find(|b| used.contains(b)) {
            return Err(format!("支持関数の集合 {} の中で、外側の番号・要素の名前 {b} は、まだ使えません", shown(&text(set))));
        }
        let set = wrapped(&text(set), true);
        let Some(to) = to else { return Ok(Some((format!("@{op}({set})"), end + 1))) };
        // {width}(A, a, b) の残りは「, a, b」
        let to = trimmed(if let [',', rest @ ..] = to { rest } else { to });
        let several = split(to, ",").len() > 1;
        let to = self.mark(to, Place::Value, bound)?;
        Ok(Some((if several { format!("@{op}(({to}),{set})") } else { format!("@{op}({to},{set})") }, end + 1)))
    }

    /// `d(p,A)`・`@dist(p,A)`（A が集合のとき）
    fn distance(&self, toks: &[Token], open: usize, body: &[char], bound: &[String]) -> Result<Option<String>, String> {
        let head = toks.iter().rev().find(|t| t.pos < open).map(|t| &t.tok);
        if !matches!(head, Some(Tok::Op(n)) if n == "dist") && !matches!(head, Some(Tok::Var(n)) if n == "d" && (self.function)("d").is_none()) {
            return Ok(None);
        }
        let args = split(body, ",");
        let [p, s] = args.as_slice() else { return Ok(None) };
        let set = self.kind(s) == Kind::Sure || self.arithmetic(s, Place::Set).is_some() || self.kind(s) == Kind::Maybe && (s.first() != Some(&'(') || listed_points(s).is_some());
        if !set {
            return Ok(None);
        }
        let used = free_names(s);
        if let Some(b) = bound.iter().find(|b| used.contains(b)) {
            return Err(format!("距離の相手の集合 {} の中で、外側の番号・要素の名前 {b} は、まだ使えません", shown(&text(s))));
        }
        let wrap = |t: &[char]| wrapped(&text(t), true);
        let p = if self.kind(p) == Kind::Sure { wrap(p) } else { self.mark(p, Place::Value, bound)? };
        Ok(Some(format!("@setdist({p},{})", wrap(s))))
    }

    /// `p∣@setdist(p,⟪A⟫)<1` の点の名前 p を、A の成分の数の組 (x, y) に開く
    fn opened_point(&self, body: String) -> String {
        let c: Vec<char> = body.chars().collect();
        let parts = split(&c, "∣");
        let [point, cond] = parts.as_slice() else { return body };
        let Some(name) = single(point) else { return body };
        // 距離の相手の集合から、成分の数
        let key: Vec<char> = format!("@setdist({name},{OPEN_VALUE}").chars().collect();
        let at = (0..cond.len()).find(|&k| cond[k..].starts_with(&key));
        let dims = at.and_then(|k| {
            let (name, _) = super::token(cond, k + key.len() - 1)?;
            self.dims_of(super::content(&name)?)
        });
        let Some(k @ 1..=3) = dims else { return body };
        // 数直線の集合からの距離なら、点の名前は座標 x に
        let to = ["x", "(x,y)", "(x,y,z)"][k - 1];
        let Some(toks) = tokens(&c) else { return body };
        let coordinates = ["x", "y", "z"];
        if toks.iter().any(|t| matches!(&t.tok, Tok::Var(v) if *v != name && coordinates[..k].contains(&v.as_str()))) {
            return body;
        }
        let mut out = String::new();
        let mut from = 0;
        for w in toks.windows(2) {
            if matches!(&w[0].tok, Tok::Var(v) if *v == name) {
                out.extend(&c[from..w[0].pos]);
                out.push_str(to);
                // 名前の字の数だけ進む（`{…}` の名前は次の字句まで）
                from = if c[w[0].pos] == '{' { (w[0].pos..c.len()).find(|&j| c[j] == '}').map_or(w[1].pos, |j| j + 1) } else { w[0].pos + name.chars().count().min(w[1].pos - w[0].pos) };
            }
        }
        out.extend(&c[from.min(c.len())..]);
        out
    }
}

/// 保存した行で丸括弧になって届く、点の波括弧の並び `((0,0),(2,0))` なら、波括弧の文
pub(super) fn listed_points(c: &[char]) -> Option<String> {
    let mut inner = unwrapped(trimmed(c), '(')?;
    while let Some(i) = unwrapped(trimmed(inner), '(').filter(|i| split(i, ",").len() > 1 && split(inner, ",").len() == 1) {
        inner = i;
    }
    let parts = split(inner, ",");
    let point = |p: &&[char]| unwrapped(p, '(').is_some_and(|i| split(i, ",").len() > 1);
    (parts.len() > 1 && parts.iter().all(point)).then(|| format!("⦃{}⦄", parts.iter().map(|p| text(p)).collect::<Vec<_>>().join(",")))
}

/// 要素 1 つ（数）の集合か
fn one(s: &SetE) -> bool {
    match s {
        SetE::Finite(v) => v.len() == 1 && !matches!(v[0], Expr::Tuple(_)),
        SetE::Builder { point: Expr::Var(v), cond } => matches!(&**cond, crate::parser::Formula::In(Expr::Var(w), s) if v == w && one(s)),
        _ => false,
    }
}

/// 文に出る名前。波括弧 ⦃点∣条件⦄ が自分で束縛する名前は除く
fn free_names(c: &[char]) -> Vec<String> {
    let names = |c: &[char]| -> Vec<String> { tokens(c).into_iter().flatten().filter_map(|t| if let Tok::Var(v) = t.tok { Some(v) } else { None }).collect() };
    let mut out = names(c);
    for k in 0..c.len() {
        if c[k] == '⦃' {
            if let Some(end) = close(c, k) {
                if let [point, _, ..] = split(&c[k + 1..end], "∣").as_slice() {
                    let own = names(point);
                    out.retain(|n| !own.contains(n));
                }
            }
        }
    }
    out
}

/// 誤りの文に出す形（集合の括弧だけ、書いた記号に）
pub(super) fn shown(t: &str) -> String {
    t.replace('⦃', "{").replace('⦄', "}").replace('∣', " | ").replace("{dom}", "dom").replace("{ran}", "ran").replace("{supp}", "supp").replace("{conv}", "conv").replace("{hull}", "hull").replace("{polar}", "polar").replace("{argmin}", "argmin").replace("{argmax}", "argmax")
}

/// 定義の行 `名前=右辺`（右辺に、括弧の外の関係の無いもの）の、頭の長さ（= まで）
fn definition(c: &[char]) -> Option<usize> {
    let at = c.iter().position(|x| *x == '=')?;
    let name = crate::expand::set_def_name(&text(&c[..at]));
    let simple = !name.is_empty() && name.chars().all(char::is_alphanumeric) && crate::expand::definable(&name);
    let rest = &c[at + 1..];
    (simple && !outside(rest).iter().any(|&k| RELATIONS.contains(rest[k]) || "∧∨⇒⇔;,".contains(rest[k]))).then_some(at + 1)
}

/// 行の文を書き直す。集合の計算・距離が無ければ None。2 つ目は、行の全体（定義なら右辺）が集合か
pub(super) fn line(source: &str, names: &Names) -> Result<Option<(String, bool)>, String> {
    let c: Vec<char> = source.chars().collect();
    let at = definition(&c).unwrap_or(0);
    let body = &c[at..];
    // `C=(([0,1]+[2,3]))` は、新しく打った行の区間の和（`latex.ts` の `latexToSetText`）
    let typed = at > 0 && unwrapped(body, '(').and_then(|i| unwrapped(i, '(')).is_some();
    let names = &Names { marked: names.marked || typed, ..*names };
    let mut new = names.mark(body, Place::Row, &[])?;
    if new.contains("{hull}") && new.contains([OPEN, OPEN_VALUE]) {
        new = Names { hulls: true, ..*names }.mark(body, Place::Row, &[])?;
    }
    let solid = |c: &char| !c.is_whitespace();
    if new.chars().filter(solid).eq(body.iter().copied().filter(solid)) {
        return Ok(None);
    }
    let near = |k: usize| crate::parser::TOPOLOGY_OPS.iter().chain([&crate::parser::DERIVED]).any(|op| starts(&body[k + 1..], op));
    let bare = !outside(body).iter().any(|&k| RELATIONS.contains(body[k]) || "∧∨¬⇒⇐⇔⊕⊙⊼⊽;,".contains(body[k]) || body[k] == '@' && !near(k));
    // argmin_{v} ‖Av − b‖ の後ろの @norm(…) は、最小にする式の中（行の全体が 1 つの集合）
    let whole = || {
        let text: Vec<char> = new.trim().chars().collect();
        let head: String = body.iter().skip_while(|c| c.is_whitespace()).take(8).collect();
        matches!(head.as_str(), "{argmin}" | "{argmax}") && super::token(&text, 0).is_some_and(|(_, end)| end + 1 == text.len())
    };
    let set = (bare || whole()) && crate::parser::parse_set(&new, &[]).is_ok();
    Ok(Some((format!("{}{new}", c[..at].iter().collect::<String>()), set)))
}

/// 全部の行で呼ばれるので、字の並びだけで早く返す: 集合の計算・距離があるかもしれないか
pub(super) fn maybe(source: &str) -> bool {
    if KEYWORDS.iter().any(|k| source.contains(k)) || source.contains("Im") || source.contains("{hull}") || source.contains("d(") || source.contains("@dist") || source.contains("h_(") || source.contains("w_(") || source.contains("{width}") {
        return true;
    }
    let sum = source.contains(['+', '-', '−', '/', '*', '·']);
    let set = source.contains(['⦃', '[', '∈', 'ℝ', 'ℤ']) || source.contains(|c: char| c.is_uppercase() || c == '{');
    // 倍 2A・a[0,1)
    let mut before = ' ';
    let multiple = source.chars().filter(|c| !c.is_whitespace()).any(|c| {
        let hit = (c.is_uppercase() || matches!(c, '[' | '⦃' | '(' | '∂')) && (before.is_alphanumeric() || before == ')');
        before = c;
        hit
    });
    set && (sum || multiple)
}
