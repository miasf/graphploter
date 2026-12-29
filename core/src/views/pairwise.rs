//! 添字の付いた集合の族の文（文書 42 の ST2）: 互いに素 $\forall i\in I\,\forall j\in I\,(i\ne j\Rightarrow A_i\cap A_j=\varnothing)$・被覆・分割・
//! 族のまま判定する決まり（ド・モルガン・$f^{-1}(\bigcup A_i)=\bigcup f^{-1}(A_i)$）。
//!
//! - 添字の集合が有限なら、組を全部入れて、1 つずつの文を**行に書いたときと同じ道**で調べる（[`truth`]）。偽なら、その組を反例に出す
//! - $\forall$ の無い $i\ne j\Rightarrow A_i\cap A_j=\varnothing$ は、集合 $I$ の行があれば、添字の文字が $I$ を動くと読む
//! - 添字が $\mathbb N$・$\mathbb Z$ の区間の族は、端が分数式で、隣の区間と重ならず同じ向きへ進むと示せるときだけ真（[`marching`]）。
//!   初めの数個に反例があれば偽。どちらでもなければ「決められません」
//! - 決まり（両辺とも ⋃・⋂ の式の等式）は、$x\in$ 左辺 と $x\in$ 右辺 の条件を同じ形にそろえて比べる（[`law`]）。同じになれば、**どの族でも**成り立つ。
//!   ならなければ、書いてある族で両辺を計算した答えで、行にそう書く（`textbook/index_sets.rs`）

use std::cell::RefCell;
use std::collections::BTreeMap;

use super::set_of_sets::{bare, braced, matching, name_of, outside, split};
use super::{Row, Shaped};
use crate::scene::Scene;
use crate::textbook::index_sets::{interval, put, Ratio};

/// 調べる組の数と時間 [ms] の限り
const MOST: usize = 4000;
const TIME: f64 = 1000.0;
/// 反例を探す、終わりの無い添字の数
const FIRST: i64 = 12;

// ---------------------------------------------------------------------------
// どの族でも成り立つ決まり
// ---------------------------------------------------------------------------

/// 点 $x$ が集合に入る条件
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Cond {
    /// 点（`x`・`f(x)`）が、名前の集合（添字つき）に入る・その否定
    In(String, String, bool),
    /// $f(t)=x$
    Hits(String),
    And(Vec<Cond>),
    Or(Vec<Cond>),
    /// すべて（偽なら、ある）・文字・動く範囲（点の文字なら空）
    Each(bool, String, String, Box<Cond>),
}

fn both(and: bool, parts: Vec<Cond>) -> Cond {
    let mut out: Vec<Cond> = Vec::new();
    for p in parts {
        match (p, and) {
            (Cond::And(v), true) | (Cond::Or(v), false) => out.extend(v),
            (p, _) => out.push(p),
        }
    }
    out.sort();
    out.dedup();
    if out.len() == 1 {
        return out.remove(0);
    }
    if and { Cond::And(out) } else { Cond::Or(out) }
}

impl Cond {
    fn uses(&self, v: &str) -> bool {
        let has = |t: &str| crate::parser::tokenize(t).is_ok_and(|toks| toks.iter().any(|t| matches!(&t.tok, crate::parser::Tok::Var(n) if n == v.trim_matches(['{', '}']))));
        match self {
            Cond::In(p, s, _) => has(p) || has(s),
            Cond::Hits(p) => has(p),
            Cond::And(c) | Cond::Or(c) => c.iter().any(|c| c.uses(v)),
            Cond::Each(_, _, r, c) => has(r) || c.uses(v),
        }
    }

    /// 量化を、文字を使わない部分の外へ出してそろえる
    fn each(all: bool, v: String, range: String, body: Cond) -> Cond {
        match (all, body) {
            // ∀i (P ∧ Q_i) = P ∧ ∀i Q_i、∃i (P ∨ Q_i) = P ∨ ∃i Q_i（添字の集合が空でないとき。空なら別に答える）
            (true, Cond::And(c)) => both(true, c.into_iter().map(|c| if c.uses(&v) { Cond::each(true, v.clone(), range.clone(), c) } else { c }).collect()),
            (false, Cond::Or(c)) => both(false, c.into_iter().map(|c| if c.uses(&v) { Cond::each(false, v.clone(), range.clone(), c) } else { c }).collect()),
            // ∃i (P ∧ Q_i) = P ∧ ∃i Q_i（∀ と ∨ も）
            (false, Cond::And(c)) => {
                let (own, free): (Vec<Cond>, Vec<Cond>) = c.into_iter().partition(|c| c.uses(&v));
                Cond::parted(false, v, range, own, free)
            }
            (true, Cond::Or(c)) => {
                let (own, free): (Vec<Cond>, Vec<Cond>) = c.into_iter().partition(|c| c.uses(&v));
                Cond::parted(true, v, range, own, free)
            }
            (_, body) => Cond::Each(all, v, range, Box::new(body)),
        }
    }

    fn parted(all: bool, v: String, range: String, own: Vec<Cond>, mut free: Vec<Cond>) -> Cond {
        if !own.is_empty() {
            free.push(Cond::Each(all, v, range, Box::new(both(!all, own))));
        }
        both(!all, free)
    }

    /// 並んだ ∃ を外へ（∃t (∃i P ∧ Q) = ∃i ∃t (P ∧ Q)）。返すのは、文字と範囲の並びと、残り
    fn pulled(self) -> (Vec<(String, String)>, Cond) {
        match self {
            Cond::Each(false, v, r, c) => {
                let (mut vars, c) = c.pulled();
                vars.push((v, r));
                (vars, c)
            }
            Cond::And(c) => {
                let mut vars = Vec::new();
                let parts = c
                    .into_iter()
                    .map(|c| {
                        let (v, c) = c.pulled();
                        vars.extend(v);
                        c
                    })
                    .collect();
                (vars, both(true, parts))
            }
            c => (Vec::new(), c),
        }
    }

    /// 束縛した文字の名前を、出る順の番号にそろえた文（`from` は番号の始まり）
    fn told(self) -> String {
        let (mut vars, body) = self.pulled();
        // 添字を先に、点の文字を後に
        vars.sort_by(|a, b| (a.1.is_empty(), &a.1, &a.0).cmp(&(b.1.is_empty(), &b.1, &b.0)));
        let mut text = match body {
            Cond::In(p, s, yes) => format!("{p}{}{s}", if yes { "∈" } else { "∉" }),
            Cond::Hits(p) => format!("{p}=x"),
            Cond::And(c) => {
                let mut v: Vec<String> = c.into_iter().map(Cond::told).collect();
                v.sort();
                format!("({})", v.join("∧"))
            }
            Cond::Or(c) => {
                let mut v: Vec<String> = c.into_iter().map(Cond::told).collect();
                v.sort();
                format!("({})", v.join("∨"))
            }
            Cond::Each(all, v, r, c) => format!("{}{v}∈{r}.{}", if all { "∀" } else { "∃" }, c.told()),
        };
        for (v, r) in vars {
            text = format!("∃{v}∈{r}.{text}");
        }
        text
    }
}

struct Laws {
    /// 束縛した文字の数
    count: usize,
}

impl Laws {
    /// `point` が集合の文に入る条件。読めない書き方があれば None。`yes` が偽なら、入らない条件
    fn member(&mut self, text: &str, point: &str, yes: bool) -> Option<Cond> {
        let t = bare(text);
        for (signs, and) in [(&['∪', '∖'][..], false), (&['∩'][..], true)] {
            if let Some((k, c)) = outside(t, |c| signs.contains(&c)).last() {
                let (a, b) = (&t[..*k], &t[k + c.len_utf8()..]);
                let (left, right) = (self.member(a, point, yes)?, self.member(b, point, if *c == '∖' { !yes } else { yes })?);
                let and = and || *c == '∖';
                return Some(both(and == yes, vec![left, right]));
            }
        }
        if t.contains(['△', '×', '+', '=']) {
            return None;
        }
        if let Some(rest) = t.strip_prefix("@bigcup(").or_else(|| t.strip_prefix("@bigcap(")) {
            let union = t.starts_with("@bigcup(");
            let open = "@bigcup".len();
            let close = open + matching(&t[open..])?;
            let (letter, range) = rest[..close - open - 1].split_once(';')?;
            let letter = letter.trim();
            // 文字の名前を、深さの番号に（左右で同じ名前になるように）
            let new = format!("{{index{}}}", self.count);
            self.count += 1;
            let body = put(t[close + 1..].trim(), letter, "ι")?.replace('ι', &new).replace(&format!("({new})"), &new).replace(&format!("_{new}"), &format!("_({new})"));
            let range: String = range.chars().filter(|c| !c.is_whitespace()).collect();
            let range = range.replacen(&format!("{letter}∈"), "", 1).replace(letter, "·");
            let c = self.member(&body, point, yes)?;
            self.count -= 1;
            return Some(Cond::each(union != yes, new, range, c));
        }
        // 補集合（⋃ の中身の肩 @bigcup(…)A^(c) は、上で中身の側に付けてある）
        for suffix in ["^(c)", "ᶜ"] {
            if let Some(a) = t.strip_suffix(suffix) {
                return self.member(a, point, !yes);
            }
        }
        // 像・逆像 f(…)・f^(-1)(…)
        if let Some(open) = t.find('(').filter(|k| *k > 0) {
            let head = t[..open].trim();
            if head.ends_with('^') && t[open..].starts_with("(-1)") {
                let rest = &t[open + "(-1)".len()..];
                let f = name_of(head.trim_end_matches('^'))?;
                let inner = (rest.starts_with(['(', '[']) && matching(rest) == Some(rest.len() - 1)).then(|| &rest[1..rest.len() - 1])?;
                return self.member(inner, &format!("{f}({point})"), yes);
            }
            if let Some(f) = name_of(head).filter(|n| n.starts_with(|c: char| c.is_lowercase())) {
                if matching(&t[open..]) != Some(t.len() - open - 1) || point != "x" {
                    return None;
                }
                let dot = "{dot}".to_string();
                let inner = self.member(&t[open + 1..t.len() - 1], &dot, true)?;
                if !yes {
                    return None;
                }
                return Some(Cond::each(false, dot.clone(), String::new(), both(true, vec![inner, Cond::Hits(format!("{f}({dot})"))])));
            }
        }
        // 区間・数の集合（[0,5]∖⋃…）
        let ends = t.starts_with(['[', '(']) && t.ends_with([']', ')']) && matching(t) == Some(t.len() - 1) && split(&t[1..t.len() - 1], |c| c == ',').len() == 2;
        if ends || matches!(t, "ℝ" | "ℤ" | "ℕ" | "ℚ") {
            return Some(Cond::In(point.to_string(), t.to_string(), yes));
        }
        // 集合の名前か、その添字 A_(i)
        let base = t.split("_(").next()?;
        let set = name_of(base).is_some_and(|n| n.starts_with(|c: char| c.is_uppercase())) && (base == t || matching(&t[base.len() + 1..]) == Some(t.len() - base.len() - 2));
        set.then(|| Cond::In(point.to_string(), t.to_string(), yes))
    }
}

thread_local! {
    /// どの族でも成り立つと分かった行の番号と、書いた文
    static KNOWN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

const LAW: &str = "@familylaw(";

/// 行が、どの族でも成り立つ決まり（両辺の条件が同じ形になる等式）なら、置き換える文
pub(crate) fn law(line: &str) -> Option<String> {
    let marks = outside(line, |c| "=≠⊆⊂⊊⊇⊃⊋⊄⊈∈∉⇒⇔∧∨<>≤≥".contains(c));
    let [(k, '=')] = marks[..] else { return None };
    let (a, b) = (&line[..k], &line[k + 1..]);
    // どちらの辺も演算のある式だけ（A=⋃… は定義かもしれない）
    if name_of(a.trim()).is_some() || !line.contains("@big") {
        return None;
    }
    let told = |t: &str| Laws { count: 0 }.member(t, "x", true).map(Cond::told);
    (told(a)? == told(b)?).then(|| {
        KNOWN.with(|n| {
            let mut n = n.borrow_mut();
            let at = n.iter().position(|l| l == line).unwrap_or_else(|| {
                n.push(line.into());
                n.len() - 1
            });
            format!("{LAW}{at})")
        })
    })
}

// ---------------------------------------------------------------------------
// 添字の組を入れて調べる文
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Stmt {
    /// すべて（偽なら、ある）・文字・範囲の文
    Each(bool, String, String, Box<Stmt>),
    Not(Box<Stmt>),
    And(Vec<Stmt>),
    Or(Vec<Stmt>),
    Same(Box<Stmt>, Box<Stmt>),
    Atom(String),
}

fn statement(text: &str) -> Option<Stmt> {
    let t = bare(text);
    for q in ["@forall", "@exists"] {
        let Some(rest) = t.strip_prefix(q).filter(|r| r.starts_with('(')) else { continue };
        let end = matching(rest).filter(|_| rest.is_char_boundary(1))?;
        let (v, s) = rest[1..end].split_once('∈')?;
        return Some(Stmt::Each(q == "@forall", name_of(v)?, s.trim().into(), Box::new(statement(&rest[end + 1..])?)));
    }
    for signs in ["⇔", "⇒", "∨", "∧"] {
        let hits = outside(t, |c| signs.contains(c));
        // 前に量化があれば、その中まで
        let Some(&(k, c)) = (if signs == "⇒" { hits.first() } else { hits.last() }) else { continue };
        let (a, b) = (statement(&t[..k])?, statement(&t[k + c.len_utf8()..])?);
        return Some(match c {
            '⇔' => Stmt::Same(Box::new(a), Box::new(b)),
            '⇒' => Stmt::Or(vec![Stmt::Not(Box::new(a)), b]),
            '∨' => Stmt::Or(vec![a, b]),
            _ => Stmt::And(vec![a, b]),
        });
    }
    if let Some(r) = t.strip_prefix('¬') {
        return Some(Stmt::Not(Box::new(statement(r)?)));
    }
    Some(Stmt::Atom(t.into()))
}

impl Stmt {
    fn put(&self, v: &str, by: &str) -> Option<Stmt> {
        let all = |c: &[Stmt]| c.iter().map(|c| c.put(v, by)).collect::<Option<Vec<_>>>();
        Some(match self {
            Stmt::Each(a, w, r, c) if w == v => Stmt::Each(*a, w.clone(), r.clone(), c.clone()),
            Stmt::Each(a, w, r, c) => Stmt::Each(*a, w.clone(), put(r, v, by)?, Box::new(c.put(v, by)?)),
            Stmt::Not(c) => Stmt::Not(Box::new(c.put(v, by)?)),
            Stmt::And(c) => Stmt::And(all(c)?),
            Stmt::Or(c) => Stmt::Or(all(c)?),
            Stmt::Same(a, b) => Stmt::Same(Box::new(a.put(v, by)?), Box::new(b.put(v, by)?)),
            Stmt::Atom(t) => Stmt::Atom(put(t, v, by)?),
        })
    }

    fn atoms<'s>(&'s self, out: &mut Vec<&'s str>) {
        match self {
            Stmt::Each(_, _, _, c) | Stmt::Not(c) => c.atoms(out),
            Stmt::And(c) | Stmt::Or(c) => c.iter().for_each(|c| c.atoms(out)),
            Stmt::Same(a, b) => {
                a.atoms(out);
                b.atoms(out);
            }
            Stmt::Atom(t) => out.push(t),
        }
    }
}

/// 行に書いた 1 つの文の真偽（はっきり決まるときだけ）。行と同じ道で読む
fn truth(row: &Row, text: &str) -> Result<Option<bool>, String> {
    crate::expand::isolated(|| {
        let mut own = [text.to_string()];
        // 添字を入れた後の ⋃・⋂・像の書き方も、行と同じに
        let made = crate::textbook::index_sets::settled(text, row.params)?;
        own[0] = made;
        crate::equation::compile_with(&own[0], row.params, row.space)?;
        let kind = crate::expand::kind_label().unwrap_or_default();
        Ok(if kind.starts_with("成り立つ（真）") { Some(true) } else if kind.starts_with("成り立たない（偽）") { Some(false) } else { None })
    })
}

struct Checker<'r, 'a> {
    row: &'r Row<'a>,
    known: BTreeMap<String, Option<bool>>,
    /// 数えた、入れた組の数
    seen: usize,
    until: f64,
    /// 終わりの無い添字を、初めの数個だけで見たか
    cut: bool,
}

type Found = (Option<bool>, Vec<(String, String)>);

impl Checker<'_, '_> {
    /// 真偽と、それを決めた文字の値（∀ の反例・∃ の例）
    fn eval(&mut self, s: &Stmt) -> Result<Found, String> {
        Ok(match s {
            Stmt::Atom(t) => {
                if let Some(v) = self.known.get(t) {
                    return Ok((*v, Vec::new()));
                }
                self.seen += 1;
                let late = if crate::mesh::fixed_timing() { self.seen > MOST } else { crate::timing::now_ms() > self.until };
                if late {
                    return Err(format!("計算が大きすぎます（{} 組まで調べました）", self.seen));
                }
                let v = truth(self.row, t)?;
                self.known.insert(t.clone(), v);
                (v, Vec::new())
            }
            Stmt::Not(c) => {
                let (v, at) = self.eval(c)?;
                (v.map(|v| !v), at)
            }
            Stmt::And(c) | Stmt::Or(c) => {
                let stop = matches!(s, Stmt::Or(_));
                let mut out = Some(!stop);
                for c in c {
                    match self.eval(c)? {
                        (Some(v), at) if v == stop => return Ok((Some(stop), at)),
                        (None, _) => out = None,
                        _ => {}
                    }
                }
                (out, Vec::new())
            }
            Stmt::Same(a, b) => {
                let (a, b) = (self.eval(a)?.0, self.eval(b)?.0);
                (a.zip(b).map(|(a, b)| a == b), Vec::new())
            }
            Stmt::Each(all, v, range, c) => {
                let (items, whole) = self.items(range)?;
                let mut out = Some(*all);
                if !whole {
                    self.cut = true;
                    out = None;
                }
                for i in items {
                    let one = c.put(v, &i).ok_or("文の中で、同じ文字を 2 回束縛しています")?;
                    match self.eval(&one)? {
                        (Some(x), at) if x != *all => return Ok((Some(!*all), std::iter::once((v.clone(), i)).chain(at).collect())),
                        (None, _) => out = None,
                        _ => {}
                    }
                }
                (out, Vec::new())
            }
        })
    }

    /// 動く集合の元の文と、それで全部か
    fn items(&self, range: &str) -> Result<(Vec<String>, bool), String> {
        match bare(range) {
            "ℕ" => return Ok(((1..=FIRST).map(|k| k.to_string()).collect(), false)),
            "ℤ" => return Ok(((0..=FIRST / 2).flat_map(|k| if k == 0 { vec!["0".to_string()] } else { vec![k.to_string(), format!("-{k}")] }).collect(), false)),
            _ => {}
        }
        let set = super::set_of_sets::set_of(range)?;
        let items = set.listed().ok().and_then(|s| s.items().map(|v| v.iter().map(super::set_of_sets::Item::written).collect::<Option<Vec<_>>>())).flatten();
        // 1 組の括弧だけの数は、括弧を外す
        let plain = |t: String| t.strip_prefix('(').and_then(|r| r.strip_suffix(')')).filter(|r| r.chars().all(|c| c.is_ascii_digit() || c == '-')).map(String::from).unwrap_or(t);
        items.map(|v| (v.into_iter().map(plain).collect(), true)).ok_or_else(|| format!("添字の集合 {} の元を並べられません", set.text()))
    }
}

/// 文の中の名前
fn words(text: &str) -> impl Iterator<Item = String> {
    use crate::parser::{Constant, Tok};
    crate::parser::tokenize(text).unwrap_or_default().into_iter().filter_map(|t| match t.tok {
        Tok::Var(v) => Some(v),
        Tok::Const(Constant::I) => Some("i".into()),
        Tok::Const(Constant::E) => Some("e".into()),
        _ => None,
    })
}

/// 文の中の、値の決まっていない添字の文字
fn free_letters(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (k, _) in text.match_indices("_(") {
        let Some(end) = matching(&text[k + 1..]) else { continue };
        for a in split(&text[k + 2..k + 1 + end], |c| c == ',') {
            let a = a.trim();
            let letter = a.chars().count() == 1 && a.starts_with(|c: char| c.is_ascii_lowercase());
            if letter && !crate::expand::is_slider(a) && !crate::expand::is_defined(a) && !out.iter().any(|o| o == a) {
                out.push(a.into());
            }
        }
    }
    out
}

/// 終わりの無い区間の族が、隣と重ならずに同じ向きへ進む（だから、どの 2 つも交わらない）と示せるか
fn marching(set: &str, letter: &str, whole: bool, lines: &[String]) -> bool {
    let Some([(a, a_open), (b, b_open)]) = interval(set, lines) else { return false };
    let (Some(a), Some(b)) = (Ratio::of(&a), Ratio::of(&b)) else { return false };
    let up = |low: i64| {
        let from = move |_: &str| low;
        // b(n) ≤ a(n+1) と、a が減らないこと。触れるだけなら、どちらかの端が開いていれば重ならない
        let (gap, step) = (a.next(letter).sub(&b), a.next(letter).sub(&a));
        gap.positive(&from, !(a_open || b_open)) && step.positive(&from, false)
            || (gap.is_zero() && (a_open || b_open)) && step.positive(&from, false)
    };
    let down = |low: i64| {
        let from = move |_: &str| low;
        let (gap, step) = (a.sub(&b.next(letter)), b.sub(&b.next(letter)));
        gap.positive(&from, !(a_open || b_open)) && step.positive(&from, false) || (gap.is_zero() && (a_open || b_open)) && step.positive(&from, false)
    };
    // ℤ は、進み方が n によらないとき（どこから見ても同じ）だけ
    if whole {
        let far = -1_000_003;
        return up(1) && up(far) && a.next(letter).sub(&a).sub(&a.next(letter).next(letter).sub(&a.next(letter))).is_zero() && b.next(letter).sub(&b).sub(&a.next(letter).sub(&a)).is_zero();
    }
    up(1) || down(1)
}

/// ∀i∈S ∀j∈S (i≠j ⇒ A_i∩A_j=∅) の形なら、集合の文と文字・範囲
fn disjoint(s: &Stmt) -> Option<(String, String, String)> {
    let Stmt::Each(true, i, r, c) = s else { return None };
    let Stmt::Each(true, j, q, c) = &**c else { return None };
    let Stmt::Or(v) = &**c else { return None };
    let [Stmt::Not(ne), Stmt::Atom(eq)] = v.as_slice() else { return None };
    let Stmt::Atom(ne) = &**ne else { return None };
    let tight = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let ne = tight(ne);
    (r == q && (ne == format!("{i}≠{j}") || ne == format!("{j}≠{i}"))).then_some(())?;
    let eq = tight(eq);
    let both = eq.strip_suffix("=∅")?;
    let [a, b] = split(both, |c| c == '∩')[..] else { return None };
    (put(a, i, j)? == b).then(|| (a.to_string(), i.clone(), r.clone()))
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let source = row.source;
    if let Some(at) = source.strip_prefix(LAW).and_then(|r| r.strip_suffix(')')).and_then(|r| r.parse::<usize>().ok()) {
        let mut s = Scene::new("成り立つ（真）。どの族でも成り立ちます");
        if KNOWN.with(|k| k.borrow().get(at).is_some()) {
            s.note("x が左辺に入る条件と、右辺に入る条件が、同じ形の文になる（添字の集合は空でないとする）");
        }
        return Ok(Shaped::Scene(s));
    }
    // 字の並びで早く帰る: 添字の付いた集合の、包含・等号の文
    if !source.contains("_(") || !source.contains(['⇒', '∧']) && !source.contains("@forall(") && !source.contains("@exists(") || !source.contains(['∩', '⊆', '∪', '∅']) && !source.contains("@big") {
        return Ok(Shaped::No);
    }
    let Some(mut s) = statement(source) else { return Ok(Shaped::No) };
    // 関係 1 つの文は、今までの道（ここが 1 つずつの文を渡す先でもある）
    if matches!(s, Stmt::Atom(_)) {
        return Ok(Shaped::No);
    }
    let mut atoms = Vec::new();
    s.atoms(&mut atoms);
    // 添字の付いた集合どうしの文だけ（数列の文は、今までの道）
    let family = |t: &str| {
        let sides = split(t, |c| "=≠⊆⊂⊊⊇⊃∈∉".contains(c));
        // A_i ⊆ A_j
        let one = |s: &str| s.trim().split_once("_(").is_some_and(|(n, r)| name_of(n).is_some_and(|n| n.starts_with(|c: char| c.is_uppercase())) && matching(&format!("({r}")) == Some(r.len()));
        sides.len() == 2 && sides.iter().any(|s| one(s) || s.trim() == "∅" || !outside(s, |c| "∩∪∖".contains(c)).is_empty() || s.contains("@big")) && t.contains("_(")
    };
    // 動く文字が全部、添字に出てくる文だけ（∀y∈V_n y⊆V_n は、集合の集合の文）。段で作る集合の列も、今までの道
    let indices = |v: &str| source.match_indices("_(").any(|(k, _)| matching(&source[k + 1..]).is_some_and(|e| words(&source[k + 2..k + 1 + e]).any(|w| w == v)));
    let mut now = &s;
    while let Stmt::Each(_, v, _, c) = now {
        if !indices(v) {
            return Ok(Shaped::No);
        }
        now = c;
    }
    let toks = crate::parser::tokenize(source).unwrap_or_default();
    if !(0..toks.len()).any(|k| super::families::member_at(&toks, k).is_some()) {
        return Ok(Shaped::No);
    }
    if !atoms.iter().any(|t| family(t)) || atoms.iter().any(|t| braced(t).is_some()) {
        return Ok(Shaped::No);
    }
    let mut notes = Vec::new();
    // ∀ の無い i≠j⇒…
    let free: Vec<String> = {
        let mut bound = Vec::new();
        let mut now = &s;
        while let Stmt::Each(_, v, _, c) = now {
            bound.push(v.clone());
            now = c;
        }
        free_letters(source).into_iter().filter(|l| !bound.contains(l) && !source.contains(&format!("({l};")) && !source.contains(&format!("({l}∈"))).collect()
    };
    if !free.is_empty() {
        if !source.contains('⇒') {
            return Ok(Shaped::No);
        }
        if !crate::expand::is_set_name("I") && !crate::expand::brace_list("I") {
            return Err(format!("{} の動く範囲が決まっていません。∀{} ∈ I のように書くか、I = {{1, 2, 3}} の行を足してください", free.join("・"), free[0]));
        }
        crate::expand::note_used("I");
        notes.push(format!("{} は I のすべての元を動くと読みました", free.join("・")));
        for v in free.iter().rev() {
            s = Stmt::Each(true, v.clone(), "I".into(), Box::new(s));
        }
    }
    let lines: Vec<String> = crate::expand::current_defs().views.lines().iter().map(|l| l.to_string()).collect();
    let mut c = Checker { row, known: BTreeMap::new(), seen: 0, until: crate::timing::now_ms() + TIME, cut: false };
    let (mut v, at) = c.eval(&s)?;
    if v.is_none() && c.cut {
        if let Some((set, letter, range)) = disjoint(&s) {
            if marching(&set, &letter, bare(&range) == "ℤ", &lines) {
                v = Some(true);
                notes.push(format!("{letter} を 1 つ進めた区間は、前の区間と重ならずに同じ向きへ進む（端の差の符号から）"));
            }
        }
    }
    let mut out = Scene::new(match v {
        Some(true) => "成り立つ（真）".to_string(),
        Some(false) if at.is_empty() => "成り立たない（偽）".into(),
        Some(false) => format!("成り立たない（偽）。反例: {}", at.iter().map(|(v, i)| format!("{v} = {}", bare(i).replace('-', "−"))).collect::<Vec<_>>().join("、")),
        None if c.cut => format!("真か偽か、決められません（初めの {FIRST} 個までの添字では決まりません）"),
        None => "真か偽か、この方法では決められません".into(),
    });
    if v == Some(true) && !c.cut {
        out.note(format!("添字のすべての組で確かめた（違う文 {} 個）", c.seen));
    }
    // 反例の組の、交わり
    if v == Some(false) && !at.is_empty() {
        if let Some((set, letter, _)) = disjoint(&s) {
            if let [(_, a), (_, b)] = at.as_slice() {
                if let Some(t) = put(&set, &letter, a).zip(put(&set, &letter, b)).and_then(|(a, b)| super::set_of_sets::described(&format!("{a}∩{b}"))) {
                    out.note(format!("その 2 つの交わりは {t}"));
                }
            }
        }
    }
    notes.into_iter().for_each(|n| out.note(n));
    Ok(Shaped::Scene(out))
}
