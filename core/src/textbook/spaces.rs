//! 中身を決めていない集合・空間の、連結・コンパクト・ハウスドルフ・可算の文:
//! 「$f$ は連続」「$A$ は連結」の下の「$f(A)$ は連結」・「$K$ はコンパクト $\land F\subset K\Rightarrow F$ はコンパクト」・「$A$ は可算 $\Rightarrow\mathcal P(A)$ は可算」。
//!
//! | ファイル | すること |
//! |---|---|
//! | この下 | 行と、文字でつながる上の条件の行を読み、主張の否定を「条件の組」に分ける |
//! | [`prove`] | 組が矛盾することを、定理（連続像・閉部分集合・有限個の積など）を繰り返し使って示す → 真 |
//! | [`worlds`] | 組を満たす例を、区間・平面の図形・有限の位相空間から探す → 偽（反例つき） |
//!
//! - 空間を書いていないときは、どの位相空間でもと読む。ハウスドルフ空間（$\mathbb R^n$）でだけ成り立つ文は、真とも偽とも言わず、足りない条件を書く
//! - 「$A$ は連結」だけの短い行は、次の行の条件のつもりかもしれないので、上の行から真と言えるときだけ答える
//! - 可算は、有限か可算無限と読む
//! - 全部の言葉が下の表に当てはまらない行・決めた名前のある行は読まない

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};

mod prove;
mod worlds;

/// 集合の性質
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum P {
    Connected,
    Path,
    Compact,
    Hausdorff,
    Open,
    Closed,
    Bounded,
    Countable,
    Finite,
}

/// 写像の性質
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum M {
    Continuous,
    Injective,
    Surjective,
}

/// 集合の式。文字は [`Page::letters`] の番号
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum S {
    Letter(usize),
    Empty,
    /// $\mathbb R^n$（次元が文字なら 0）
    Real(u32),
    /// 数直線の区間 $[a,b]$（1: 左の端を含む・2: 右の端を含む）。1 つの行の組に 1 種類だけ
    Interval(u8),
    Not(Box<S>),
    Meet(Box<S>, Box<S>),
    Join(Box<S>, Box<S>),
    Minus(Box<S>, Box<S>),
    Closure(Box<S>),
    Inner(Box<S>),
    Edge(Box<S>),
    Image(Box<S>),
    Pre(Box<S>),
    Times(Box<S>, Box<S>),
    Power(Box<S>),
}

impl S {
    fn parts(&self) -> Vec<&S> {
        match self {
            S::Letter(_) | S::Empty | S::Real(_) | S::Interval(_) => vec![],
            S::Not(a) | S::Closure(a) | S::Inner(a) | S::Edge(a) | S::Image(a) | S::Pre(a) | S::Power(a) => vec![a],
            S::Meet(a, b) | S::Join(a, b) | S::Minus(a, b) | S::Times(a, b) => vec![a, b],
        }
    }

    fn any(&self, f: &dyn Fn(&S) -> bool) -> bool {
        f(self) || self.parts().iter().any(|p| p.any(f))
    }

    fn letters(&self, out: &mut Vec<usize>) {
        if let S::Letter(k) = self {
            if !out.contains(k) {
                out.push(*k);
            }
        }
        self.parts().iter().for_each(|p| p.letters(out));
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Atom {
    Has(P, S),
    Within(S, S),
    Empty(S),
    Map(M),
    /// 点の文字と、入る集合
    Point(String, S),
}

impl Atom {
    fn sets(&self) -> Vec<&S> {
        match self {
            Atom::Has(_, s) | Atom::Empty(s) | Atom::Point(_, s) => vec![s],
            Atom::Within(a, b) => vec![a, b],
            Atom::Map(_) => vec![],
        }
    }

    fn letters(&self) -> Vec<usize> {
        let mut out = Vec::new();
        self.sets().iter().for_each(|s| s.letters(&mut out));
        out
    }

    fn maps(&self) -> bool {
        matches!(self, Atom::Map(_)) || self.sets().iter().any(|s| s.any(&|t| matches!(t, S::Image(_) | S::Pre(_))))
    }
}

#[derive(Debug, Clone, PartialEq)]
enum F {
    Is(Atom),
    Not(Box<F>),
    And(Box<F>, Box<F>),
    Or(Box<F>, Box<F>),
}

/// 条件の組: 文と、成り立つか
type Case = Vec<(Atom, bool)>;

impl F {
    fn then(a: F, b: F) -> F {
        F::Or(Box::new(F::not(a)), Box::new(b))
    }

    fn and(a: F, b: F) -> F {
        F::And(Box::new(a), Box::new(b))
    }

    fn not(a: F) -> F {
        F::Not(Box::new(a))
    }

    fn signed(self, yes: bool) -> F {
        if yes { self } else { F::not(self) }
    }

    fn atoms<'a>(&'a self, out: &mut Vec<&'a Atom>) {
        match self {
            F::Is(a) => out.push(a),
            F::Not(a) => a.atoms(out),
            F::And(a, b) | F::Or(a, b) => {
                a.atoms(out);
                b.atoms(out);
            }
        }
    }

    /// `yes` にする条件の組（どれか 1 組を満たせばよい）
    fn cases(&self, yes: bool) -> Option<Vec<Case>> {
        Some(match self {
            F::Is(a) => vec![vec![(a.clone(), yes)]],
            F::Not(a) => a.cases(!yes)?,
            F::And(a, b) | F::Or(a, b) => {
                let (a, b) = (a.cases(yes)?, b.cases(yes)?);
                if matches!(self, F::And(..)) != yes {
                    return Some(a.into_iter().chain(b).collect());
                }
                if a.len() * b.len() > 64 {
                    return None;
                }
                a.iter().flat_map(|x| b.iter().map(move |y| x.iter().chain(y).cloned().collect())).collect()
            }
        })
    }
}

/// 全体の空間
#[derive(Debug, Clone, Copy, PartialEq)]
enum Room {
    /// 書いていない
    Any,
    /// 文字の空間
    Letter(usize),
    /// $\mathbb R^n$（次元が文字なら 0）
    Real(u32),
}

/// 読んだ文の文字と写像
#[derive(Default, Clone)]
struct Page {
    letters: Vec<String>,
    /// 写像の名前と、宣言 $f:X\to Y$ の両側
    map: Option<(String, Option<(usize, usize)>)>,
    /// 「$X$ の閉集合」の $X$
    wholes: Vec<usize>,
    /// 宣言 $f:\mathbb R^n\to\mathbb R^m$ の両側（区間から始まる写像なら、左は None）
    numbers: Option<(Option<u32>, u32)>,
    /// 出てきた区間の文
    interval: Option<String>,
    /// 出てきた累乗 $A^n$ の指数
    power: Option<String>,
}

impl Page {
    fn letter(&mut self, n: String) -> usize {
        self.letters.iter().position(|m| *m == n).unwrap_or_else(|| {
            self.letters.push(n);
            self.letters.len() - 1
        })
    }

    /// 写像の名前 `n` を使う。別の写像があれば None
    fn use_map(&mut self, n: String) -> Option<()> {
        match &self.map {
            Some((m, _)) => (*m == n).then_some(()),
            None => {
                self.map = Some((n, None));
                Some(())
            }
        }
    }
}

/// 空間の置き場所: 始域（写像が無ければ全部）と終域
struct Place {
    rooms: [Room; 2],
    /// 文字ごとの、終域の集合か（分からなければ None）
    sides: Vec<Option<bool>>,
}

// ---------------------------------------------------------------------------
// 読み
// ---------------------------------------------------------------------------

/// 言葉 1 つの意味
enum Said {
    Set(Vec<(P, bool)>),
    Map(Vec<M>),
    Empty,
}

/// 述語（空白の無い文）の意味と、肯定か
fn word(tail: &str) -> Option<(Said, bool)> {
    let t = ["である", "です", "だ"].iter().find_map(|e| tail.strip_suffix(e)).unwrap_or(tail);
    if t == "空でない" {
        return Some((Said::Empty, false));
    }
    let (t, yes) = match ["ではない", "でない", "ではありません"].iter().find_map(|e| t.strip_suffix(e)) {
        Some(r) => (r, false),
        None => (t, true),
    };
    let english = t.strip_prefix("is").or_else(|| t.strip_prefix("are"));
    let (t, yes) = match english.and_then(|r| r.strip_prefix("not")) {
        Some(r) => (r, false),
        None => (english.unwrap_or(t), yes),
    };
    let map = match t {
        "連続" | "連続写像" | "continuous" => Some(vec![M::Continuous]),
        "単射" | "injective" => Some(vec![M::Injective]),
        "全射" | "surjective" => Some(vec![M::Surjective]),
        "全単射" | "bijective" => Some(vec![M::Injective, M::Surjective]),
        "連続な単射" | "連続単射" => Some(vec![M::Continuous, M::Injective]),
        "連続な全射" | "連続全射" => Some(vec![M::Continuous, M::Surjective]),
        "連続な全単射" | "連続全単射" => Some(vec![M::Continuous, M::Injective, M::Surjective]),
        _ => None,
    };
    if let Some(m) = map {
        return Some((Said::Map(m), yes));
    }
    if matches!(t, "空" | "空集合" | "empty") {
        return Some((Said::Empty, yes));
    }
    let t = ["な部分集合", "部分集合", "な集合", "集合", "な空間", "空間", "subset", "set", "space"].iter().find_map(|e| t.strip_suffix(e)).filter(|r| !r.is_empty()).unwrap_or(t);
    let t = if english.is_some() { ["an", "a"].iter().find_map(|h| t.strip_prefix(h)).filter(|r| ["open", "closed", "compact", "connected", "countable", "Hausdorff", "finite"].contains(r)).unwrap_or(t) } else { t };
    let set = match t {
        "連結" | "connected" => vec![(P::Connected, true)],
        "弧状連結" | "pathconnected" | "path-connected" => vec![(P::Path, true)],
        "コンパクト" | "compact" => vec![(P::Compact, true)],
        "ハウスドルフ" | "Hausdorff" | "T_2" => vec![(P::Hausdorff, true)],
        "コンパクトハウスドルフ" => vec![(P::Compact, true), (P::Hausdorff, true)],
        "開" | "open" => vec![(P::Open, true)],
        "閉" | "closed" => vec![(P::Closed, true)],
        "開かつ閉" | "閉かつ開" | "clopen" => vec![(P::Open, true), (P::Closed, true)],
        "有界" | "bounded" => vec![(P::Bounded, true)],
        "有界閉" | "有界な閉" | "有界かつ閉" | "閉かつ有界" | "closedandbounded" => vec![(P::Closed, true), (P::Bounded, true)],
        "可算" | "高々可算" | "たかだか可算" | "countable" => vec![(P::Countable, true)],
        "非可算" | "不可算" | "非可算無限" | "uncountable" => vec![(P::Countable, false)],
        "可算無限" | "countablyinfinite" => vec![(P::Countable, true), (P::Finite, false)],
        "有限" | "finite" => vec![(P::Finite, true)],
        "無限" | "infinite" => vec![(P::Finite, false)],
        _ => return None,
    };
    Some((Said::Set(set), yes))
}

struct Reader<'a> {
    c: Vec<char>,
    at: usize,
    page: &'a mut Page,
}

impl Reader<'_> {
    fn peek(&mut self) -> Option<char> {
        while self.c.get(self.at).is_some_and(|c| c.is_whitespace()) {
            self.at += 1;
        }
        self.c.get(self.at).copied()
    }

    fn eat(&mut self, w: &str) -> bool {
        self.peek();
        let hit = self.c[self.at..].iter().copied().take(w.chars().count()).eq(w.chars());
        self.at += if hit { w.chars().count() } else { 0 };
        hit
    }

    fn iff(&mut self) -> Option<F> {
        let a = self.then()?;
        if !self.eat("⇔") {
            return Some(a);
        }
        let b = self.then()?;
        (self.peek() != Some('⇔')).then(|| F::and(F::then(a.clone(), b.clone()), F::then(b, a)))
    }

    fn then(&mut self) -> Option<F> {
        let a = self.or()?;
        Some(if self.eat("⇒") { F::then(a, self.then()?) } else { a })
    }

    fn or(&mut self) -> Option<F> {
        let mut a = self.and()?;
        while self.eat("∨") {
            a = F::Or(Box::new(a), Box::new(self.and()?));
        }
        Some(a)
    }

    fn and(&mut self) -> Option<F> {
        let mut a = self.not()?;
        while self.eat("∧") {
            a = F::and(a, self.not()?);
        }
        Some(a)
    }

    fn not(&mut self) -> Option<F> {
        if self.eat("¬") {
            return Some(F::not(self.not()?));
        }
        let from = self.at;
        if let Some(f) = self.atom() {
            return Some(f);
        }
        self.at = from;
        self.eat("(").then_some(())?;
        let f = self.iff()?;
        self.eat(")").then_some(f)
    }

    fn name(&mut self) -> Option<String> {
        let c = self.peek().filter(|c| c.is_ascii_alphabetic())?;
        // AB・sin のような続きは、この文でない
        if self.c.get(self.at + 1).is_some_and(|d| d.is_ascii_alphanumeric()) {
            return None;
        }
        self.at += 1;
        if self.c.get(self.at) != Some(&'_') {
            return Some(c.to_string());
        }
        let wrapped = self.c.get(self.at + 1) == Some(&'(');
        let from = self.at + 1 + usize::from(wrapped);
        let digits: String = self.c.get(from..)?.iter().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() || wrapped && self.c.get(from + digits.len()) != Some(&')') {
            return None;
        }
        self.at = from + digits.len() + usize::from(wrapped);
        Some(format!("{c}_{digits}"))
    }

    fn set(&mut self) -> Option<S> {
        let mut a = self.meets()?;
        let mut first = None;
        while let Some(c @ ('∪' | '∖')) = self.peek() {
            if first.is_some_and(|f| f != c) {
                return None;
            }
            first = Some(c);
            self.at += 1;
            let b = Box::new(self.meets()?);
            a = if c == '∪' { S::Join(Box::new(a), b) } else { S::Minus(Box::new(a), b) };
        }
        Some(a)
    }

    fn meets(&mut self) -> Option<S> {
        let mut a = self.products()?;
        while self.eat("∩") {
            a = S::Meet(Box::new(a), Box::new(self.products()?));
        }
        Some(a)
    }

    fn products(&mut self) -> Option<S> {
        let mut a = self.post()?;
        while self.eat("×") {
            a = S::Times(Box::new(a), Box::new(self.post()?));
        }
        Some(a)
    }

    fn group(&mut self) -> Option<Box<S>> {
        self.eat("(").then_some(())?;
        let a = self.set()?;
        self.eat(")").then(|| Box::new(a))
    }

    fn operand(&mut self) -> Option<Box<S>> {
        if self.peek() == Some('(') { self.group() } else { self.post().map(Box::new) }
    }

    /// $\mathbb R$・$\mathbb R^n$ の次元
    fn real(&mut self) -> Option<S> {
        if !self.eat("^(") {
            return Some(S::Real(1));
        }
        let up: String = self.c[self.at..].iter().take_while(|c| **c != ')').collect();
        self.at += up.chars().count();
        self.eat(")").then_some(())?;
        match up.trim().parse::<u32>() {
            Ok(n) if n > 0 => Some(S::Real(n)),
            Err(_) if matches!(up.trim(), "n" | "m" | "d" | "k" | "N") => Some(S::Real(0)),
            _ => None,
        }
    }

    /// 端が数か文字の区間 $[0,1]$・$(a,b)$。ほかの区間があれば読まない
    fn interval(&mut self) -> Option<S> {
        let left = self.peek().filter(|c| matches!(c, '(' | '['))?;
        let inside: String = self.c[self.at + 1..].iter().take_while(|c| !matches!(c, ')' | ']' | '(' | '[')).collect();
        let right = *self.c.get(self.at + 1 + inside.chars().count())?;
        let (a, b) = inside.split_once(',').map(|(a, b)| (a.trim(), b.trim()))?;
        let order = match (a.parse::<f64>(), b.parse::<f64>()) {
            (Ok(a), Ok(b)) => a < b,
            _ => (a, b) == ("a", "b") || (a, b) == ("c", "d"),
        };
        let text = format!("{left}{a},{b}{right}");
        if !order || !matches!(right, ')' | ']') || self.page.interval.as_ref().is_some_and(|t| *t != text) {
            return None;
        }
        self.page.interval = Some(text);
        self.at += inside.chars().count() + 2;
        Some(S::Interval(u8::from(left == '[') + 2 * u8::from(right == ']')))
    }

    fn post(&mut self) -> Option<S> {
        let mut a = if ["@cl", "conj", "{cl}"].iter().any(|w| self.eat(w)) {
            S::Closure(self.group()?)
        } else if self.eat("@interior") || self.eat("{int}") {
            S::Inner(self.operand()?)
        } else if self.eat("∂") {
            S::Edge(self.operand()?)
        } else if ["{cal_P}", "{scr_P}", "{frak_P}"].iter().any(|w| self.eat(w)) {
            S::Power(self.group()?)
        } else if self.eat("∅") {
            S::Empty
        } else if self.eat("ℝ") {
            self.real()?
        } else if let Some(s) = self.interval() {
            s
        } else if self.peek() == Some('(') {
            *self.group()?
        } else {
            let n = self.name()?;
            if n.starts_with(|c: char| c.is_ascii_lowercase()) {
                self.page.use_map(n)?;
                let back = self.eat("^(-1)");
                let a = self.group()?;
                if back { S::Pre(a) } else { S::Image(a) }
            } else {
                S::Letter(self.page.letter(n))
            }
        };
        loop {
            a = if ["^(c)", "^c", "ᶜ"].iter().any(|w| self.eat(w)) {
                S::Not(Box::new(a))
            } else if ["^(°)", "^°", "°"].iter().any(|w| self.eat(w)) {
                S::Inner(Box::new(a))
            } else if let Some(k) = self.power() {
                // Aⁿ（n ≥ 1）の性質は、どれも A×A の性質と同じ条件で決まる
                if k == "1" { a } else { S::Times(Box::new(a.clone()), Box::new(a)) }
            } else {
                return Some(a);
            };
        }
    }

    /// 直積の累乗 $A^2$・$A^n$ の指数。指数の違うものが 2 つあれば読まない
    fn power(&mut self) -> Option<String> {
        let from = self.at;
        let k = self.eat("^(").then(|| self.c[self.at..].iter().take_while(|c| **c != ')').collect::<String>())?;
        self.at += k.chars().count() + 1;
        let fits = matches!(k.as_str(), "n" | "m" | "k") || k.parse::<u32>().is_ok_and(|k| k > 0);
        if !fits || self.page.power.as_ref().is_some_and(|p| *p != k) {
            self.at = from;
            return None;
        }
        self.page.power = Some(k.clone());
        Some(k)
    }

    /// 述語の文（「は」か is の後ろ、つなぐ記号まで。空白は除く）
    fn tail(&mut self) -> Option<String> {
        self.peek();
        let english = self.c[self.at..].starts_with(&['i', 's']) || self.c[self.at..].starts_with(&['a', 'r', 'e']);
        if !english && !self.eat("は") && !self.eat("が") {
            return None;
        }
        let text: String = self.c[self.at..].iter().take_while(|c| !"∧∨⇒⇔()".contains(**c)).collect();
        // 「ℝ^(n) の有界閉集合」の括弧
        let text = if text.trim_end().ends_with("ℝ^") { self.c[self.at..].iter().take_while(|c| !"∧∨⇒⇔".contains(**c)).collect() } else { text };
        self.at += text.chars().count();
        Some(text.chars().filter(|c| !c.is_whitespace()).collect())
    }

    /// 「f は連続」・「A, B は連結」・「A は X の閉集合」・関係の鎖
    fn atom(&mut self) -> Option<F> {
        let from = self.at;
        // 写像の言葉と、点の所属
        if let Some(n) = self.name().filter(|n| n.starts_with(|c: char| c.is_ascii_lowercase())) {
            if let Some(t) = self.tail() {
                let (Said::Map(m), yes) = word(&t)? else { return None };
                self.page.use_map(n)?;
                return Some(m.into_iter().map(|m| F::Is(Atom::Map(m))).reduce(F::and)?.signed(yes));
            }
            if self.eat("∈") {
                return Some(F::Is(Atom::Point(n, self.set()?)));
            }
        }
        self.at = from;
        let mut subjects = vec![self.set()?];
        while self.eat(",") {
            subjects.push(self.set()?);
        }
        if let Some(t) = self.tail() {
            let (t, within) = self.place(&t);
            if t == "部分集合" {
                let x = within?;
                return subjects.into_iter().map(|s| F::Is(Atom::Within(s, x.clone()))).reduce(F::and);
            }
            let (said, yes) = word(&t)?;
            let own = |s: &S| match &said {
                Said::Map(_) => None,
                Said::Empty => Some(F::Is(Atom::Empty(s.clone()))),
                Said::Set(v) => v.iter().map(|(p, y)| F::Is(Atom::Has(*p, s.clone())).signed(*y)).reduce(F::and),
            };
            return subjects
                .into_iter()
                .map(|s| {
                    let f = own(&s)?.signed(yes);
                    Some(match &within {
                        Some(x) => F::and(F::Is(Atom::Within(s, x.clone())), f),
                        None => f,
                    })
                })
                .collect::<Option<Vec<F>>>()?
                .into_iter()
                .reduce(F::and);
        }
        let [first] = &subjects[..] else { return None };
        let mut left = first.clone();
        let mut out = Vec::new();
        while let Some(c) = self.peek().filter(|c| "=≠⊂⊆⊃⊇⊄⊈".contains(*c)) {
            self.at += 1;
            let right = self.set()?;
            let within = |a: &S, b: &S| F::Is(Atom::Within(a.clone(), b.clone()));
            let same = match (&left, &right) {
                (s, S::Empty) | (S::Empty, s) => F::Is(Atom::Empty(s.clone())),
                _ => F::and(within(&left, &right), within(&right, &left)),
            };
            out.push(match c {
                '=' | '≠' => same.signed(c == '='),
                '⊃' | '⊇' => within(&right, &left),
                _ => within(&left, &right).signed(matches!(c, '⊂' | '⊆')),
            });
            left = right;
        }
        out.into_iter().reduce(F::and)
    }

    /// 「$X$ の閉集合」・「$\mathbb R^n$ の中で閉」の、残りと空間
    fn place(&mut self, t: &str) -> (String, Option<S>) {
        for cut in ["の中で", "において", "の", "で"] {
            let Some((head, rest)) = t.split_once(cut) else { continue };
            let held = self.page.clone();
            let mut inner = Reader { c: head.chars().collect(), at: 0, page: &mut *self.page };
            let s = inner.post().filter(|_| inner.peek().is_none());
            match s {
                Some(S::Letter(k)) => {
                    if !self.page.wholes.contains(&k) {
                        self.page.wholes.push(k);
                    }
                    return (rest.to_string(), Some(S::Letter(k)));
                }
                Some(S::Real(n)) => return (rest.to_string(), Some(S::Real(n))),
                _ => *self.page = held,
            }
        }
        (t.to_string(), None)
    }
}

/// 行の全部を読む（「ならば」「かつ」も記号と同じ）
fn read_row(line: &str, page: &mut Page) -> Option<F> {
    let text = [("であるならば", "⇒"), ("ならば", "⇒"), ("または", "∨"), ("かつ,", "∧"), ("であり,", "∧"), ("連続で ", "連続∧"), ("連結で ", "連結∧"), ("コンパクトで ", "コンパクト∧"), ("集合で ", "集合∧"), ("射で ", "射∧"), ("可算で ", "可算∧"), ("ハウスドルフで ", "ハウスドルフ∧")].iter().fold(line.trim().to_string(), |t, (a, b)| t.replace(a, b));
    let mut r = Reader { c: text.chars().collect(), at: 0, page };
    let f = r.iff()?;
    r.peek().is_none().then_some(f)
}

/// 宣言 $f:X\to Y$
fn declared(line: &str) -> Option<(String, String, String)> {
    let (f, r) = line.split_once(':')?;
    let (x, y) = r.split_once('→')?;
    let (f, x, y) = (f.trim(), x.trim(), y.trim());
    let capital = |t: &str| t.len() == 1 && t.starts_with(|c: char| c.is_ascii_uppercase());
    (f.len() == 1 && f.starts_with(|c: char| c.is_ascii_lowercase()) && capital(x) && capital(y)).then(|| (f.into(), x.into(), y.into()))
}

/// 宣言 $f:\mathbb R\to\mathbb R$・$f:\mathbb R^n\to\mathbb R^m$・$f:[a,b]\to\mathbb R$ の名前と両側
fn real_map(line: &str) -> Option<(String, (Option<u32>, u32))> {
    // 画面は f:ℝ→ℝ を @mapdecl(f;1;1) にする
    if let Some(r) = line.trim().strip_prefix("@mapdecl(").and_then(|r| r.strip_suffix(')')) {
        let v: Vec<&str> = r.split(';').map(str::trim).collect();
        let [f, x, y] = v[..] else { return None };
        return (f.len() == 1).then_some((f.to_string(), (Some(x.parse().ok()?), y.parse().ok()?)));
    }
    let (f, r) = line.split_once(':')?;
    let (x, y) = r.split_once('→')?;
    let side = |t: &str| {
        let mut page = Page::default();
        let mut r = Reader { c: t.chars().collect(), at: 0, page: &mut page };
        let s = r.post()?;
        r.peek().is_none().then_some(s)
    };
    let f = f.trim();
    let low = match side(x)? {
        S::Real(n) => Some(n),
        S::Interval(_) => None,
        _ => return None,
    };
    let S::Real(high) = side(y)? else { return None };
    (f.len() == 1 && f.starts_with(|c: char| c.is_ascii_lowercase())).then(|| (f.to_string(), (low, high)))
}

// ---------------------------------------------------------------------------
// 空間
// ---------------------------------------------------------------------------

/// 式の文字を、始域と終域に分ける。合わなければ None
fn side(s: &S, high: Option<bool>, sides: &mut [Option<bool>]) -> Option<Option<bool>> {
    Some(match s {
        S::Letter(k) => {
            if let (Some(a), Some(b)) = (sides[*k], high) {
                (a == b).then_some(())?;
            }
            sides[*k] = sides[*k].or(high);
            sides[*k]
        }
        S::Empty | S::Real(_) | S::Interval(_) => high,
        S::Not(a) | S::Closure(a) | S::Inner(a) | S::Edge(a) => side(a, high, sides)?,
        S::Meet(a, b) | S::Join(a, b) | S::Minus(a, b) => {
            let h = side(a, high, sides)?;
            let h = side(b, h, sides)?;
            side(a, h, sides)?
        }
        S::Image(a) => {
            side(a, Some(false), sides)?;
            (high != Some(false)).then_some(Some(true))?
        }
        S::Pre(a) => {
            side(a, Some(true), sides)?;
            (high != Some(true)).then_some(Some(false))?
        }
        // 積・冪集合は、別の空間の集合
        S::Times(a, b) => {
            side(a, None, sides)?;
            side(b, None, sides)?;
            high.is_none().then_some(None)?
        }
        S::Power(a) => {
            side(a, None, sides)?;
            high.is_none().then_some(None)?
        }
    })
}

/// 全体の空間と、文字の置き場所。始域と終域が合わない文は None
fn places(page: &Page, atoms: &[&Atom]) -> Option<Place> {
    let mut sides: Vec<Option<bool>> = vec![None; page.letters.len()];
    let both = page.map.as_ref().and_then(|m| m.1);
    if let Some((x, y)) = both {
        (x != y).then_some(())?;
        (sides[x], sides[y]) = (Some(false), Some(true));
    }
    // 後の文で側が決まる文字があるので、2 回
    for _ in 0..2 {
        for a in atoms {
            let sets = a.sets();
            let h = sets.iter().try_fold(None, |h, s| side(s, h, &mut sides))?;
            sets.iter().try_fold(h, |h, s| side(s, h, &mut sides))?;
        }
    }
    // 演算に使う文字・ほかの集合の部分集合の文字は、全体の空間でない
    let operand = |k: usize| atoms.iter().any(|a| a.sets().iter().any(|s| s.any(&|t| !matches!(t, S::Image(_) | S::Pre(_) | S::Minus(..)) && t.parts().contains(&&S::Letter(k)))));
    let inside = |k: usize| atoms.iter().any(|a| matches!(a, Atom::Within(S::Letter(j), b) if *j == k && *b != S::Letter(k) && !atoms.contains(&&Atom::Within(b.clone(), S::Letter(k)))));
    let whole = |k: usize| !operand(k) && !inside(k);
    let hausdorff: Vec<usize> = (0..page.letters.len()).filter(|k| atoms.iter().any(|a| matches!(a, Atom::Has(P::Hausdorff, S::Letter(j)) if j == k))).collect();
    let real = atoms.iter().find_map(|a| if let Atom::Within(_, S::Real(n)) = a { Some(*n) } else { None });
    // ℝⁿ は「ℝⁿ の部分集合」としてだけ読む。次元の違うものが 2 つあれば読まない
    let others = atoms.iter().any(|a| match a {
        Atom::Within(s, S::Real(n)) => Some(*n) != real || s.any(&|t| matches!(t, S::Real(_))),
        a => a.sets().iter().any(|s| s.any(&|t| matches!(t, S::Real(_)))),
    });
    if others || both.is_some() && real.is_some() {
        return None;
    }
    let uses = |f: &dyn Fn(&S) -> bool| atoms.iter().any(|a| a.sets().iter().any(|s| s.any(f)));
    if let Some((low, high)) = page.numbers {
        // 区間の上の写像は、区間の像だけを読む（部分集合の開・閉は、区間の中での話になる）
        if low.is_none() && (sides.contains(&Some(false)) || uses(&|s| matches!(s, S::Pre(_)))) || real.is_some() {
            return None;
        }
        return Some(Place { rooms: [low.map_or(Room::Any, Room::Real), Room::Real(high)], sides });
    }
    if uses(&|s| matches!(s, S::Interval(_))) && (both.is_some() || page.map.is_none()) {
        return None;
    }
    let low = match (both, real, &page.wholes[..]) {
        (Some((x, _)), _, _) => Room::Letter(x),
        (_, Some(n), _) => Room::Real(n),
        (_, _, [k]) => Room::Letter(*k),
        (_, _, [_, ..]) => return None,
        _ => {
            // 別の空間 Y のある文の X は、その全体でない
            let x = page.letters.iter().position(|n| n == "X").filter(|_| !page.letters.iter().any(|n| n == "Y" || n == "Z")).or(if let [k] = hausdorff[..] { Some(k) } else { None });
            x.filter(|k| whole(*k)).map_or(Room::Any, Room::Letter)
        }
    };
    Some(Place { rooms: [low, both.map_or(Room::Any, |b| Room::Letter(b.1))], sides })
}

// ---------------------------------------------------------------------------
// 答え
// ---------------------------------------------------------------------------

/// この段が受け持つ性質か（開集合・閉集合だけの文は `views/any_letters` が答える）
fn ours(a: &Atom) -> bool {
    matches!(a, Atom::Has(P::Connected | P::Path | P::Compact | P::Hausdorff | P::Countable | P::Bounded, _)) || a.sets().iter().any(|s| s.any(&|t| matches!(t, S::Interval(_))))
}

struct Found {
    truth: Option<bool>,
    notes: Vec<String>,
}

fn decide(page: &Page, f: &F) -> Option<Found> {
    let mut atoms = Vec::new();
    f.atoms(&mut atoms);
    let place = places(page, &atoms)?;
    let cases = f.cases(false)?;
    let theorems = |used: Vec<&str>| if used.is_empty() { Vec::new() } else { vec![format!("使った定理: {}", used.join("。"))] };
    let proof = |extra| prove::all(page, &place, &cases, extra).map(theorems);
    if let Some(notes) = proof(prove::Extra::None) {
        return Some(Found { truth: Some(true), notes });
    }
    let counter = |e: String| Found { truth: Some(false), notes: vec![format!("反例: {e}")] };
    if let Some(e) = worlds::metric(page, &place, &cases) {
        return Some(counter(e));
    }
    let needs = |room: &str, notes: Vec<String>| {
        let mut all = vec![format!("{room}の中では成り立ちますが、ほかの位相空間では成り立たないことがあります。全体の空間の行（「K ⊂ ℝⁿ」・「X はハウスドルフ」など）を足すと決まります")];
        all.extend(notes);
        Found { truth: None, notes: all }
    };
    let mapped = atoms.iter().any(|a| a.maps());
    if place.rooms.iter().take(1 + usize::from(mapped)).any(|r| !matches!(r, Room::Real(_))) {
        let hausdorff = atoms.iter().any(|a| matches!(a, Atom::Has(P::Hausdorff, _)));
        if let Some(notes) = (!hausdorff).then(|| proof(prove::Extra::Hausdorff)).flatten() {
            return Some(needs("ハウスドルフ空間（ℝⁿ など）", notes));
        }
        if let Some(notes) = (!hausdorff).then(|| proof(prove::Extra::Real)).flatten() {
            return Some(needs("ℝⁿ ", notes));
        }
        if let Some(e) = worlds::finite(page, &place, &cases) {
            return Some(counter(e));
        }
    }
    Some(Found { truth: None, notes: vec!["ここで使える定理からは示せず、区間・平面の図形・点が 3 個までの位相空間にも、反例は見つかりません".into()] })
}

/// 1 つの文字の性質・文字どうしの関係だけの行（次の行の条件のつもりかもしれない）か
fn short(f: &F) -> bool {
    fn flat(f: &F) -> bool {
        match f {
            F::Is(_) => true,
            F::Not(a) => flat(a),
            F::And(a, b) => flat(a) && flat(b),
            F::Or(..) => false,
        }
    }
    let mut atoms = Vec::new();
    f.atoms(&mut atoms);
    flat(f) && atoms.iter().all(|a| matches!(a, Atom::Empty(_)) || a.sets().iter().all(|s| s.parts().is_empty()))
}

/// この行の条件になる上の行を集めたもの
struct Given {
    rows: Vec<F>,
    /// 文字の合う、読めない言葉の条件
    unread: Option<String>,
}

/// 文字でつながる上の行 `rows` を、条件として読む
fn given(rows: &[&str], page: &mut Page, settled: &dyn Fn(&str) -> bool) -> Given {
    let mut used = vec![false; rows.len()];
    let mut out = Given { rows: Vec::new(), unread: None };
    loop {
        let before = out.rows.len();
        for (k, l) in rows.iter().enumerate() {
            if used[k] {
                continue;
            }
            let mut own = page.clone();
            let Some(f) = read_row(l, &mut own) else {
                if l.split_once('は').is_some_and(|(h, _)| page.letters.iter().chain(page.map.iter().map(|m| &m.0)).any(|n| n == h.trim())) {
                    out.unread = Some(l.to_string());
                }
                continue;
            };
            let mut atoms = Vec::new();
            f.atoms(&mut atoms);
            // 全体の空間 X の行「X はハウスドルフ」は、この行に X が無くても条件
            let room = page.map.is_none() && atoms.iter().all(|a| matches!(a, Atom::Has(_, S::Letter(k)) if own.letters[*k] == "X"));
            let linked = room || atoms.iter().any(|a| a.maps() && page.map.is_some() || a.letters().iter().any(|n| *n < page.letters.len()));
            if linked && own.letters.len() < 8 && !own.letters.iter().any(|n| settled(n)) {
                used[k] = true;
                *page = own;
                out.rows.push(f);
            }
        }
        if out.rows.len() == before {
            return out;
        }
    }
}

/// 連結・コンパクト・ハウスドルフ・可算の文
pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    const WORDS: [&str; 9] = ["有界", "連結", "コンパクト", "ハウスドルフ", "可算", "onnected", "ompact", "ausdorff", "ountabl"];
    // f([0,1])・f((0,1)) は開集合 も
    let image = ["([", "(("].iter().any(|w| line.contains(w)) && line.contains('は') && line.contains('集');
    let has = |l: &str| image || WORDS.iter().any(|w| l.contains(w));
    let at = sheet.lines.iter().position(|l| l.trim() == line.trim()).unwrap_or(sheet.lines.len());
    let above = &sheet.lines[..at];
    if !has(line) && !above.iter().any(|l| has(l)) {
        return Ok(None);
    }
    // 球面 Sⁿ を、集合 S の直積と読まない
    if known(line, sheet, &mut Vec::new())?.is_some() {
        return Ok(None);
    }
    let mut page = Page::default();
    for (f, x, y) in sheet.lines.iter().filter_map(|l| declared(l)) {
        if page.map.is_some() {
            return Ok(None);
        }
        page = Page { letters: vec![x, y], map: Some((f, Some((0, 1)))), ..Page::default() };
    }
    for (f, numbers) in sheet.lines.iter().filter_map(|l| real_map(l)) {
        if page.map.is_some() {
            return Ok(None);
        }
        page = Page { map: Some((f, None)), numbers: Some(numbers), ..Page::default() };
    }
    // 宣言 f:X→Y を使わない行は、写像の無い文として読む
    let mut alone = Page::default();
    if page.map.is_some() && read_row(line, &mut alone).is_some_and(|_| alone.map.is_none() && !alone.letters.iter().any(|n| page.letters.contains(n))) {
        page = Page::default();
    }
    let Some(goal) = read_row(line, &mut page) else { return Ok(None) };
    let settled = |n: &str| sheet.params.contains_key(n) || sheet.lines.iter().any(|l| l.trim() != line.trim() && declared(l).is_none() && crate::views::unnamed_sets::settles(l, n));
    let drawn = |f: &str| sheet.lines.iter().any(|l| crate::parser::definition_head(l.trim()).is_some_and(|d| d.0 == f));
    if page.letters.iter().any(|n| settled(n)) || page.map.as_ref().is_some_and(|m| drawn(&m.0)) {
        return Ok(None);
    }
    // 論理の記号の無い行だけが、条件になる
    let rows: Vec<&str> = above.iter().map(|l| l.trim()).filter(|l| !l.is_empty() && declared(l).is_none() && real_map(l).is_none() && !l.contains(['⇒', '⇔', '∨']) && !l.contains("ならば")).collect();
    let Given { rows, unread } = given(&rows, &mut page, &settled);
    let mut atoms = Vec::new();
    goal.atoms(&mut atoms);
    let (worded, mine) = (atoms.iter().any(|a| matches!(a, Atom::Has(..))), atoms.iter().any(|a| ours(a)));
    rows.iter().for_each(|g| g.atoms(&mut atoms));
    let count = rows.len();
    let small = short(&goal);
    if !atoms.iter().any(|a| ours(a)) || small && count == 0 {
        return Ok(None);
    }
    let whole = match rows.iter().cloned().reduce(F::and) {
        Some(g) => {
            // 条件だけで矛盾すれば、何も言わない
            let alone = F::not(g.clone());
            if places(&page, &atoms).is_some_and(|p| alone.cases(false).is_some_and(|c| prove::all(&page, &p, &c, prove::Extra::None).is_some())) {
                return Ok(None);
            }
            F::then(g, goal.clone())
        }
        None => goal.clone(),
    };
    let Some(mut found) = decide(&page, &whole) else { return Ok(None) };
    let mut missing = "";
    if found.truth != Some(true) {
        // 条件のつもりかもしれない行と、言葉の無い行は、真のときだけ
        if !worded || !mine && count == 0 || small && found.truth.is_none() {
            return Ok(None);
        }
        if small {
            missing = "（上の行だけからは言えません）";
            found.truth = None;
            found.notes = found.notes.iter().map(|n| n.replacen("反例", "成り立たない例", 1)).chain(["次の行の条件として書いた行なら、このままで条件になります".to_string()]).collect();
        }
        if let Some(l) = unread {
            missing = "（上の行に、条件として読めないものがあります）";
            found = Found { truth: None, notes: vec![format!("上の行「{l}」は、まだ条件として使えません")] };
        }
    }
    if count > 0 {
        notes.push(if count == 1 { "上の行を条件にしました".into() } else { format!("上の {count} 行を条件にしました") });
    }
    if line.contains("conj(") {
        notes.push("上の線は、閉包と読みました".into());
    }
    if atoms.iter().any(|a| matches!(a, Atom::Has(P::Countable, _))) {
        notes.push("「可算」は、有限か可算無限と読みました".into());
    }
    if let Some(Place { rooms: [Room::Letter(x), _], .. }) = places(&page, &atoms).filter(|_| page.map.is_none()) {
        // 「K ⊂ X」と書いていない集合
        let loose: Vec<String> = (0..page.letters.len()).filter(|k| *k != x && !atoms.iter().any(|a| matches!(a, Atom::Within(S::Letter(j), S::Letter(y)) if j == k && *y == x))).map(|k| worlds::shown(&page.letters[k])).collect();
        if !loose.is_empty() {
            notes.push(format!("{} は {} の部分集合と読みました", loose.join(", "), worlds::shown(&page.letters[x])));
        }
    }
    notes.extend(found.notes);
    let names: Vec<String> = page.letters.iter().chain(page.map.iter().map(|m| &m.0)).map(|n| worlds::shown(n)).collect();
    let kind = match found.truth {
        Some(true) => format!("成り立つ（真）。条件を満たすどの {} でも成り立ちます", names.join(", ")),
        Some(false) => "成り立たない（偽）".to_string(),
        None => format!("真か偽か、この方法では決められません{missing}"),
    };
    Ok(Some(answer(Answer { kind, latex: String::new() })))
}

/// 数の集合と区間の「$\mathbb R$ はハウスドルフ」と、次元が文字の「$\mathbb R^n$ は連結」・「$S^n$ はコンパクト」
pub(crate) fn known(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if line.contains(['⇒', '⇔', '∧', '∨', '¬', '=', '/']) {
        return Ok(None);
    }
    let Some((subject, tail)) = line.split_once('は').or_else(|| line.split_once(" is").map(|(s, _)| (s, &line[s.len()..]))) else { return Ok(None) };
    let t: String = subject.chars().filter(|c| !c.is_whitespace()).collect();
    let Some((Said::Set(v), yes)) = word(&tail.chars().filter(|c| !c.is_whitespace()).collect::<String>()) else { return Ok(None) };
    let free = |n: &str| !sheet.params.contains_key(n) && !sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| h.trim() == n));
    let power = |base: &str| ["n", "m", "d", "k"].iter().any(|n| t == format!("{base}^({n})") && free(n));
    let (sphere, real) = (power("S") && free("S"), power("ℝ"));
    let numbers = t.contains(['ℝ', 'ℚ', 'ℤ', 'ℕ', '[']) && t.chars().all(|c| "ℝℚℤℕ∪∩∖×()[],.-∞".contains(c) || c.is_ascii_digit());
    let mut all = true;
    for (p, y) in &v {
        let holds = match p {
            P::Hausdorff if sphere || real || numbers => true,
            P::Connected | P::Path | P::Open | P::Closed if real => true,
            P::Compact | P::Bounded if real => false,
            P::Compact | P::Closed | P::Bounded if sphere => true,
            _ => return Ok(None),
        };
        all &= holds == *y;
        notes.push(match (p, holds) {
            (P::Hausdorff, _) => "違う 2 点は、距離の半分を半径とする開球で分けられます",
            (_, false) => "ℝⁿ（n ≥ 1）は有界でないので、コンパクトではありません",
            (P::Compact, _) => "ℝⁿ⁺¹ の有界閉集合なので、コンパクトです",
            (P::Connected | P::Path, _) => "どの 2 点も線分で結べます",
            _ => "全体の空間は、開集合で閉集合です",
        }.into());
    }
    Ok(Some(answer(Answer { kind: if all == yes { "成り立つ（真）" } else { "成り立たない（偽）" }.into(), latex: String::new() })))
}

/// 決めた集合の「$S$ は可算」・「$S$ は非可算」を、濃度の比べに直す（計算は `views/unbounded/cardinals.rs`）
pub(crate) fn sizes(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !["可算", "無限", "有限", "ountabl"].iter().any(|w| line.contains(w)) && !(line.contains("isprime") && line.contains('∞')) || line.contains(['⇒', '⇔', '∨', '¬']) {
        return Ok(None);
    }
    // 素数の集合の個数 ∞ は、無限集合のこと
    let solid: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    if let Some(set) = solid.strip_prefix("abs(").and_then(|r| r.strip_suffix(")=∞")).filter(|s| s.contains("isprime")) {
        return Ok(Some(format!("abs({set})>={{aleph}}_0")));
    }
    let Some((subject, tail)) = line.split_once('は').or_else(|| line.split_once(" is").map(|(s, _)| (s, &line[s.len()..]))) else { return Ok(None) };
    let (subject, tail) = (subject.trim(), tail.chars().filter(|c| !c.is_whitespace()).collect::<String>());
    let concrete = |t: &str| t.contains(['ℕ', 'ℤ', 'ℚ', 'ℝ', 'ℂ', '⦃', '[']) || t.trim_start().starts_with('(') && t.contains(',');
    let named = subject.len() == 1 && sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| h.trim() == subject && concrete(r)));
    if !(concrete(subject) || named) || subject.contains('は') {
        return Ok(None);
    }
    let Some((Said::Set(v), yes)) = word(&tail) else { return Ok(None) };
    let sign = match (&v[..], yes) {
        ([(P::Countable, a)], yes) => if *a == yes { "<=" } else { ">" },
        ([(P::Countable, true), (P::Finite, false)], yes) => if yes { "=" } else { "≠" },
        // 有限・無限だけの文は、素数の集合だけ（ほかの集合は、今までの道が答える）
        ([(P::Finite, a)], yes) if subject.contains("isprime") => if *a == yes { "<" } else { ">=" },
        _ => return Ok(None),
    };
    if matches!(v[..], [(P::Countable, _)]) {
        notes.push("「可算」は、有限か可算無限と読みました".into());
    }
    Ok(Some(format!("abs({subject}){sign}{{aleph}}_0")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 決まった順の乱数
    struct Dice(u64);

    impl Dice {
        fn roll(&mut self, n: usize) -> usize {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) as usize % n
        }

        fn pick<'a>(&mut self, v: &[&'a str]) -> &'a str {
            v[self.roll(v.len())]
        }

        fn set(&mut self, mapped: bool, high: bool) -> String {
            let own: &[&str] = if high { &["C", "D"] } else { &["A", "B"] };
            let (a, b) = (self.pick(own), self.pick(own));
            match self.roll(if mapped { 11 } else { 9 }) {
                0 => format!("{a}∪{b}"),
                1 => format!("{a}∩{b}"),
                2 => format!("{a}∖{b}"),
                3 => format!("@cl({a})"),
                4 => format!("@interior ({a})"),
                5 => format!("∂({a})"),
                6..=8 => a.to_string(),
                _ if high => format!("f({})", self.pick(&["A", "B"])),
                _ => format!("f^(-1)({})", self.pick(&["C", "D"])),
            }
        }

        fn fact(&mut self, mapped: bool) -> String {
            let high = mapped && self.roll(2) == 0;
            let (s, t) = (self.set(mapped, high), self.set(mapped, high));
            match self.roll(8) {
                0 => format!("({s})⊆({t})"),
                1 => format!("({s})∩({t})≠∅"),
                _ => format!("{s} は{}", self.pick(&["連結", "弧状連結", "コンパクト", "開集合", "閉集合", "可算", "非可算", "有限集合", "有界", "ハウスドルフ"])),
            }
        }
    }

    /// 定理で「真」と示した文に、反例が 1 つも無い（2 つの道は別々に作ってあるので、どちらの写し間違いも見つかる）
    #[test]
    fn proofs_and_examples_never_disagree() {
        let mut dice = Dice(20_270_101);
        let (mut proofs, mut examples) = (0, 0);
        for round in 0..3_000 {
            let mapped = round % 3 == 0;
            let mut given: Vec<String> = (0..1 + dice.roll(3)).map(|_| dice.fact(mapped)).collect();
            if mapped {
                given.push(dice.pick(&["f は連続", "f は連続", "f は単射", "f は全射"]).into());
            }
            if dice.roll(4) == 0 && !mapped {
                given.push(dice.pick(&["A⊆ℝ", "A⊆ℝ^(n)", "A⊆ℝ^(2)", "A⊆X∧B⊆X∧X はコンパクト", "A⊆X∧B⊆X∧X は連結", "A⊆X∧B⊆X∧X はハウスドルフ"]).into());
            }
            let text = format!("{}⇒{}", given.join("∧"), dice.fact(mapped));
            let mut page = Page::default();
            if mapped {
                page = Page { letters: vec!["X".into(), "Y".into()], map: Some(("f".into(), Some((0, 1)))), ..Page::default() };
            }
            let f = read_row(&text, &mut page).unwrap_or_else(|| panic!("読めない: {text}"));
            let mut atoms = Vec::new();
            f.atoms(&mut atoms);
            let (Some(place), Some(cases)) = (places(&page, &atoms), f.cases(false)) else { continue };
            let proof = prove::all(&page, &place, &cases, prove::Extra::None);
            let example = worlds::metric(&page, &place, &cases).or_else(|| if matches!(place.rooms[0], Room::Real(_)) { None } else { worlds::finite(&page, &place, &cases) });
            proofs += usize::from(proof.is_some());
            examples += usize::from(example.is_some());
            assert!(proof.is_none() || example.is_none(), "{text}\n  定理: {proof:?}\n  反例: {example:?}");
            // ハウスドルフ空間でだけ正しい定理は、数直線と平面の例と食い違わない
            if let (Some(w), Some(e)) = (prove::all(&page, &place, &cases, prove::Extra::Hausdorff), worlds::metric(&page, &place, &cases)) {
                panic!("{text}\n  ハウスドルフ: {w:?}\n  反例: {e}");
            }
        }
        assert!(proofs > 100 && examples > 700, "真 {proofs}・偽 {examples}");
    }
}
