//! 要素を並べて決めた集合と、中身を決めていない集合の混ざった文。
//!
//! 元について決まるのは「どの集合に入るか」だけなので、行に書いてある数 1 つずつと、書いていない元の種類ごとに、決めていない集合に
//! 入る・入らないの場合を全部調べる。上の行を満たす場合の全部で成り立てば真、1 つも無ければ偽。
//! 書いていない元の個数で値の変わる式（$|B|=3$ の $|B|$）は、反例だけを言う

use super::super::Sheet;
use super::{above, rows};
use crate::derivatives::{answer, Answer};
use crate::exact::num::Rat;
use crate::textbook::chance::poly;
use crate::views::any_letters::premises;
use crate::views::set_of_sets::split;
use crate::views::unnamed_sets::settles;

/// 調べる場合の数の目安（超えたら答えない）
const MOST: usize = 200_000;
const UNSURE: &str = "真か偽か、この方法では決められません";
/// 決めていない集合の数
const NAMES: usize = 3;

#[derive(Clone, Debug, PartialEq)]
enum T {
    Name(String),
    Point(String),
    /// 数（行に書いた文と値）
    Num(String, Rat),
    Listed(Vec<(String, Rat)>),
    /// 要素の個数 `abs(`・`{count} (`
    Count,
    Sign(char),
}

#[derive(Clone, Debug)]
enum S {
    Listed(Vec<usize>),
    Name(usize),
    Op(char, Box<S>, Box<S>),
}

#[derive(Clone, Debug)]
enum F {
    /// 点ごとに決まる関係 ⊂・=
    Rel(S, char, S),
    /// 元（番号）が集合に入る
    In(Item, S),
    /// 個数の 1 次式と 0 の比べ
    Size(Vec<(i64, S)>, i64, char),
    Not(Box<F>),
    Join(char, Box<F>, Box<F>),
}

#[derive(Clone, Copy, Debug)]
enum Item {
    Number(usize),
    Point(usize),
}

/// $B\in\mathcal P(A)$ だけの行を $B\subset A$ に
fn powers(text: &str) -> String {
    match text.split_once('∈') {
        Some((b, r)) if b.trim().len() == 1 && b.trim().starts_with(|c: char| c.is_ascii_uppercase()) => match r.trim().strip_prefix("{cal_P}").map(|r| r.trim()) {
            Some(a) if a.starts_with('(') && a.ends_with(')') => format!("{b}⊂{a}"),
            _ => text.to_string(),
        },
        _ => text.to_string(),
    }
}

fn number(t: &str) -> Option<Rat> {
    poly::read(&crate::parser::parse(t.trim()).ok()?, &|_| None)?.eval(&|_| None)
}

fn tokens(text: &str) -> Option<Vec<T>> {
    // B∈𝒫(A) は B⊂A
    let text = powers(text);
    let text = text.replace("<=", "≤").replace(">=", "≥").replace("{count}", "abs").replace('⊆', "⊂").replace('⊇', "⊃");
    let c: Vec<char> = text.chars().collect();
    let (mut out, mut k) = (Vec::new(), 0);
    while k < c.len() {
        let word = |k: usize| c.get(k).is_some_and(|x| x.is_ascii_alphanumeric());
        // 元 -1∈B の負の数
        let alone = c[k] == '-' && matches!(out.last(), None | Some(T::Sign('(' | '⇒' | '⇔' | '∧' | '∨' | '¬'))) && c.get(k + 1).is_some_and(char::is_ascii_digit);
        match c[k] {
            ' ' => k += 1,
            'a' if c[k..].starts_with(&['a', 'b', 's']) => {
                k += 3;
                while c.get(k) == Some(&' ') {
                    k += 1;
                }
                (c.get(k) == Some(&'(')).then_some(())?;
                out.push(T::Count);
            }
            '⦃' => {
                let end = k + c[k..].iter().position(|x| *x == '⦄')?;
                let inner: String = c[k + 1..end].iter().collect();
                let v: Vec<&str> = split(&inner, |x| x == ',').into_iter().filter(|t| !t.trim().is_empty()).collect();
                out.push(T::Listed(v.iter().map(|t| Some((t.trim().to_string(), number(t)?))).collect::<Option<_>>()?));
                k = end + 1;
            }
            '∅' => {
                out.push(T::Listed(Vec::new()));
                k += 1;
            }
            x if x.is_ascii_uppercase() => {
                let mut n = x.to_string();
                k += 1;
                if c.get(k) == Some(&'_') && c.get(k + 1).is_some_and(char::is_ascii_digit) {
                    n = format!("{n}_{}", c[k + 1]);
                    k += 2;
                }
                // AB・A_(n)・A(…)・A^(c)・A' は、ここの文ではない
                (!word(k) && !matches!(c.get(k), Some('_' | '^' | '\'' | '('))).then_some(())?;
                out.push(T::Name(n));
            }
            x if x.is_ascii_lowercase() => {
                (!word(k + 1) && !matches!(c.get(k + 1), Some('_' | '^' | '\'' | '('))).then_some(())?;
                out.push(T::Point(x.to_string()));
                k += 1;
            }
            x if x.is_ascii_digit() || alone => {
                let from = k;
                k += 1;
                while c.get(k).is_some_and(|x| x.is_ascii_digit() || *x == '.') {
                    k += 1;
                }
                (!word(k) && !matches!(c.get(k), Some('^' | '/' | '!'))).then_some(())?;
                let t: String = c[from..k].iter().collect();
                out.push(T::Num(t.clone(), number(&t)?));
            }
            x if "()∪∩∖△⊂⊃⊊⊋⊄⊈=≠∈∉⇒⇔∧∨¬<>≤≥+-".contains(x) => {
                out.push(T::Sign(x));
                k += 1;
            }
            _ => return None,
        }
    }
    Some(out)
}

/// 名前・書いてある数の並び
#[derive(Default, Clone)]
struct Names {
    sets: Vec<String>,
    points: Vec<String>,
    items: Vec<(String, Rat)>,
}

fn place<X: PartialEq + Clone>(v: &mut Vec<X>, x: &X) -> usize {
    v.iter().position(|y| y == x).unwrap_or_else(|| {
        v.push(x.clone());
        v.len() - 1
    })
}

struct Reader<'a> {
    t: &'a [T],
    k: usize,
    names: &'a mut Names,
}

impl Reader<'_> {
    fn sign(&self) -> Option<char> {
        if let Some(T::Sign(c)) = self.t.get(self.k) { Some(*c) } else { None }
    }

    fn eat(&mut self, c: char) -> Option<()> {
        (self.sign() == Some(c)).then(|| self.k += 1)
    }

    fn item(&mut self, t: &str, v: &Rat) -> usize {
        self.names.items.iter().position(|i| i.1 == *v).unwrap_or_else(|| {
            self.names.items.push((t.to_string(), v.clone()));
            self.names.items.len() - 1
        })
    }

    fn one(&mut self) -> Option<S> {
        match self.t.get(self.k)?.clone() {
            T::Name(n) => {
                self.k += 1;
                Some(S::Name(place(&mut self.names.sets, &n)))
            }
            T::Listed(v) => {
                self.k += 1;
                Some(S::Listed(v.iter().map(|(t, r)| self.item(t, r)).collect()))
            }
            T::Sign('(') => {
                self.k += 1;
                let s = self.set()?;
                self.eat(')')?;
                Some(s)
            }
            _ => None,
        }
    }

    /// 違う演算を括弧無しで並べた $A\cup B\cap C$ は読まない
    fn set(&mut self) -> Option<S> {
        let mut s = self.one()?;
        let mut first = None;
        while let Some(c) = self.sign().filter(|c| "∪∩∖△".contains(*c)) {
            if first.replace(c).is_some_and(|f| f != c) {
                return None;
            }
            self.k += 1;
            s = S::Op(c, Box::new(s), Box::new(self.one()?));
        }
        Some(s)
    }

    /// 個数の 1 次式
    fn size(&mut self, of: i64, all: &mut Vec<(i64, S)>, sum: &mut i64) -> Option<()> {
        let mut by = of;
        loop {
            match self.t.get(self.k)?.clone() {
                T::Count => {
                    self.k += 1;
                    self.eat('(')?;
                    all.push((by, self.set()?));
                    self.eat(')')?;
                }
                T::Num(_, v) => {
                    self.k += 1;
                    let v: i64 = crate::exact::num::as_int(&v)?.try_into().ok()?;
                    *sum += by * v;
                    // 2|A| は読まない
                    (self.t.get(self.k) != Some(&T::Count)).then_some(())?;
                }
                _ => return None,
            }
            by = match self.sign() {
                Some('+') => of,
                Some('-') => -of,
                _ => return Some(()),
            };
            self.k += 1;
        }
    }

    fn atom(&mut self) -> Option<F> {
        if self.eat('¬').is_some() {
            return Some(F::Not(Box::new(self.atom()?)));
        }
        let from = self.k;
        // 元 ∈ 集合
        let item = match (self.t.get(from)?.clone(), self.t.get(from + 1)) {
            (T::Num(t, v), Some(T::Sign('∈' | '∉'))) => Some(Item::Number(self.item(&t, &v))),
            (T::Point(n), Some(T::Sign('∈' | '∉'))) => Some(Item::Point(place(&mut self.names.points, &n))),
            (T::Point(_), _) => return None,
            _ => None,
        };
        if let Some(i) = item {
            let out = self.t[from + 1] == T::Sign('∉');
            self.k += 2;
            let f = F::In(i, self.set()?);
            return Some(if out { F::Not(Box::new(f)) } else { f });
        }
        if matches!(self.t[from], T::Count | T::Num(..)) {
            let (mut all, mut sum) = (Vec::new(), 0);
            self.size(1, &mut all, &mut sum)?;
            let c = self.sign().filter(|c| "=≠<>≤≥".contains(*c))?;
            self.k += 1;
            self.size(-1, &mut all, &mut sum)?;
            return (!all.is_empty()).then_some(F::Size(all, sum, c));
        }
        if let Some(l) = self.set() {
            if let Some(c) = self.sign().filter(|c| "⊂⊃⊊⊋⊄⊈=≠".contains(*c)) {
                self.k += 1;
                let r = self.set()?;
                // 関係を続けて書いた A⊂B⊂C は読まない
                if self.sign().is_some_and(|c| "⊂⊃⊊⊋⊄⊈=≠∈∉".contains(c)) {
                    return None;
                }
                let rel = |a: &S, c: char, b: &S| F::Rel(a.clone(), c, b.clone());
                let not = |f: F| F::Not(Box::new(f));
                return Some(match c {
                    '⊂' | '=' => rel(&l, c, &r),
                    '⊃' => rel(&r, '⊂', &l),
                    '≠' => not(rel(&l, '=', &r)),
                    '⊄' | '⊈' => not(rel(&l, '⊂', &r)),
                    '⊊' => F::Join('∧', Box::new(rel(&l, '⊂', &r)), Box::new(not(rel(&l, '=', &r)))),
                    _ => F::Join('∧', Box::new(rel(&r, '⊂', &l)), Box::new(not(rel(&l, '=', &r)))),
                });
            }
        }
        self.k = from;
        self.eat('(')?;
        let f = self.formula(0)?;
        self.eat(')')?;
        Some(f)
    }

    fn formula(&mut self, level: usize) -> Option<F> {
        const SIGNS: [char; 4] = ['⇔', '⇒', '∨', '∧'];
        if level == SIGNS.len() {
            return self.atom();
        }
        let mut f = self.formula(level + 1)?;
        while self.eat(SIGNS[level]).is_some() {
            f = F::Join(SIGNS[level], Box::new(f), Box::new(self.formula(level + 1)?));
            if level < 2 && self.sign() == Some(SIGNS[level]) {
                return None;
            }
        }
        Some(f)
    }
}

fn formula(t: &[T], names: &mut Names) -> Option<F> {
    let mut r = Reader { t, k: 0, names };
    let f = r.formula(0)?;
    (r.k == t.len()).then_some(f)
}

/// 場合 1 つ: 元ごとの、書いてある番号と、決めていない集合に入るかのビット
struct Case<'a> {
    all: &'a [(Option<usize>, u32)],
    /// 点の文字の、元の番号
    points: &'a [usize],
}

fn has(s: &S, item: Option<usize>, bits: u32) -> bool {
    match s {
        S::Listed(v) => item.is_some_and(|i| v.contains(&i)),
        S::Name(n) => bits >> n & 1 == 1,
        S::Op(c, a, b) => {
            let (a, b) = (has(a, item, bits), has(b, item, bits));
            match c {
                '∪' => a || b,
                '∩' => a && b,
                '∖' => a && !b,
                _ => a != b,
            }
        }
    }
}

fn fits(l: &S, c: char, r: &S, item: Option<usize>, bits: u32) -> bool {
    let (a, b) = (has(l, item, bits), has(r, item, bits));
    if c == '=' { a == b } else { !a || b }
}

fn holds(f: &F, m: &Case) -> bool {
    match f {
        F::Rel(l, c, r) => m.all.iter().all(|(i, b)| fits(l, *c, r, *i, *b)),
        F::In(i, s) => {
            let i = match i {
                Item::Number(i) => *i,
                Item::Point(p) => m.points[*p],
            };
            m.all.iter().any(|(j, b)| *j == Some(i) && has(s, *j, *b))
        }
        F::Size(v, sum, c) => {
            let d = sum + v.iter().map(|(by, s)| by * m.all.iter().filter(|(i, b)| has(s, *i, *b)).count() as i64).sum::<i64>();
            match c {
                '=' => d == 0,
                '≠' => d != 0,
                '<' => d < 0,
                '>' => d > 0,
                '≤' => d <= 0,
                _ => d >= 0,
            }
        }
        F::Not(f) => !holds(f, m),
        F::Join(c, a, b) => {
            let (a, b) = (holds(a, m), holds(b, m));
            match c {
                '∧' => a && b,
                '∨' => a || b,
                '⇒' => !a || b,
                _ => a == b,
            }
        }
    }
}

/// 書いていない元（入る集合の組 `types`）の個数で値の変わる式があるか
fn counted(f: &F, types: &[u32]) -> bool {
    match f {
        F::Size(v, ..) => types.iter().any(|b| v.iter().filter(|(_, s)| has(s, None, *b)).map(|x| x.0).sum::<i64>() != 0),
        F::Not(f) => counted(f, types),
        F::Join(_, a, b) => counted(a, types) || counted(b, types),
        _ => false,
    }
}

/// 名前の付いた場合 `B = {1, 3}、C = ∅`
fn shown(names: &Names, m: &Case) -> String {
    let value = |i: usize| names.items.get(i).map(|x| x.0.clone());
    // 書いていない元には、書いてない自然数を
    let mut spare = (1..).map(Rat::from).filter(|r| !names.items.iter().any(|i| i.1 == *r));
    let called: Vec<(Option<usize>, String, u32)> = m.all.iter().map(|(i, b)| (*i, i.and_then(value).unwrap_or_else(|| spare.next().map_or(String::new(), |r| r.to_string())), *b)).collect();
    let mut out: Vec<String> = names.sets.iter().enumerate().map(|(n, name)| {
        let v: Vec<&str> = called.iter().filter(|(_, _, b)| b >> n & 1 == 1).map(|x| x.1.as_str()).collect();
        format!("{} = {}", crate::expand::screen_name(name), if v.is_empty() { "∅".to_string() } else { format!("{{{}}}", v.join(", ")) })
    }).collect();
    out.extend(names.points.iter().zip(m.points).filter_map(|(n, i)| Some(format!("{n} = {}", called.iter().find(|x| x.0 == Some(*i))?.1))));
    out.join("、")
}

struct Found {
    yes: Option<String>,
    no: Option<String>,
}

/// 元が多いとき: 条件も主張も元ごとに決まる文は、元を 1 つずつ調べれば足りる
fn apart(given: &[F], own: &F, names: &Names, mut masks: Vec<Vec<u32>>, rest: &[u32]) -> Option<Found> {
    for f in given {
        match f {
            F::Rel(..) | F::In(Item::Number(_), _) => {}
            F::Not(g) => match &**g {
                F::In(Item::Number(i), s) => masks[*i].retain(|b| !has(s, Some(*i), *b)),
                _ => return None,
            },
            _ => return None,
        }
    }
    if masks.iter().any(Vec::is_empty) {
        return Some(Found { yes: None, no: None });
    }
    // 元 i の、主張が成り立つ（成り立たない）ときのビット
    let good = |i: Option<usize>, b: u32| -> Option<bool> {
        Some(match own {
            F::Rel(l, c, r) => fits(l, *c, r, i, b),
            F::In(Item::Number(k), s) => i != Some(*k) || has(s, i, b),
            F::Not(g) => match &**g {
                F::In(Item::Number(k), s) => i != Some(*k) || !has(s, i, b),
                _ => return None,
            },
            _ => return None,
        })
    };
    good(None, 0)?;
    let least = |m: &[u32], want: &dyn Fn(u32) -> bool| m.iter().copied().filter(|b| want(*b)).min_by_key(|b| b.count_ones());
    let case = |all: Vec<(Option<usize>, u32)>| shown(names, &Case { all: &all, points: &[] });
    let yes: Option<Vec<_>> = masks.iter().enumerate().map(|(i, m)| Some((Some(i), least(m, &|b| good(Some(i), b) == Some(true))?))).collect();
    let plain: Vec<(Option<usize>, u32)> = masks.iter().enumerate().map(|(i, m)| (Some(i), least(m, &|_| true).unwrap_or(0))).collect();
    let no = masks.iter().enumerate().find_map(|(i, m)| {
        let b = least(m, &|b| good(Some(i), b) == Some(false))?;
        let mut all = plain.clone();
        all[i].1 = b;
        Some(all)
    }).or_else(|| {
        let b = least(rest, &|b| good(None, b) == Some(false))?;
        Some(plain.iter().copied().chain([(None, b)]).collect())
    });
    Some(Found { yes: yes.map(&case), no: no.map(&case) })
}

/// 上の行 `given` を満たす場合を全部調べる
fn search(given: &[F], own: &F, names: &Names) -> Option<Found> {
    let types = 1u32 << names.sets.len();
    let free = (types - 1) as usize;
    // 点の文字が、書いてある数のどれかか、書いていない元か
    let mut spots: Vec<Vec<usize>> = vec![Vec::new()];
    for _ in &names.points {
        spots = spots.into_iter().flat_map(|v| {
            let top = v.iter().copied().max().map_or(0, |m| m + 1).max(names.items.len());
            (0..=top).map(move |i| v.iter().copied().chain([i]).collect::<Vec<_>>())
        }).collect();
        (spots.len() < 400).then_some(())?;
    }
    // 点ごとの条件を、先に使う
    let allowed = |item: Option<usize>, points: &[usize]| -> Vec<u32> {
        (0..types).filter(|b| given.iter().all(|f| match f {
            F::Rel(l, c, r) => fits(l, *c, r, item, *b),
            F::In(Item::Number(i), s) if Some(*i) == item => has(s, item, *b),
            F::In(Item::Point(p), s) if Some(points[*p]) == item => has(s, item, *b),
            _ => true,
        })).collect()
    };
    let (mut yes, mut no): (Option<(u32, String)>, Option<(u32, String)>) = (None, None);
    let mut left = MOST;
    for points in &spots {
        let count = points.iter().copied().max().map_or(0, |m| m + 1).max(names.items.len());
        let masks: Vec<Vec<u32>> = (0..count).map(|i| allowed(Some(i), points)).collect();
        let rest: Vec<u32> = allowed(None, points).into_iter().filter(|b| *b > 0).collect();
        debug_assert!(rest.len() <= free);
        let total = masks.iter().try_fold(1usize << rest.len(), |n, m| n.checked_mul(m.len())).filter(|t| *t <= left);
        let Some(total) = total else { return if spots.len() == 1 { apart(given, own, names, masks, &rest) } else { None } };
        left -= total;
        for k in 0..total {
            let (mut k, mut all) = (k, Vec::with_capacity(count + rest.len()));
            for (i, m) in masks.iter().enumerate() {
                all.push((Some(i), m[k % m.len()]));
                k /= m.len();
            }
            all.extend(rest.iter().enumerate().filter(|(j, _)| k >> j & 1 == 1).map(|(_, b)| (None, *b)));
            let case = Case { all: &all, points };
            if !given.iter().all(|f| holds(f, &case)) {
                continue;
            }
            // 説明には、要素の少ない例
            let size: u32 = all.iter().map(|x| x.1.count_ones()).sum();
            let slot = if holds(own, &case) { &mut yes } else { &mut no };
            if slot.as_ref().is_none_or(|s| s.0 > size) {
                *slot = Some((size, shown(names, &case)));
            }
        }
    }
    Some(Found { yes: yes.map(|x| x.1), no: no.map(|x| x.1) })
}

const SIGNS: [char; 13] = ['⊂', '⊆', '⊃', '⊇', '⊊', '⊋', '∪', '∩', '∖', '△', '∅', '∈', '∉'];

pub(super) fn maybe(row: &str, src: &str) -> bool {
    let named = || {
        let mut c = row.trim_start().chars();
        c.next().is_some_and(|c| c.is_ascii_uppercase()) && c.next() == Some('=')
    };
    row.contains(|c: char| c.is_ascii_uppercase()) && (src.contains(['⦃', '∅']) && (row.contains(SIGNS) || row.contains("abs") || row.contains("{count}")) || named() && src.contains(SIGNS))
}

/// 行の全体が `X=…` の形なら、その名前
fn head(t: &[T]) -> Option<&String> {
    match t {
        [T::Name(n), T::Sign('='), rest @ ..] if !rest.iter().any(|x| matches!(x, T::Name(m) if m == n)) && !rest.iter().any(|x| matches!(x, T::Sign('⇒' | '⇔' | '∧' | '∨'))) => Some(n),
        _ => None,
    }
}

/// 要素を並べた集合の行 $A=\{1,2\}$ の名前
pub(super) fn listed(line: &str) -> Option<String> {
    line.contains('⦃').then_some(())?;
    match tokens(line)?.as_slice() {
        [T::Name(n), T::Sign('='), T::Listed(_)] | [T::Name(n), T::Sign('='), T::Sign('('), T::Listed(_), T::Sign(')')] => Some(n.clone()),
        _ => None,
    }
}

/// 並べた要素を 1 つの名前に替えた文（条件の形を見るため）
fn shortened(line: &str) -> String {
    // 条件の形としては、含まれない A⊄B も含む A⊂B も同じ
    let line = &powers(line).replace(['⊄', '⊈'], "⊂");
    let mut out = String::new();
    for (k, part) in line.split('⦃').enumerate() {
        out += if k == 0 { part } else { part.split_once('⦄').map_or("", |p| p.1) };
        if k + 1 < line.split('⦃').count() {
            out.push('Z');
        }
    }
    out
}

fn capitals(t: &[T]) -> Vec<String> {
    t.iter().filter_map(|x| if let T::Name(n) = x { Some(n.clone()) } else { None }).collect()
}

/// 行に大文字の名前が出てくるか（字句に分けられない行も）
fn mentions(line: &str, n: &str) -> bool {
    let c: Vec<char> = line.chars().collect();
    let (first, index) = (n.chars().next(), n.split_once('_').map(|x| x.1));
    (0..c.len()).any(|k| Some(c[k]) == first && (k == 0 || !c[k - 1].is_ascii_alphabetic()) && index.is_none_or(|i| c[k + 1..].iter().collect::<String>().trim_start_matches(['_', '(']).starts_with(i)))
}

pub(super) fn told(t: &str, sheet: &Sheet) -> Option<String> {
    if !maybe(t, &sheet.lines.join("\n")) {
        return None;
    }
    let own = tokens(t)?;
    // 要素を並べて決めた A の入った A=B は、決める行でなく等式
    let fixed: Vec<String> = sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != t).filter_map(listed).collect();
    let naming = head(&own).filter(|n| !fixed.contains(n)).cloned();
    // 集合の文にしか書かない記号（大文字は、行列・確率変数・群でもある）
    let signed = |t: &[T]| t.iter().any(|x| matches!(x, T::Listed(_)) || matches!(x, T::Sign(c) if SIGNS.contains(c)));
    let up = above(t, sheet);
    let mut letters = capitals(&own);
    (!letters.is_empty() && !letters.iter().any(|n| sheet.params.contains_key(n))).then_some(())?;
    // 決める行（どこにあってもよい）と、条件の行（上だけ）
    let defines = |l: &str| tokens(l).filter(|k| head(k).is_some());
    let mut lines: Vec<(&str, Vec<T>, bool)> = Vec::new();
    for l in sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != t) {
        if let Some(k) = defines(l) {
            lines.push((l, k, true));
        }
    }
    for l in up.iter().map(|l| l.trim()).filter(|l| *l != t) {
        if lines.iter().any(|x| x.0 == l) {
            continue;
        }
        let Some(k) = tokens(l) else { continue };
        // 要素の数を決めた条件 |B|=3
        let sized = matches!(k.as_slice(), [T::Count, T::Sign('('), T::Name(_), T::Sign(')'), T::Sign('='), T::Num(..)]);
        let element = matches!(k.as_slice(), [T::Num(..) | T::Point(_), T::Sign('∈' | '∉'), T::Name(_)]);
        if sized || element || premises::premise(&shortened(l)) {
            lines.push((l, k, false));
        }
    }
    let mut used = vec![false; lines.len()];
    while let Some(k) = (0..lines.len()).find(|&k| !used[k] && {
        let c = capitals(&lines[k].1);
        // 決める行は、決める名前を使うときだけ
        if lines[k].2 { c.first().is_some_and(|n| letters.contains(n)) } else { c.iter().any(|n| letters.contains(n)) }
    }) {
        used[k] = true;
        letters.extend(capitals(&lines[k].1));
    }
    letters.sort();
    letters.dedup();
    let used: Vec<&(&str, Vec<T>, bool)> = lines.iter().zip(&used).filter(|(_, u)| **u).map(|x| x.0).collect();
    // 名前を 2 回決めた一覧は読まない
    let mut heads: Vec<&String> = used.iter().filter(|l| l.2).filter_map(|l| head(&l.1)).collect();
    let all_heads = heads.len();
    heads.sort();
    heads.dedup();
    if heads.len() < all_heads || naming.as_ref().is_some_and(|n| heads.contains(&n)) {
        return None;
    }
    let listed = |l: &&&(&str, Vec<T>, bool)| l.2 && matches!(l.1.as_slice(), [_, _, T::Listed(_)] | [_, _, T::Sign('('), T::Listed(_), T::Sign(')')]);
    let known: Vec<(String, Vec<(String, Rat)>)> = used.iter().filter(listed).filter_map(|l| Some((head(&l.1)?.clone(), l.1.iter().find_map(|x| if let T::Listed(v) = x { Some(v.clone()) } else { None })?))).collect();
    let conditions: Vec<&&(&str, Vec<T>, bool)> = used.iter().filter(|l| !listed(l)).collect();
    let open: Vec<&String> = letters.iter().filter(|n| !known.iter().any(|k| k.0 == **n)).collect();
    if open.is_empty() || open.len() > NAMES || !signed(&own) && !conditions.iter().any(|l| signed(&l.1)) {
        return None;
    }
    // ほかの決め方をした名前 A=[0,1]・「A は開集合」・A∈𝓕 のある行は、どの集合でも成り立つ「真」だけ
    let other = |n: &String| sheet.lines.iter().map(|l| l.trim()).any(|l| l != t && !lines.iter().any(|x| x.0 == l) && (settles(l, n) || mentions(l, n)));
    let blind = letters.iter().any(other);
    let settled = |n: &String| sheet.lines.iter().map(|l| l.trim()).any(|l| l != t && settles(l, n));
    match &naming {
        // 初めて出る名前を決める行
        Some(n) => {
            let linked = conditions.iter().any(|l| !l.2 && capitals(&l.1).contains(n));
            if !linked {
                return None;
            }
        }
        // どの文字も決めていない文は、any_letters/premises.rs
        // 区間など、ほかの決め方をした集合と、決めていない集合の混ざった文は読む
        None if known.is_empty() && (conditions.is_empty() || !letters.iter().any(|n| settled(n)) || letters.iter().all(|n| settled(n))) => return None,
        None => {}
    }
    let mut names = Names::default();
    let put = |t: &[T]| -> Vec<T> {
        t.iter().map(|x| match x {
            T::Name(n) => known.iter().find(|k| k.0 == *n).map_or_else(|| x.clone(), |k| T::Listed(k.1.clone())),
            x => x.clone(),
        }).collect()
    };
    let claim = formula(&put(&own), &mut names)?;
    let given: Vec<F> = conditions.iter().map(|l| formula(&put(&l.1), &mut names)).collect::<Option<_>>()?;
    if names.points.len() > 2 || names.points.iter().any(|p| sheet.params.contains_key(p) || sheet.others.iter().any(|l| settles(l, p))) {
        return None;
    }
    let types: Vec<u32> = (1..1u32 << names.sets.len()).filter(|b| given.iter().all(|f| !matches!(f, F::Rel(l, c, r) if !fits(l, *c, r, None, *b)))).collect();
    let soft = counted(&claim, &types) || given.iter().any(|f| counted(f, &types));
    let found = search(&given, &claim, &names)?;
    let list = names.sets.iter().map(|n| crate::expand::screen_name(n)).chain(names.points.iter().cloned()).collect::<Vec<_>>().join("、");
    let what = if names.points.is_empty() { "集合 " } else { "" };
    let from = rows(conditions.len() + known.len());
    // 条件のつもりかもしれない短い行 A⊂B・A∩B=∅ と、名前を決める行・条件の無い行
    let loose = naming.is_some() || conditions.is_empty() || premises::short(&shortened(t)) || matches!(own.as_slice(), [T::Num(..) | T::Point(_), T::Sign('∈' | '∉'), T::Name(_)]);
    let kind = match (found.yes, found.no) {
        (None, None) if soft && !conditions.is_empty() => UNSURE.into(),
        (None, None) if soft || blind => return None,
        (None, None) => format!("{from}を同時に満たす{} {list} がありません", if what.is_empty() { "" } else { "集合" }),
        // 個数の条件を見ない「偽」を、ほかの段に言わせない
        (Some(_), None) if soft && !conditions.is_empty() => UNSURE.into(),
        (Some(_), None) if soft => return None,
        (Some(_), None) => format!("成り立つ（真）。{from}を満たす、どの{what}{}{list} でも（元ごとに、入る・入らないの場合を全部調べました）", if what.is_empty() { " " } else { "" }),
        // 区間など、ほかの決め方をした集合の中身は使っていない。決めていない名前が 1 つも無ければ、今までの道で計算できる
        _ if blind => {
            if conditions.is_empty() || open.iter().all(|n| settled(n)) {
                return None;
            }
            // 「X は連結」「A は開かつ閉」の下の A=X は、textbook/spaces.rs が条件を使って決める
            if crate::derivatives::elsewhere::decides(&[crate::textbook::spaces::read], t, sheet) {
                return None;
            }
            UNSURE.into()
        }
        (None, Some(no)) if !soft => format!("成り立たない（偽）。{from}を満たす{} {list} では、決して成り立ちません（例: {no}）", if what.is_empty() { "" } else { "集合" }),
        (Some(yes), Some(no)) if loose => format!("{from}だけからは決まりません（{yes} では成り立ち、{no} では成り立ちません）"),
        (_, Some(no)) => format!("成り立たない（偽）。反例: {no}"),
    };
    let out = answer(Answer { kind, latex: String::new() });
    crate::derivatives::remember(known.iter().map(|k| k.0.clone()).chain(used.iter().filter(|l| l.2).filter_map(|l| head(&l.1).cloned())).collect());
    Some(out)
}
