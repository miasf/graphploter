//! 命題の記号を = で結んだ等式 $a\oplus b=(a\lor b)\land\lnot(a\land b)$・$\lnot(a\land b)=\lnot a\lor\lnot b$ と、
//! 数のビットごとの演算 $5\oplus3=6$・$1101\oplus0110=1011$。
//!
//! 文字は 0 か 1（偽か真）として、全部の組を調べる。数だけの行は、どの数も 0 と 1 だけの 2 桁以上なら 2 進法の数、ほかは 10 進法の数と読む。
//! $\land$ だけの等式 $a\land b=b\land a$ は、外積とも読めるので読まない

use super::open_letters::{formula, guarded};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::views::set_of_sets::split;

#[derive(Debug)]
enum Node {
    Letter(char),
    Number(String),
    Not(Box<Node>),
    Two(char, Box<Node>, Box<Node>),
}

struct Reader<'a> {
    rest: &'a [char],
}

impl Reader<'_> {
    fn eat(&mut self, c: char) -> bool {
        let hit = self.rest.first() == Some(&c);
        if hit {
            self.rest = &self.rest[1..];
        }
        hit
    }

    /// $\lor$ の並び
    fn either(&mut self) -> Option<Node> {
        let mut left = self.both()?;
        while self.eat('∨') {
            left = Node::Two('∨', Box::new(left), Box::new(self.both()?));
        }
        Some(left)
    }

    fn both(&mut self) -> Option<Node> {
        let mut left = self.one()?;
        while self.eat('∧') {
            left = Node::Two('∧', Box::new(left), Box::new(self.one()?));
        }
        Some(left)
    }

    fn one(&mut self) -> Option<Node> {
        if self.eat('¬') {
            return Some(Node::Not(Box::new(self.one()?)));
        }
        if self.eat('(') {
            let inside = self.whole()?;
            return self.eat(')').then_some(inside);
        }
        let c = *self.rest.first()?;
        if c.is_ascii_digit() {
            let n = self.rest.iter().take_while(|c| c.is_ascii_digit()).count();
            let text = self.rest[..n].iter().collect();
            self.rest = &self.rest[n..];
            return Some(Node::Number(text));
        }
        (c.is_ascii_alphabetic() && !self.rest.get(1).is_some_and(|c| c.is_alphanumeric() || *c == '_')).then(|| {
            self.rest = &self.rest[1..];
            Node::Letter(c)
        })
    }

    /// 括弧の無い 1 つながりの式。$\oplus$・$\uparrow$・$\downarrow$ は、$\land$・$\lor$ と括弧なしに混ぜたら読まない（結合の強さの決まりが本ごとに違う）
    fn whole(&mut self) -> Option<Node> {
        let before = self.rest;
        let first = self.one()?;
        match self.rest.first() {
            Some(c @ ('⊕' | '⊼' | '⊽')) => {
                let c = *c;
                let mut left = first;
                let mut count = 0;
                while self.eat(c) {
                    left = Node::Two(c, Box::new(left), Box::new(self.one()?));
                    count += 1;
                }
                // $a\uparrow b\uparrow c$ は、括弧の付け方で変わる
                (c == '⊕' || count == 1).then_some(left)
            }
            Some('∧' | '∨') => {
                self.rest = before;
                self.either()
            }
            _ => Some(first),
        }
    }
}

fn parsed(t: &str) -> Option<Node> {
    let chars: Vec<char> = t.chars().filter(|c| !c.is_whitespace()).collect();
    let mut r = Reader { rest: &chars };
    let out = r.whole()?;
    r.rest.is_empty().then_some(out)
}

fn leaves(n: &Node, letters: &mut Vec<char>, numbers: &mut Vec<String>) {
    match n {
        Node::Letter(c) if !letters.contains(c) => letters.push(*c),
        Node::Letter(_) => {}
        Node::Number(t) => numbers.push(t.clone()),
        Node::Not(a) => leaves(a, letters, numbers),
        Node::Two(_, a, b) => {
            leaves(a, letters, numbers);
            leaves(b, letters, numbers);
        }
    }
}

/// ビットごとの値。否定は 1 桁のときだけ
fn value(n: &Node, letter: &dyn Fn(char) -> u128, number: &dyn Fn(&str) -> Option<u128>, single: bool) -> Option<u128> {
    let go = |n: &Node| value(n, letter, number, single);
    let not = |v: u128| single.then_some(v ^ 1);
    Some(match n {
        Node::Letter(c) => letter(*c),
        Node::Number(t) => number(t)?,
        Node::Not(a) => not(go(a)?)?,
        Node::Two(c, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            match c {
                '∧' => a & b,
                '∨' => a | b,
                '⊕' => a ^ b,
                '⊼' => not(a & b)?,
                _ => not(a | b)?,
            }
        }
    })
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let t = line.trim();
    Ok(guarded(told(t, sheet), t, sheet, &|l| formula(told(l, sheet))))
}

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    if !t.contains('=') || !t.contains(['∧', '∨', '⊕', '⊼', '⊽']) {
        return None;
    }
    // ほかの行が決めた演算 $x\oplus y=x+2y$・宣言した演算
    let defined = |l: &str| l.contains("@op(") || l.split_once('=').is_some_and(|(a, b)| {
        let a: Vec<char> = a.chars().filter(|c| !c.is_whitespace()).collect();
        matches!(a.as_slice(), [x, s, y] if x.is_alphabetic() && y.is_alphabetic() && t.contains(*s) && !b.contains(*s))
    });
    if sheet.others.iter().map(|l| l.trim()).any(|l| l != t && defined(l)) {
        return None;
    }
    let sides = split(t, |c| c == '=');
    let [l, r] = sides.as_slice() else { return None };
    let (left, right) = (parsed(l)?, parsed(r)?);
    let (mut a, mut b, mut numbers) = (Vec::new(), Vec::new(), Vec::new());
    leaves(&left, &mut a, &mut numbers);
    leaves(&right, &mut b, &mut numbers);
    let mut letters: Vec<char> = a.iter().chain(&b).copied().collect();
    letters.sort_unstable();
    letters.dedup();
    let done = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    if letters.is_empty() {
        let binary = numbers.iter().all(|n| n.len() >= 2 && n.chars().all(|c| matches!(c, '0' | '1')));
        let single = numbers.iter().all(|n| matches!(n.as_str(), "0" | "1"));
        let number = |t: &str| if binary { u128::from_str_radix(t, 2).ok() } else { t.parse().ok() };
        let (p, q) = (value(&left, &|_| 0, &number, single)?, value(&right, &|_| 0, &number, single)?);
        let shown = |v: u128| if binary { format!("{v:b}") } else { v.to_string() };
        let how = if single { "0 を偽、1 を真と読みました" } else if binary { "2 進法の数の、桁ごとの演算と読みました" } else { "10 進法の数の、2 進法での桁ごとの演算と読みました" };
        return done(if p == q { format!("成り立つ（真）（{how}。値は {}）", shown(p)) } else { format!("成り立たない（偽）（{how}。左辺 {}・右辺 {}）", shown(p), shown(q)) });
    }
    // $\land$ だけは外積とも、$x$・$y$・$z$ だけの式は図の座標とも、大文字の $\oplus$ だけは直和とも読める
    let sure = t.contains(['∨', '¬', '⊼', '⊽']) || !numbers.is_empty() || t.contains('⊕') && letters.iter().all(char::is_ascii_lowercase);
    if !sure || letters.iter().all(|c| matches!(c, 'x' | 'y' | 'z')) || letters.len() > 16 || letters.iter().any(|c| crate::derivatives::taken(sheet, &c.to_string())) || numbers.iter().any(|n| !matches!(n.as_str(), "0" | "1")) {
        return None;
    }
    // $s=a\oplus b$ は、s を決める行か条件
    let alone = |n: &Node, other: &[char]| matches!(n, Node::Letter(c) if !other.contains(c));
    if alone(&left, &b) || alone(&right, &a) || b.is_empty() && matches!(right, Node::Number(_)) && a.len() > 1 && !t.contains('¬') {
        return None;
    }
    let number = |t: &str| t.parse().ok();
    for code in 0..1u32 << letters.len() {
        let bit = |c: char| letters.iter().position(|x| *x == c).map_or(0, |k| u128::from(code >> k & 1));
        let (p, q) = (value(&left, &bit, &number, true)?, value(&right, &bit, &number, true)?);
        if p != q {
            let with = letters.iter().map(|c| format!("{c} = {}", bit(*c))).collect::<Vec<_>>().join("、");
            return done(format!("成り立たない（偽）。反例: {with} のとき、左辺 {p}・右辺 {q}（文字は 0 か 1 と読みました）"));
        }
    }
    done(format!("成り立つ（真）。{} が 0 か 1（偽か真）のどの組でも等しくなります", letters.iter().map(char::to_string).collect::<Vec<_>>().join("、")))
}
