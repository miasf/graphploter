//! 中身を決めていない集合の文: $A\cup B=B\cup A$・ド・モルガンの法則・$A\subseteq B\Rightarrow A\cap C\subseteq B\cap C$・
//! $x\in A\cup B\iff x\in A\lor x\in B$・$A\cup B=\{x\mid x\in A\lor x\in B\}$・$A\times(B\cup C)=(A\times B)\cup(A\times C)$。
//!
//! 定義の無い大文字は、どの集合でもよい文字（$\forall$）と読む。元 $x$ について決まるのは「どの集合に入るか」だけなので、集合が $k$ 個なら
//! 元は $2^k$ 種類（ベン図の区画）しかない。文の真偽は、空でない区画がどれかだけで決まる（要素の数の式は、区画の大きさにもよる）。
//!
//! - $k\le4$: 空でない区画の選び方 $2^{2^k}$ 通りを全部調べる。真なら証明、偽なら区画の一番少ない反例
//! - $k=5,6$ で量化・直積が無い文: 偽なら、成り立たない包含 1 つにつき元 1 つで反例が作れる。だから、包含の数までの区画だけを調べれば足りる
//! - べき集合 $\mathcal P(A)$ の元（部分集合）は、どの区画に触れるかだけで分ける（$k\le3$ なら $2^{8}$ 種類）
//! - 1 つでも定義のある大文字があれば、ここでは見ない（今までの道）

use super::{Row, Shaped};
use crate::scene::{Label, Layer, Role, Scene};
use fieldnum::complex_zeros::shapes::{self, Grid};

/// 調べる区画の選び方の上限（$k=5,6$ のとき）
const MOST: u64 = 2_000_000;

/// 区画（2 つ組なら区画の組）の集まり
type Bits = [u64; 4];

fn mix(a: Bits, b: Bits, f: impl Fn(u64, u64) -> u64) -> Bits {
    [0, 1, 2, 3].map(|k| f(a[k], b[k]))
}

#[derive(Debug, Clone, PartialEq)]
enum T {
    /// 大文字の名前
    Set(String),
    /// 小文字 1 つの名前
    Point(String),
    Num(f64),
    /// 記号・括弧
    Sign(char),
    /// 補集合の上線 `conj(`・`@cl(`、要素の数 `{count} (`・`abs(`、量化 `@forall(`・`@exists(`。開く括弧まで
    Bar,
    Count,
    All,
    Some,
    /// $\mathcal P$
    Power,
}

#[derive(Debug, Clone)]
enum S {
    Name(usize),
    Empty,
    /// 全体集合
    Room,
    Union(Box<S>, Box<S>),
    Meet(Box<S>, Box<S>),
    Minus(Box<S>, Box<S>),
    Differ(Box<S>, Box<S>),
    Not(Box<S>),
    Times(Box<S>, Box<S>),
    /// べき集合
    Power(Box<S>),
    /// ⦃x ∣ 条件⦄（x の番号）
    Made(usize, Box<F>),
}

#[derive(Debug, Clone)]
enum F {
    Same(S, S),
    Within(S, S),
    In(Vec<usize>, S),
    /// S ∈ 𝒫(A)
    Member(S, S),
    Not(Box<F>),
    And(Box<F>, Box<F>),
    Or(Box<F>, Box<F>),
    Then(Box<F>, Box<F>),
    Both(Box<F>, Box<F>),
    Each(bool, usize, Box<F>),
    /// Σ 係数·|集合| ＋ 定数 と 0 の比べ
    Count(Vec<(f64, S)>, f64, char),
}

/// 読めなかったわけ。`None` は、この機能の行でない
type Read<X> = Result<X, Option<String>>;

fn tokens(text: &str) -> Option<Vec<T>> {
    let c: Vec<char> = text.chars().collect();
    let starts = |k: usize, w: &str| w.chars().enumerate().all(|(j, x)| c.get(k + j) == Some(&x));
    let mut out = Vec::new();
    let mut k = 0;
    'next: while k < c.len() {
        if c[k].is_whitespace() {
            k += 1;
            continue;
        }
        for (word, t) in [("@cl", T::Bar), ("conj", T::Bar), ("{count}", T::Count), ("abs", T::Count), ("@forall", T::All), ("@exists", T::Some)] {
            if starts(k, word) {
                let mut e = k + word.chars().count();
                while c.get(e) == Some(&' ') {
                    e += 1;
                }
                if c.get(e) != Some(&'(') {
                    return None;
                }
                out.push(t);
                k = e + 1;
                continue 'next;
            }
        }
        if starts(k, "{cal_P}") {
            out.push(T::Power);
            k += 7;
            continue;
        }
        // 補集合の印 ^(c)・^c
        for word in ["^(c)", "^c"] {
            if starts(k, word) {
                out.push(T::Sign('ᶜ'));
                k += word.chars().count();
                continue 'next;
            }
        }
        if c[k] == '{' {
            let e = (k..c.len()).find(|&j| c[j] == '}')?;
            let name: String = c[k..=e].iter().collect();
            if !(name.starts_with("{cal_") || name == "{Omega}") {
                return None;
            }
            out.push(T::Set(name));
            k = e + 1;
            continue;
        }
        // P(A) は確率のこともある。べき集合と読むのは、集合の演算・関係でつながるとき
        if starts(k, "P(") && ["∪P(", "∩P(", "⊆P(", "⊂P(", "∈P(", "∖P("].iter().any(|w| (0..c.len()).any(|j| starts(j, w))) {
            out.push(T::Power);
            k += 1;
            continue;
        }
        if c[k].is_ascii_alphabetic() {
            let from = k;
            k += 1;
            if c.get(k) == Some(&'_') {
                let end = if c.get(k + 1) == Some(&'(') { (k..c.len()).find(|&j| c[j] == ')')? } else { k + 1 };
                let inner: String = c[k + 1..=end.min(c.len() - 1)].iter().filter(|x| !matches!(x, '(' | ')')).collect();
                if inner.is_empty() || !inner.chars().all(|x| x.is_ascii_digit()) {
                    return None;
                }
                k = end + 1;
            }
            // AB・sin・f(…) は集合の文でない
            if c.get(k).is_some_and(|x| x.is_ascii_alphanumeric() || matches!(x, '(' | '\'' | '_')) {
                return None;
            }
            let name: String = c[from..k].iter().filter(|x| !matches!(x, '(' | ')')).collect();
            out.push(if c[from].is_ascii_uppercase() { T::Set(name) } else { T::Point(name) });
            continue;
        }
        if c[k].is_ascii_digit() {
            let from = k;
            while c.get(k).is_some_and(char::is_ascii_digit) {
                k += 1;
            }
            out.push(T::Num(c[from..k].iter().collect::<String>().parse().ok()?));
            continue;
        }
        if starts(k, "<=") || starts(k, ">=") {
            out.push(T::Sign(if c[k] == '<' { '≤' } else { '≥' }));
            k += 2;
            continue;
        }
        if !"()∪∩∖△ᶜ∅×∈∉⊆⊂⊈⊄⊇⊃⊉⊊⊋=≠<>≤≥+-∧∨¬⇒⇐⇔⦃⦄∣,".contains(c[k]) {
            return None;
        }
        out.push(T::Sign(c[k]));
        k += 1;
    }
    Some(out)
}

struct Reader<'a> {
    t: Vec<T>,
    at: usize,
    sets: Vec<String>,
    /// 自由な元の文字と、束縛された元の文字（新しいものが後ろ）。番号は通し
    points: Vec<String>,
    scope: Vec<(String, usize)>,
    count: usize,
    /// 全体集合の名前（決めてあれば）
    room: Option<String>,
    /// 補集合・上線・量化・直積・記号を使ったか
    not: bool,
    bar: bool,
    bound: bool,
    pairs: bool,
    power: bool,
    busy: bool,
    /// ∃ が ⇒・⇔ の右まで掛かった
    reach: bool,
    known: &'a dyn Fn(&str) -> bool,
}

/// 全体集合によく使う名前
const ROOMS: [&str; 3] = ["U", "X", "{Omega}"];

impl Reader<'_> {
    fn peek(&self) -> Option<&T> {
        self.t.get(self.at)
    }
    fn sign(&mut self, c: char) -> bool {
        let yes = self.peek() == Some(&T::Sign(c));
        self.at += usize::from(yes);
        yes
    }
    fn want(&mut self, c: char) -> Read<()> {
        if self.sign(c) { Ok(()) } else { Err(None) }
    }
    /// 読めなければ元の所へ戻る
    fn attempt<X>(&mut self, f: impl FnOnce(&mut Self) -> Read<X>) -> Read<X> {
        let (at, sets, points) = (self.at, self.sets.len(), self.points.len());
        let r = f(self);
        if matches!(r, Err(None)) {
            self.at = at;
            self.sets.truncate(sets);
            self.points.truncate(points);
        }
        r
    }

    fn set_name(&mut self, n: &str) -> Read<S> {
        if (self.known)(n) {
            return Err(None);
        }
        if self.room.as_deref() == Some(n) {
            return Ok(S::Room);
        }
        let k = self.sets.iter().position(|s| s == n).unwrap_or_else(|| {
            self.sets.push(n.into());
            self.sets.len() - 1
        });
        Ok(S::Name(k))
    }

    fn point(&mut self, n: &str) -> Read<usize> {
        if let Some(b) = self.scope.iter().rev().find(|b| b.0 == n) {
            return Ok(b.1);
        }
        if (self.known)(n) {
            return Err(None);
        }
        // 自由な元の番号は 1000 から（束縛された元と別に数える）
        let k = self.points.iter().position(|s| s == n).unwrap_or_else(|| {
            self.points.push(n.into());
            self.points.len() - 1
        });
        Ok(1000 + k)
    }

    fn bind(&mut self, n: &str) -> usize {
        self.count += 1;
        self.scope.push((n.into(), self.count - 1));
        self.count - 1
    }

    fn set(&mut self) -> Read<S> {
        let from = self.at;
        let mut out = self.meet()?;
        let mut ops: Vec<char> = Vec::new();
        while let Some(T::Sign(c @ ('∪' | '∖' | '△'))) = self.peek().cloned() {
            self.at += 1;
            let start = self.at;
            let right = self.meet()?;
            // A∖B∩C は (A∖B)∩C とも A∖(B∩C) とも読まれる
            let chained = (start..self.at).fold((0, false), |(d, f), k| match &self.t[k] {
                T::Sign('(' | '⦃') | T::Bar => (d + 1, f),
                T::Sign(')' | '⦄') => (d - 1, f),
                T::Sign('∩') if d == 0 => (d, true),
                _ => (d, f),
            });
            ops.push(c);
            if (c == '∖' && chained.1) || ops.iter().any(|o| *o != c) {
                return Err(Some("集合の演算の順が、読み方によって変わります。かっこで順を書いてください（例: A ∖ (B ∩ C)）".into()));
            }
            let (l, r) = (Box::new(out), Box::new(right));
            out = match c {
                '∪' => S::Union(l, r),
                '∖' => S::Minus(l, r),
                _ => S::Differ(l, r),
            };
        }
        self.busy |= self.at > from + 1;
        Ok(out)
    }

    fn meet(&mut self) -> Read<S> {
        let mut out = self.times()?;
        while self.sign('∩') {
            out = S::Meet(Box::new(out), Box::new(self.times()?));
        }
        Ok(out)
    }

    fn times(&mut self) -> Read<S> {
        let out = self.post()?;
        if !self.sign('×') {
            return Ok(out);
        }
        self.pairs = true;
        let right = self.post()?;
        Ok(S::Times(Box::new(out), Box::new(right)))
    }

    fn post(&mut self) -> Read<S> {
        let mut out = match self.peek().cloned() {
            Some(T::Set(n)) => {
                self.at += 1;
                self.set_name(&n)?
            }
            Some(T::Sign('∅')) => {
                self.at += 1;
                S::Empty
            }
            Some(T::Sign('(')) => {
                self.at += 1;
                let s = self.set()?;
                self.want(')')?;
                s
            }
            Some(T::Power) => {
                self.at += 1;
                self.want('(')?;
                let s = self.set()?;
                self.want(')')?;
                (self.power, self.busy) = (true, true);
                S::Power(Box::new(s))
            }
            Some(T::Bar) => {
                self.at += 1;
                let s = self.set()?;
                self.want(')')?;
                (self.not, self.bar) = (true, true);
                S::Not(Box::new(s))
            }
            Some(T::Sign('⦃')) => {
                self.at += 1;
                let Some(T::Point(n)) = self.peek().cloned() else { return Err(None) };
                self.at += 1;
                let of = if self.sign('∈') { Some(self.set()?) } else { None };
                self.want('∣')?;
                let k = self.bind(&n);
                let body = self.formula();
                self.scope.pop();
                let body = body?;
                self.want('⦄')?;
                self.bound = true;
                S::Made(k, Box::new(match of {
                    Some(s) => F::And(Box::new(F::In(vec![k], s)), Box::new(body)),
                    None => body,
                }))
            }
            _ => return Err(None),
        };
        while self.sign('ᶜ') {
            self.not = true;
            out = S::Not(Box::new(out));
        }
        Ok(out)
    }

    fn formula(&mut self) -> Read<F> {
        let mut out = self.then()?;
        let mut last = out.clone();
        let mut first = true;
        // P ⇔ Q ⇔ R は、隣どうしが同値
        while self.sign('⇔') {
            let next = self.then()?;
            let link = F::Both(Box::new(last), Box::new(next.clone()));
            out = if first { link } else { F::And(Box::new(out), Box::new(link)) };
            (last, first) = (next, false);
        }
        self.busy |= !first;
        Ok(out)
    }

    fn then(&mut self) -> Read<F> {
        let left = self.or()?;
        if self.sign('⇒') {
            self.busy = true;
            return Ok(F::Then(Box::new(left), Box::new(self.then()?)));
        }
        if self.sign('⇐') {
            self.busy = true;
            return Ok(F::Then(Box::new(self.or()?), Box::new(left)));
        }
        Ok(left)
    }

    fn or(&mut self) -> Read<F> {
        let mut out = self.and()?;
        while self.sign('∨') {
            out = F::Or(Box::new(out), Box::new(self.and()?));
        }
        Ok(out)
    }

    fn and(&mut self) -> Read<F> {
        let mut out = self.not()?;
        while self.sign('∧') {
            out = F::And(Box::new(out), Box::new(self.not()?));
        }
        Ok(out)
    }

    fn not(&mut self) -> Read<F> {
        if self.sign('¬') {
            return Ok(F::Not(Box::new(self.not()?)));
        }
        if let Some(all @ (T::All | T::Some)) = self.peek().cloned() {
            self.at += 1;
            let all = all == T::All;
            let Some(T::Point(n)) = self.peek().cloned() else { return Err(None) };
            self.at += 1;
            let of = if self.sign('∈') { Some(self.set()?) } else { None };
            self.want(')')?;
            let k = self.bind(&n);
            let body = self.formula();
            self.scope.pop();
            let body = Box::new(body?);
            (self.bound, self.busy) = (true, true);
            self.reach |= !all && matches!(*body, F::Then(..) | F::Both(..));
            return Ok(F::Each(all, k, match of {
                None => body,
                Some(s) if all => Box::new(F::Then(Box::new(F::In(vec![k], s)), body)),
                Some(s) => Box::new(F::And(Box::new(F::In(vec![k], s)), body)),
            }));
        }
        match self.attempt(Self::sizes) {
            Err(None) => {}
            r => return r,
        }
        match self.attempt(Self::relation) {
            Err(None) => {}
            r => return r,
        }
        self.want('(')?;
        let f = self.formula()?;
        self.want(')')?;
        Ok(f)
    }

    /// |A ∪ B| = |A| + |B| − |A ∩ B|
    fn sizes(&mut self) -> Read<F> {
        let mut terms: Vec<(f64, S)> = Vec::new();
        let mut rest = 0.0;
        let mut rel = None;
        let mut side = 1.0;
        loop {
            let mut sign = side;
            if self.sign('-') {
                sign = -side;
            } else {
                self.sign('+');
            }
            let by = if let Some(T::Num(v)) = self.peek().cloned() {
                self.at += 1;
                Some(v)
            } else {
                None
            };
            if self.peek() == Some(&T::Count) {
                self.at += 1;
                let s = self.set()?;
                self.want(')')?;
                terms.push((sign * by.unwrap_or(1.0), s));
            } else {
                rest += sign * by.ok_or(None)?;
            }
            if matches!(self.peek(), Some(T::Sign('+' | '-'))) {
                continue;
            }
            match (rel, self.peek().cloned()) {
                (None, Some(T::Sign(c @ ('=' | '≠' | '<' | '>' | '≤' | '≥')))) => {
                    self.at += 1;
                    (rel, side) = (Some(c), -1.0);
                }
                _ => break,
            }
        }
        match rel {
            Some(c) if !terms.is_empty() => {
                self.busy = true;
                Ok(if c == '≠' { F::Not(Box::new(F::Count(terms, rest, '='))) } else { F::Count(terms, rest, c) })
            }
            _ => Err(None),
        }
    }

    fn relation(&mut self) -> Read<F> {
        // x ∈ A・(x, y) ∈ A × B
        if let Ok(p) = self.attempt(|r| {
            if let Some(T::Point(n)) = r.peek().cloned() {
                r.at += 1;
                return Ok(vec![r.point(&n)?]);
            }
            r.want('(')?;
            let mut out = Vec::new();
            for end in [',', ')'] {
                let Some(T::Point(n)) = r.peek().cloned() else { return Err(None) };
                r.at += 1;
                out.push(r.point(&n)?);
                r.want(end)?;
            }
            Ok(out)
        }) {
            let yes = self.sign('∈');
            if !yes {
                self.want('∉')?;
            }
            let f = F::In(p, self.set()?);
            return Ok(if yes { f } else { F::Not(Box::new(f)) });
        }
        let mut left = self.set()?;
        for (c, yes) in [('∈', true), ('∉', false)] {
            if self.sign(c) {
                let f = F::Member(left, self.set()?);
                return Ok(if yes { f } else { F::Not(Box::new(f)) });
            }
        }
        let mut out: Option<F> = None;
        while let Some(T::Sign(c)) = self.peek().cloned() {
            if !"=≠⊆⊂⊈⊄⊇⊃⊉⊊⊋".contains(c) {
                break;
            }
            self.at += 1;
            let right = self.set()?;
            let within = |a: &S, b: &S| F::Within(a.clone(), b.clone());
            let no = |f: F| F::Not(Box::new(f));
            let strict = |a: &S, b: &S| F::And(Box::new(F::Within(a.clone(), b.clone())), Box::new(F::Not(Box::new(F::Within(b.clone(), a.clone())))));
            let link = match c {
                '=' => F::Same(left.clone(), right.clone()),
                '≠' => no(F::Same(left.clone(), right.clone())),
                '⊆' | '⊂' => within(&left, &right),
                '⊈' | '⊄' => no(within(&left, &right)),
                '⊇' | '⊃' => within(&right, &left),
                '⊉' => no(within(&right, &left)),
                '⊊' => strict(&left, &right),
                _ => strict(&right, &left),
            };
            out = Some(match out {
                None => link,
                Some(f) => F::And(Box::new(f), Box::new(link)),
            });
            left = right;
        }
        out.ok_or(None)
    }
}

/// 部分集合の集まり（べき集合）の [`width`]
const FAMILY: usize = 9;

/// 組の数（1 か 2。∅ は None、べき集合は [`FAMILY`]）。合わなければ Err
fn width(s: &S) -> Result<Option<usize>, ()> {
    Ok(match s {
        S::Empty => None,
        S::Name(_) | S::Room => Some(1),
        S::Not(a) => width(a)?.or(Some(1)),
        S::Union(a, b) | S::Meet(a, b) | S::Minus(a, b) | S::Differ(a, b) => match (width(a)?, width(b)?) {
            (Some(x), Some(y)) if x != y => return Err(()),
            (x, y) => x.or(y),
        },
        S::Times(a, b) => {
            if [width(a)?, width(b)?].iter().any(|w| w.is_some_and(|w| w != 1)) {
                return Err(());
            }
            Some(2)
        }
        S::Power(a) => {
            if width(a)?.is_some_and(|w| w != 1) {
                return Err(());
            }
            Some(FAMILY)
        }
        S::Made(_, f) => {
            fits(f)?;
            Some(1)
        }
    })
}

fn fits(f: &F) -> Result<(), ()> {
    match f {
        F::Same(a, b) | F::Within(a, b) => match (width(a)?, width(b)?) {
            (Some(x), Some(y)) if x != y => Err(()),
            _ => Ok(()),
        },
        F::In(p, s) => if width(s)?.is_none_or(|w| w == p.len()) { Ok(()) } else { Err(()) },
        F::Member(a, b) => if width(a)?.is_none_or(|w| w == 1) && width(b)? == Some(FAMILY) { Ok(()) } else { Err(()) },
        F::Not(a) | F::Each(_, _, a) => fits(a),
        F::And(a, b) | F::Or(a, b) | F::Then(a, b) | F::Both(a, b) => fits(a).and(fits(b)),
        F::Count(t, ..) => t.iter().try_for_each(|(_, s)| if width(s)?.is_some_and(|w| w != 1) { Err(()) } else { Ok(()) }),
    }
}

/// 1 つの場合: 空でない区画・その大きさ・元のある区画
struct Case<'a> {
    k: usize,
    /// 空でない区画と、区画の組
    live: Bits,
    pairs: Bits,
    size: &'a [f64],
    free: &'a [usize],
    own: Vec<usize>,
    /// 要素の数の式を、この真偽として読む
    force: Option<bool>,
}

impl Case<'_> {
    fn spot(&self, p: usize) -> usize {
        if p >= 1000 { self.free[p - 1000] } else { self.own[p] }
    }

    fn set(&mut self, s: &S) -> Bits {
        match s {
            S::Empty => [0; 4],
            S::Room => self.live,
            S::Name(n) => {
                let bits = (0..1usize << self.k).filter(|r| r >> n & 1 == 1).fold(0u64, |b, r| b | 1 << r);
                [bits & self.live[0], 0, 0, 0]
            }
            S::Union(a, b) => mix(self.set(a), self.set(b), |x, y| x | y),
            S::Meet(a, b) => mix(self.set(a), self.set(b), |x, y| x & y),
            S::Minus(a, b) => mix(self.set(a), self.set(b), |x, y| x & !y),
            S::Differ(a, b) => mix(self.set(a), self.set(b), |x, y| x ^ y),
            S::Not(a) => {
                let room = match width(a) {
                    Ok(Some(2)) => self.pairs,
                    Ok(Some(FAMILY)) => parts(self.live[0]),
                    _ => self.live,
                };
                mix(room, self.set(a), |x, y| x & !y)
            }
            S::Times(a, b) => {
                let (a, b) = (self.set(a), self.set(b));
                product(a, b)
            }
            S::Power(a) => parts(self.set(a)[0]),
            S::Made(p, f) => {
                let mut out = [0; 4];
                let live = self.live[0];
                for r in (0..64).filter(|r| live >> r & 1 == 1) {
                    self.own[*p] = r;
                    if self.holds(f) {
                        out[0] |= 1 << r;
                    }
                }
                out
            }
        }
    }

    fn holds(&mut self, f: &F) -> bool {
        match f {
            F::Same(a, b) => self.set(a) == self.set(b),
            F::Within(a, b) => mix(self.set(a), self.set(b), |x, y| x & !y) == [0; 4],
            F::In(p, s) => {
                let at = if p.len() == 2 { 16 * self.spot(p[0]) + self.spot(p[1]) } else { self.spot(p[0]) };
                self.set(s)[at / 64] >> (at % 64) & 1 == 1
            }
            F::Member(a, b) => {
                let at = self.set(a)[0] as usize;
                self.set(b)[at / 64] >> (at % 64) & 1 == 1
            }
            F::Not(a) => !self.holds(a),
            F::And(a, b) => self.holds(a) && self.holds(b),
            F::Or(a, b) => self.holds(a) || self.holds(b),
            F::Then(a, b) => !self.holds(a) || self.holds(b),
            F::Both(a, b) => self.holds(a) == self.holds(b),
            F::Each(all, p, a) => {
                for r in 0..64 {
                    if self.live[0] >> r & 1 == 1 {
                        self.own[*p] = r;
                        if self.holds(a) != *all {
                            return !*all;
                        }
                    }
                }
                *all
            }
            F::Count(terms, rest, c) => self.force.unwrap_or_else(|| {
                let v = self.total(terms, *rest);
                compare(v, *c)
            }),
        }
    }

    fn total(&mut self, terms: &[(f64, S)], rest: f64) -> f64 {
        let mut v = rest;
        for (by, s) in terms {
            let b = self.set(s)[0];
            v += by * (0..64).filter(|r| b >> r & 1 == 1).map(|r| self.size[r]).sum::<f64>();
        }
        v
    }
}

fn compare(v: f64, c: char) -> bool {
    match c {
        '=' => v == 0.0,
        '<' => v < 0.0,
        '>' => v > 0.0,
        '≤' => v <= 0.0,
        _ => v >= 0.0,
    }
}

/// 区画の集まり a（8 区画まで）に収まる部分集合の種類。番号は、触れる区画のビット
fn parts(a: u64) -> Bits {
    let mut out = [0; 4];
    for m in (0..256usize).filter(|m| *m as u64 & !a == 0) {
        out[m / 64] |= 1 << (m % 64);
    }
    out
}

fn product(a: Bits, b: Bits) -> Bits {
    let mut out = [0; 4];
    for i in (0..16).filter(|i| a[0] >> i & 1 == 1) {
        let at = 16 * i;
        out[at / 64] |= (b[0] & 0xffff) << (at % 64);
    }
    out
}

/// 要素の数の式（量化・内包の中は None）
fn counts(f: &F) -> Option<Vec<&F>> {
    match f {
        F::Count(..) => Some(vec![f]),
        F::Not(a) => counts(a),
        F::Each(_, _, a) => counts(a).filter(Vec::is_empty),
        F::And(a, b) | F::Or(a, b) | F::Then(a, b) | F::Both(a, b) => {
            let mut out = counts(a)?;
            out.extend(counts(b)?);
            Some(out)
        }
        _ => Some(Vec::new()),
    }
}

/// 包含（等号も）の数
fn links(f: &F) -> usize {
    match f {
        F::Not(a) | F::Each(_, _, a) => links(a),
        F::And(a, b) | F::Or(a, b) | F::Then(a, b) | F::Both(a, b) => links(a) + links(b),
        _ => 1,
    }
}

/// 反例
struct Against {
    live: Vec<usize>,
    size: Vec<f64>,
    free: Vec<usize>,
}

enum Found {
    True,
    False(Against),
    /// 調べきれない
    Unknown,
}

/// 区画の大きさ（どれも 1 以上）をどう選んでも、数の式の真偽が `want` のままか。だめなら、そうならない大きさ。None は決められない
fn steady(case: &mut Case, atom: &F, pick: &[usize], want: bool) -> Option<Option<Vec<f64>>> {
    let F::Count(terms, rest, c) = atom else { return Some(None) };
    // 大きさについて 1 次式なので、値は「全部 1 の値」と「1 つ増やしたときの増え方」で決まる
    let mut size = vec![1.0; 64];
    let at = |size: &[f64]| Case { size, own: case.own.clone(), ..*case }.total(terms, *rest);
    let base = at(&size);
    let mut slopes = Vec::new();
    for r in pick {
        size[*r] = 2.0;
        slopes.push(at(&size) - base);
        size[*r] = 1.0;
    }
    if compare(base, *c) != want {
        return Some(Some(size));
    }
    for (r, by) in pick.iter().zip(&slopes) {
        // 値が 0 をまたぐ大きさ
        for v in [2.0, 1.0 + (base / by).abs().ceil(), 2.0 + (base / by).abs().floor()] {
            if *by != 0.0 && compare(base + by * (v - 1.0), *c) != want {
                size[*r] = v;
                return Some(Some(size));
            }
        }
    }
    // ＝ が決して成り立たないことは、増え方の符号がそろうときだけ言える
    let sure = *c != '=' || want || slopes.iter().all(|by| by * base >= 0.0);
    sure.then_some(None)
}

fn decide(f: &F, k: usize, points: usize, bound: usize, small: bool) -> Found {
    if let F::And(a, b) = f {
        return match decide(a, k, points, bound, small) {
            Found::True => decide(b, k, points, bound, small),
            r => r,
        };
    }
    let n = 1usize << k;
    let atom = match counts(f).as_deref() {
        Some([]) => None,
        Some([one]) if k <= 4 => Some(*one),
        _ => return Found::Unknown,
    };
    let most = if k <= 4 { n } else if small { (links(f) + points).min(n) } else { return Found::Unknown };
    let ways = (0..=most).map(|m| (0..m).fold(1u64, |c, j| c.saturating_mul((n - j) as u64) / (j as u64 + 1))).fold(0u64, u64::saturating_add);
    if ways.saturating_mul((most as u64).saturating_pow(points as u32).max(1)) > MOST {
        return Found::Unknown;
    }
    let ones = vec![1.0; 64];
    let mut unsure = false;
    for m in 0..=most {
        let mut pick: Vec<usize> = (0..m).collect();
        loop {
            let live = [pick.iter().fold(0u64, |b, r| b | 1 << r), 0, 0, 0];
            // 自由な元は、空でない区画のどこか
            let mut spots = vec![0usize; points];
            while points == 0 || m > 0 {
                let free: Vec<usize> = spots.iter().map(|s| pick[*s]).collect();
                let mut case = Case { k, live, pairs: if k <= 4 { product(live, live) } else { [0; 4] }, size: &ones, free: &free, own: vec![0; bound], force: None };
                let bad = match atom {
                    None => (!case.holds(f)).then(|| ones.clone()),
                    Some(atom) => {
                        case.force = Some(true);
                        let yes = case.holds(f);
                        case.force = Some(false);
                        let no = case.holds(f);
                        case.force = None;
                        match (yes, no) {
                            (true, true) => None,
                            (false, false) => Some(ones.clone()),
                            _ => steady(&mut case, atom, &pick, yes).unwrap_or_else(|| {
                                unsure = true;
                                None
                            }),
                        }
                    }
                };
                if let Some(size) = bad {
                    return Found::False(Against { live: pick, size, free });
                }
                let Some(j) = (0..points).find(|j| spots[*j] + 1 < m) else { break };
                spots[j] += 1;
                spots[..j].fill(0);
            }
            // 次の選び方
            let Some(j) = (0..m).rev().find(|j| pick[*j] < n - m + j) else { break };
            pick[j] += 1;
            for i in j + 1..m {
                pick[i] = pick[i - 1] + 1;
            }
        }
    }
    if unsure { Found::Unknown } else { Found::True }
}

/// 反例を、番号の集合で
fn example(a: &Against, sets: &[String], points: &[String], room: Option<&str>) -> String {
    let mut own: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut next = 1;
    for r in &a.live {
        let c = a.size[*r] as usize;
        own.push((*r, (next..next + c).collect()));
        next += c;
    }
    let shown = |v: Vec<usize>| match v.len() {
        0 => "∅".to_string(),
        c if c > 8 => format!("{{{}, …, {}}}（{c} 個）", v[..3].iter().map(ToString::to_string).collect::<Vec<_>>().join(", "), v[c - 1]),
        _ => format!("{{{}}}", v.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")),
    };
    let of = |has: &dyn Fn(usize) -> bool| shown(own.iter().filter(|o| has(o.0)).flat_map(|o| o.1.clone()).collect());
    let mut out: Vec<String> = room.map(|u| format!("{u} = {}", of(&|_| true))).into_iter().collect();
    out.extend(sets.iter().enumerate().map(|(k, n)| format!("{} = {}", crate::expand::pretty_name(n), of(&|r| r >> k & 1 == 1))));
    out.extend(points.iter().zip(&a.free).map(|(n, r)| format!("{} = {}", crate::expand::pretty_name(n), own.iter().find(|o| o.0 == *r).map_or(0, |o| o.1[0]))));
    out.join(", ")
}

/// 頭の ∀A∈𝒫(X)・∀A を外す。全体集合の名前も返す
fn quantified(t: &[T]) -> (Vec<T>, Option<String>) {
    let (mut at, mut room) = (0, None);
    while t.get(at) == Some(&T::All) && matches!(t.get(at + 1), Some(T::Set(_))) {
        if t.get(at + 2) == Some(&T::Sign(')')) {
            at += 3;
            continue;
        }
        let (Some(T::Sign('∈')), Some(T::Power), Some(T::Sign('(')), Some(T::Set(x)), Some(T::Sign(')')), Some(T::Sign(')'))) = (t.get(at + 2), t.get(at + 3), t.get(at + 4), t.get(at + 5), t.get(at + 6), t.get(at + 7)) else { break };
        room = Some(x.clone());
        at += 8;
    }
    (t[at..].to_vec(), room)
}

/// `A,B⊆X` の行か: 部分集合の名前と、全体集合の名前
pub(super) fn declared(line: &str) -> Option<(Vec<String>, String)> {
    if !line.contains('⊆') && !line.contains('⊂') {
        return None;
    }
    let t = tokens(line)?;
    let (T::Sign('⊆' | '⊂'), T::Set(room)) = (t.get(t.len().checked_sub(2)?)?, t.last()?) else { return None };
    let names: Vec<String> = t[..t.len() - 2].iter().enumerate().map(|(k, t)| match t {
        T::Set(n) if k % 2 == 0 => Some(Some(n.clone())),
        T::Sign(',') if k % 2 == 1 => Some(None),
        _ => None,
    }).collect::<Option<Vec<_>>>()?.into_iter().flatten().collect();
    (names.len() * 2 == t.len() - 1 && !names.contains(room) && (names.len() > 1 || ROOMS.contains(&room.as_str()))).then(|| (names, room.clone()))
}

/// 名前 `name` か、同じ文字の番号つきの名前（`V_(n+1)`）を決める行か: `A = …`・`E_0 = …, E_(n+1) = …`・`F(x) = …`
pub(crate) fn settles(line: &str, name: &str) -> bool {
    let base = name.split('_').next().filter(|b| !b.is_empty() && !name.starts_with('{')).unwrap_or(name);
    if line.contains(['⇒', '⇔']) {
        return false;
    }
    // R = R⁻¹・A = A ∪ B は、右辺に自分があるので、決める行でない
    if let Some(r) = line.trim().strip_prefix(name).and_then(|r| r.trim_start().strip_prefix('=')).filter(|_| name.len() == 1 && name.starts_with(|c: char| c.is_ascii_uppercase())) {
        let c: Vec<char> = r.chars().collect();
        let word = |x: Option<&char>| x.is_some_and(|x| x.is_ascii_alphanumeric() || *x == '_');
        if r.contains(['∪', '∩', '∘']) || r.contains("^(-1)") {
            if (0..c.len()).any(|k| name.starts_with(c[k]) && !word(c.get(k + 1)) && !(k > 0 && word(c.get(k - 1)))) {
                return false;
            }
        }
    }
    line.match_indices(base).any(|(at, _)| {
        let before = line[..at].trim_end();
        let mut rest = line[at + base.len()..].trim_start();
        if let Some(sub) = rest.strip_prefix('_') {
            rest = match sub.strip_prefix('(') {
                Some(inner) => inner.split_once(')').map_or("", |r| r.1),
                None => sub.trim_start_matches(|c: char| c.is_alphanumeric()),
            }
            .trim_start();
        }
        // f(A) ⊂ f(B)・f(A) = f(B) は、f を決める行でない
        let image = rest.strip_prefix('(').and_then(|r| r.split_once(')')).is_some_and(|(a, r)| {
            a.trim().starts_with(|c: char| c.is_ascii_uppercase()) && (!r.contains('=') || r.contains(&format!("{base}(")))
        });
        !image && (before.is_empty() || before.ends_with([',', ';'])) && rest.starts_with(['=', ':', '≔', '('])
    })
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    if !s.contains(['∪', '∩', '∖', '△', 'ᶜ', '∅', '×', '⊆', '⊂', '⊇', '⊃', '⊊', '⊋', '∈']) && !s.contains("conj") && !s.contains("^(c)") && !s.contains("abs(") {
        return Ok(Shaped::No);
    }
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let known = |n: &str| crate::expand::is_defined(n) || defs.views.get(n).is_some() || lines.iter().any(|l| *l != s && settles(l, n)) || row.params.contains_key(n) || (n.starts_with(|c: char| c.is_ascii_lowercase()) && matches!(n, "e" | "i"));
    if let Some((names, room)) = declared(s) {
        if names.iter().chain([&room]).any(|n| known(n)) {
            return Ok(Shaped::No);
        }
        let list = names.iter().map(|n| crate::expand::pretty_name(n)).collect::<Vec<_>>().join(", ");
        return Ok(Shaped::Scene(Scene::new(format!("{list} は {} の部分集合。この一覧の、中身を決めていない集合の文で使います", crate::expand::pretty_name(&room)))));
    }
    let Some(all) = tokens(s) else { return Ok(Shaped::No) };
    let (t, mut room) = quantified(&all);
    // 数・行列・ベクトルと宣言した文字（letter_kinds.rs）は、集合でない
    if t.iter().any(|t| matches!(t, T::Set(n) if crate::letter_kinds::declared(n).is_some_and(|k| k != crate::letter_kinds::Kind::Set))) {
        return Ok(Shaped::No);
    }
    room = room.or_else(|| lines.iter().copied().filter_map(declared).filter(|d| t.iter().any(|t| matches!(t, T::Set(n) if d.0.contains(n)))).map(|d| d.1).last());
    let complement = t.iter().any(|t| matches!(t, T::Bar | T::Sign('ᶜ')));
    if complement && room.is_none() {
        room = ROOMS.iter().find(|r| t.iter().any(|t| matches!(t, T::Set(n) if n == *r))).map(|r| (*r).to_string());
    }
    if room.as_deref().is_some_and(known) {
        return Ok(Shaped::No);
    }
    let mut r = Reader { t, at: 0, sets: Vec::new(), points: Vec::new(), scope: Vec::new(), count: 0, room: room.clone(), not: false, bar: false, bound: false, pairs: false, power: false, busy: false, reach: false, known: &known };
    let f = match r.formula() {
        Ok(f) if r.at == r.t.len() => f,
        Ok(_) | Err(None) => return Ok(Shaped::No),
        Err(Some(e)) => return if r.t.iter().any(|t| matches!(t, T::Set(n) if known(n))) { Ok(Shaped::No) } else { Err(e) },
    };
    // C = A ∪ B は C の定義、A ⊆ B・x ∈ A だけの行は、A の定義を待つ行
    let defines = matches!((&f, r.t.first(), r.t.get(1)), (F::Same(S::Name(a), b), Some(T::Set(_)), Some(T::Sign('='))) if !uses(b, *a));
    if r.sets.is_empty() || defines || fits(&f).is_err() {
        return Ok(Shaped::No);
    }
    let k = r.sets.len();
    let names = r.sets.iter().map(|n| crate::expand::pretty_name(n)).collect::<Vec<_>>().join(", ");
    let small = !r.bound && !r.pairs && !r.power;
    let mut found = if k > 6 || (r.power && k > 3) { Found::Unknown } else { decide(&f, k, r.points.len(), r.count, small) };
    // ∅ ⊂ A・A ⊂ A のほかの短い関係 A ⊂ B は、A の定義を待つ行か、条件の行
    if !r.busy && !matches!(found, Found::True) {
        return Ok(Shaped::No);
    }
    // 上線を補集合と読むと偽でも、直積の閉包の主張 $\overline{A\times B}=\overline A\times\overline B$ のことがある
    if r.bar && r.pairs && matches!(found, Found::False(_)) {
        let mut out = Scene::new("真か偽か、この方法では決められません".to_string());
        out.note("上線を補集合と読むと成り立ちません。閉包と読む主張（直積の位相）は、調べられません。補集合なら Aᶜ と書いてください");
        return Ok(Shaped::Scene(out));
    }
    // 補集合の記号が無くても、U・Ω は全体集合と読めば成り立つ文 |A∩B| ≥ |A|+|B|−|U|
    let mut whole_room = false;
    if let (Found::False(_), None) = (&found, &room) {
        if let Some(u) = r.sets.iter().position(|n| n == "U" || n == "{Omega}") {
            let inside = (0..k).filter(|j| *j != u).fold(None, |all: Option<F>, j| {
                let one = F::Within(S::Name(j), S::Name(u));
                Some(match all {
                    None => one,
                    Some(a) => F::And(Box::new(a), Box::new(one)),
                })
            });
            if let Some(inside) = inside.filter(|_| k <= 4) {
                let given = F::Then(Box::new(inside), Box::new(f.clone()));
                if matches!(decide(&given, k, r.points.len(), r.count, small), Found::True) {
                    (found, whole_room) = (Found::True, true);
                    room = Some(r.sets[u].clone());
                }
            }
        }
    }
    let barred = if r.bar { "（上線は補集合と読みました）" } else { "" };
    // 個数の引き算は、有限のときだけ意味をもつ
    let finite = if counts(&f).is_some_and(|c| c.is_empty()) { "" } else { "有限" };
    let mut out = Scene::new(match &found {
        Found::True => format!("成り立つ（真）。どの{finite}集合 {names} でも成り立ちます{barred}"),
        Found::False(_) => format!("成り立たない（偽）{barred}"),
        Found::Unknown => "真か偽か、この方法では決められません".to_string(),
    });
    let whole = room.as_deref().map(crate::expand::pretty_name);
    match &found {
        Found::True => out.note(format!("元がどの集合に入るかの {} 通りと、そのどれが空かを、全部の場合で確かめました（証明）", 1usize << k)),
        Found::False(a) => {
            let u = (r.not || room.is_some()).then(|| whole.clone().unwrap_or_else(|| "全体集合".into()));
            out.note(format!("反例: {}", example(a, &r.sets, &r.points, u.as_deref())));
        }
        Found::Unknown => out.note("集合が 6 個までで、量化と直積を使うなら 4 個まで（べき集合は 3 個まで）の文を調べられます（要素の数の式は、1 つの文に 1 つまで）"),
    }
    if whole_room {
        out.note("文の中のほかの集合は、全体集合の部分集合と読みました");
    }
    let room_text = match (&whole, r.not) {
        (Some(u), _) => format!("。全体集合は {u}"),
        (None, true) => "。補集合は、全体集合を 1 つ決めたときのもの".into(),
        _ => String::new(),
    };
    out.note(format!("{names} は、どの集合でもよい文字と読みました{room_text}。決まった集合にするなら、{} = {{…}} の行を足してください", crate::expand::pretty_name(&r.sets[0])));
    if r.bar {
        out.note("上線を閉包と読む主張（位相の話）なら、この判定は当てはまりません");
    }
    if r.reach {
        out.note("∃x は、⇒・⇔ の右まで掛けて読みました。手前だけに掛けるなら (∃x …) ⇒ … とかっこを付けてください");
    }
    if row.draw && !r.pairs && !r.power && k <= 3 {
        venn(row, &f, &r.sets, r.count, r.not || room.is_some(), &mut out);
    }
    Ok(Shaped::Scene(out))
}

fn uses(s: &S, a: usize) -> bool {
    match s {
        S::Name(n) => *n == a,
        S::Empty | S::Room | S::Made(..) => false,
        S::Not(x) | S::Power(x) => uses(x, a),
        S::Union(x, y) | S::Meet(x, y) | S::Minus(x, y) | S::Differ(x, y) | S::Times(x, y) => uses(x, a) || uses(y, a),
    }
}

/// ベン図: 円が集合。等式・包含 1 つの行なら、両辺が表す所を塗り、合わない所を注意の色にする
fn venn(row: &Row, f: &F, sets: &[String], bound: usize, room: bool, out: &mut Scene) {
    let k = sets.len();
    let v = row.view;
    let (cx, cy) = (0.5 * (v[0] + v[1]), 0.5 * (v[2] + v[3]));
    let unit = (v[1] - v[0]).min(v[3] - v[2]).abs() / 13.0;
    let radius = 1.7 * unit;
    let at: Vec<[f64; 2]> = match k {
        1 => vec![[0.0, 0.0]],
        2 => vec![[-1.0, 0.0], [1.0, 0.0]],
        _ => vec![[-1.0, 0.6], [1.0, 0.6], [0.0, -1.1]],
    };
    let at: Vec<[f64; 2]> = at.iter().map(|p| [cx + unit * p[0], cy + unit * p[1]]).collect();
    let half = [3.2 * unit, 3.2 * unit];
    let region = |p: [f64; 2]| (0..k).filter(|j| (p[0] - at[*j][0]).hypot(p[1] - at[*j][1]) <= radius).fold(0usize, |b, j| b | 1 << j);
    let circle = |c: [f64; 2]| (0..=96).map(|j| std::f64::consts::TAU * f64::from(j) / 96.0).map(|a| [c[0] + radius * a.cos(), c[1] + radius * a.sin(), 0.0]).collect::<Vec<_>>();
    if let F::Same(a, b) | F::Within(a, b) = f {
        let live = [(1u64 << (1usize << k)) - 1, 0, 0, 0];
        let mut case = Case { k, live, pairs: [0; 4], size: &[1.0; 64], free: &[], own: vec![0; bound], force: None };
        let (l, r) = (case.set(a)[0], case.set(b)[0]);
        let m = if row.coarse { 65 } else { 129 };
        let g = Grid { from: [cx - half[0], cy - half[1]], to: [cx + half[0], cy + half[1]], across: m, up: m };
        let mut shade = |bits: u64, role: Role, name: &str| {
            let inside = |p: [f64; 2]| (bits >> region(p) & 1 == 1).then_some(0.0);
            let values: Vec<Option<f64>> = (0..m * m).map(|j| inside(g.at(j % m, j / m))).collect();
            let made = shapes::fill(&g, &values, &mut |p, _| inside(p));
            if !made.corners.is_empty() {
                out.fill(Layer::new(role, &made.corners.iter().map(|c| [c.0[0], c.0[1], 0.0]).collect::<Vec<_>>()).named(name));
            }
        };
        if matches!(f, F::Same(..)) {
            shade(l & r, Role::Main, "両辺が表す所");
            shade(l & !r, Role::Warn, "左辺だけの所");
            shade(r & !l, Role::Result, "右辺だけの所");
        } else {
            shade(l & r, Role::Main, "小さい側が表す所");
            shade(l & !r, Role::Warn, "はみ出す所");
        }
    }
    for (c, n) in at.iter().zip(sets) {
        out.line(Layer::new(Role::Aux, &circle(*c)));
        let away = [c[0] - cx, if k == 3 { c[1] - cy } else { unit }];
        let far = away[0].hypot(away[1]).max(1e-300);
        out.labels.push(Label { at: [c[0] + 1.18 * radius * away[0] / far, c[1] + 1.18 * radius * away[1] / far, 0.0], text: crate::expand::pretty_name(n), role: Role::Aux });
    }
    if room {
        let (a, b, c, d) = (cx - half[0], cx + half[0], cy - half[1], cy + half[1]);
        out.line(Layer::new(Role::Faint, &[[a, c, 0.0], [b, c, 0.0], [b, d, 0.0], [a, d, 0.0], [a, c, 0.0]]));
    }
    out.note("円が集合、円の重なりが共通部分（ベン図）");
}
