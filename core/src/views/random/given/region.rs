//! 1 次の不等式で区切った範囲の上の「多項式 × e の 1 次式乗」の和 [`Sum`] を、分数のまま積分する [`over`]。
//!
//! 範囲 1 つ [`Zone`] は、0 以上になる 1 次式の並び。変数 1 つについて積分すると
//!
//! 1. 下の端・上の端の候補（その変数を含む 1 次式の根）の組ごとに、「それがいちばんきつい端になる」範囲へ分ける（重ならない）
//! 2. 不定積分に端を入れる。端は残りの変数の 1 次式なので、値はまた「多項式 × e の 1 次式乗」の和
//! 3. 中身の無い範囲を、フーリエ・モツキンの消去で落とす（[`open`]）
//!
//! なので、いくつの変数でも、残した変数の式のままでも、同じ手順で終わりまで分数で出る。
//! 範囲の境目（長さ・面積 0）は、どちらの側に数えてもよい。読めない式（円の中・$1/x$ など）は `None` で、呼ぶ側が数値の積分に任せる

use std::collections::BTreeMap;

use super::super::{add, bin, call, div, mul, num, sub, walk};
use crate::eval::Params;
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 1 次式 $c+\sum a_iv_i$（0 の係数は持たない）
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::views::random) struct Line {
    pub c: Rat,
    pub at: BTreeMap<String, Rat>,
}

/// 変数の累乗の積と、e の肩の 1 次式
type Key = (BTreeMap<String, u32>, Line);

/// $\sum c\,v^k e^{\ell(v)}$
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(in crate::views::random) struct Sum(BTreeMap<Key, Rat>);

/// 範囲（どの 1 次式も 0 以上）と、その上の値
#[derive(Debug, Clone, PartialEq)]
pub(in crate::views::random) struct Zone {
    pub on: Vec<Line>,
    pub value: Sum,
}

/// 積分できないわけ
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Stop {
    /// 有限にならない
    Endless,
    /// この手順では求められない
    Unknown,
}

/// 式を開くときの累乗・項の数・範囲の数の目安（超えたら数値の積分に任せる）
const POWER: f64 = 24.0;
const TERMS: usize = 4_000;
const CELLS: usize = 600;

fn zero() -> Rat {
    Rat::ZERO
}

fn whole(k: i64) -> Rat {
    Rat::from(k)
}

pub(super) fn float(r: &Rat) -> f64 {
    r.to_f64().value()
}

impl Line {
    pub(super) fn number(c: Rat) -> Line {
        Line { c, at: BTreeMap::new() }
    }

    pub(super) fn var(v: &str) -> Line {
        Line { c: zero(), at: BTreeMap::from([(v.to_string(), Rat::ONE)]) }
    }

    fn of(&self, v: &str) -> Rat {
        self.at.get(v).cloned().unwrap_or(zero())
    }

    fn plus(&self, o: &Line, k: &Rat) -> Line {
        let mut out = self.clone();
        out.c = &out.c + &(&o.c * k);
        for (v, a) in &o.at {
            let s = out.of(v) + &(a * k);
            if s.is_zero() { out.at.remove(v) } else { out.at.insert(v.clone(), s) };
        }
        out
    }

    pub(super) fn minus(&self, o: &Line) -> Line {
        self.plus(o, &whole(-1))
    }

    fn times(&self, k: &Rat) -> Line {
        Line::number(zero()).plus(self, k)
    }

    /// 変数を 1 次式に替える
    pub(super) fn put(&self, v: &str, with: &Line) -> Line {
        let a = self.of(v);
        let mut rest = self.clone();
        rest.at.remove(v);
        rest.plus(with, &a)
    }

    /// 値が `value` になるときの、変数 `v`（係数は 0 でない）
    pub(super) fn solved(&self, v: &str, value: &Line) -> Line {
        let a = self.of(v);
        let mut rest = self.clone();
        rest.at.remove(v);
        value.minus(&rest).times(&(Rat::ONE / a))
    }

    /// 正の数を掛けて、初めの係数の大きさを 1 にそろえる（同じ条件を見分ける）
    fn scaled(&self) -> Line {
        match self.at.values().next() {
            Some(a) => self.times(&(Rat::ONE / size(a))),
            None => self.clone(),
        }
    }

    pub(super) fn expr(&self) -> Option<Expr> {
        let mut out: Option<Expr> = None;
        for (v, a) in &self.at {
            out = Some(joined(out, a, Some(Expr::Var(v.clone())))?);
        }
        if out.is_none() || !self.c.is_zero() {
            out = Some(joined(out, &self.c, None)?);
        }
        out
    }
}

pub(super) fn size(r: &Rat) -> Rat {
    if *r < zero() { -r.clone() } else { r.clone() }
}

/// 分数の式（分子・分母が f64 でちょうど書けるときだけ）
pub(super) fn fraction(r: &Rat) -> Option<Expr> {
    let exact = |t: String| t.parse::<f64>().ok().filter(|v| v.abs() <= 9e15);
    let (n, d) = (exact(r.numerator().to_string())?, exact(r.denominator().to_string())?);
    Some(if d == 1.0 { num(n) } else { div(num(n), num(d)) })
}

/// `out + a·e`（引き算と、1 を掛けない形に整える）
fn joined(out: Option<Expr>, a: &Rat, e: Option<Expr>) -> Option<Expr> {
    let minus = *a < zero();
    let s = size(a);
    let t = match e {
        Some(e) if s == Rat::ONE => e,
        Some(e) => mul(fraction(&s)?, e),
        None => fraction(&s)?,
    };
    Some(match (out, minus) {
        (None, false) => t,
        (None, true) => if let Expr::Num(v) = t { num(-v) } else { Expr::Neg(Box::new(t)) },
        (Some(o), false) => add(o, t),
        (Some(o), true) => sub(o, t),
    })
}

impl Sum {
    pub(super) fn number(c: Rat) -> Sum {
        let mut out = Sum::default();
        out.push((BTreeMap::new(), Line::number(zero())), c);
        out
    }

    fn push(&mut self, k: Key, c: Rat) {
        if c.is_zero() {
            return;
        }
        let s = self.0.get(&k).map_or(c.clone(), |o| o + &c);
        if s.is_zero() { self.0.remove(&k) } else { self.0.insert(k, s) };
    }

    fn line(l: &Line) -> Sum {
        let mut out = Sum::number(l.c.clone());
        for (v, a) in &l.at {
            out.push((BTreeMap::from([(v.clone(), 1)]), Line::number(zero())), a.clone());
        }
        out
    }

    pub(super) fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn plus(&self, o: &Sum, k: &Rat) -> Sum {
        let mut out = self.clone();
        o.0.iter().for_each(|(key, c)| out.push(key.clone(), c * k));
        out
    }

    pub(super) fn times(&self, o: &Sum) -> Option<Sum> {
        if self.0.len().saturating_mul(o.0.len()) > TERMS * 16 {
            return None;
        }
        let mut out = Sum::default();
        for ((m, l), a) in &self.0 {
            for ((n, k), b) in &o.0 {
                let mut p = m.clone();
                n.iter().for_each(|(v, e)| *p.entry(v.clone()).or_insert(0) += e);
                out.push((p, l.plus(k, &Rat::ONE)), a * b);
            }
        }
        (out.0.len() <= TERMS).then_some(out)
    }

    fn power(&self, k: u32) -> Option<Sum> {
        (0..k).try_fold(Sum::number(Rat::ONE), |s, _| s.times(self))
    }

    /// 1 次式なら、それ
    fn as_line(&self) -> Option<Line> {
        let mut out = Line::number(zero());
        for ((m, l), a) in &self.0 {
            if *l != Line::number(zero()) {
                return None;
            }
            match m.iter().collect::<Vec<_>>().as_slice() {
                [] => out.c = &out.c + a,
                [(v, 1)] => _ = out.at.insert(v.to_string(), a.clone()),
                _ => return None,
            }
        }
        Some(out)
    }

    /// 変数 `v` の 2 次までの多項式なら、2 次・1 次・0 次の係数
    pub(super) fn square(&self, v: &str) -> Option<(Sum, Sum, Sum)> {
        let mut out = [Sum::default(), Sum::default(), Sum::default()];
        for ((m, l), a) in &self.0 {
            let mut m = m.clone();
            let k = m.remove(v).unwrap_or(0) as usize;
            if k > 2 || l.at.contains_key(v) {
                return None;
            }
            out[k].push((m, l.clone()), a.clone());
        }
        let [c, b, a] = out;
        Some((a, b, c))
    }

    /// 変数を 1 次式に替える
    pub(super) fn put(&self, v: &str, with: &Line) -> Option<Sum> {
        let to = Sum::line(with);
        let mut out = Sum::default();
        for ((m, l), a) in &self.0 {
            let mut m = m.clone();
            let k = m.remove(v).unwrap_or(0);
            let mut one = Sum::default();
            one.push((m, l.put(v, with)), a.clone());
            out = out.plus(&one.times(&to.power(k)?)?, &Rat::ONE);
        }
        Some(out)
    }

    /// 数だけの式の値
    pub(super) fn value(&self) -> Option<f64> {
        self.0.iter().map(|((m, l), a)| (m.is_empty() && l.at.is_empty()).then(|| float(a) * if l.c.is_zero() { 1.0 } else { float(&l.c).exp() })).sum()
    }

    /// 数だけの式で、e の累乗も無ければ、その分数
    pub(in crate::views::random) fn rational(&self) -> Option<Rat> {
        let l = self.as_line()?;
        l.at.is_empty().then_some(l.c)
    }

    /// 項の並び（次数の高い順）
    fn ordered(&self) -> Vec<(&Key, &Rat)> {
        let mut all: Vec<_> = self.0.iter().collect();
        all.sort_by_key(|((m, l), _)| (std::cmp::Reverse(m.values().sum::<u32>()), l.clone()));
        all
    }

    pub(super) fn expr(&self) -> Option<Expr> {
        let mut out: Option<Expr> = None;
        for ((m, l), a) in self.ordered() {
            let mut factors: Vec<Expr> = m.iter().map(|(v, k)| if *k == 1 { Expr::Var(v.clone()) } else { bin(BinOp::Pow, Expr::Var(v.clone()), num(f64::from(*k))) }).collect();
            if *l != Line::number(zero()) {
                factors.push(bin(BinOp::Pow, Expr::Const(Constant::E), l.expr()?));
            }
            out = Some(joined(out, a, factors.into_iter().reduce(mul))?);
        }
        Some(out.unwrap_or(num(0.0)))
    }

    /// 注に出す文（`x + 1/2`）
    pub(super) fn text(&self, name: &dyn Fn(&str) -> String) -> String {
        let up = |k: u32| k.to_string().chars().map(|c| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c.to_digit(10).unwrap_or(0) as usize]).collect::<String>();
        let mut out = String::new();
        for ((m, l), a) in self.ordered() {
            let mut t: String = m.iter().map(|(v, k)| if *k == 1 { name(v) } else { format!("{}{}", name(v), up(*k)) }).collect();
            if *l != Line::number(zero()) {
                t.push_str(&format!("e^({})", Sum::line(l).text(name)));
            }
            append(&mut out, a, &t);
        }
        if out.is_empty() { "0".into() } else { out }
    }

    /// 変数 `v` の不定積分に、端（`None` は、`up` なら ∞・でなければ −∞）を入れたもの
    fn primitive(&self, v: &str, end: Option<&Line>, up: bool) -> Result<Sum, Stop> {
        let mut inside = Sum::default();
        for ((m, l), a) in &self.0 {
            let mut m = m.clone();
            let k = m.remove(v).unwrap_or(0);
            let rate = l.of(v);
            if end.is_none() {
                // 遠くで消えるのは、e の肩が下がる向きだけ
                if rate.is_zero() || (rate < zero()) != up {
                    return Err(Stop::Endless);
                }
                continue;
            }
            let with = |k: u32| {
                let mut n = m.clone();
                if k > 0 {
                    n.insert(v.to_string(), k);
                }
                n
            };
            if rate.is_zero() {
                inside.push((with(k + 1), l.clone()), a / &whole(i64::from(k) + 1));
                continue;
            }
            // ∫vᵏe^{av} = e^{av} Σⱼ (−1)ʲ k!/(k−j)! vᵏ⁻ʲ/aʲ⁺¹
            let mut c = a / &rate;
            for j in 0..=k {
                inside.push((with(k - j), l.clone()), c.clone());
                c = -c * &whole(i64::from(k - j)) / &rate;
            }
        }
        match end {
            Some(e) => inside.put(v, e).ok_or(Stop::Unknown),
            None => Ok(inside),
        }
    }
}

/// 文の式に、係数 `a` の項 `t` を足す
fn append(out: &mut String, a: &Rat, t: &str) {
    let s = size(a);
    let sign = match (*a < zero(), out.is_empty()) {
        (true, true) => "−",
        (true, false) => " − ",
        (false, true) => "",
        (false, false) => " + ",
    };
    out.push_str(sign);
    let one = s == Rat::ONE;
    if t.is_empty() {
        out.push_str(&s.to_string());
    } else if one {
        out.push_str(t);
    } else if s.denominator().to_string() == "1" {
        out.push_str(&format!("{s}{t}"));
    } else {
        out.push_str(&format!("({s}){t}"));
    }
}

/// 1 次式の文
pub(super) fn line_text(l: &Line, name: &dyn Fn(&str) -> String) -> String {
    Sum::line(l).text(name)
}

// ---------------------------------------------------------------------------
// 式を読む
// ---------------------------------------------------------------------------

/// 場合分けの無い式を [`Sum`] に（スライダーは今の値。形が違えば `None`）
pub(in crate::views::random) fn sum(e: &Expr, params: &Params) -> Option<Sum> {
    Some(match e {
        Expr::Num(v) => Sum::number(rat_of_literal(*v)?),
        Expr::Const(Constant::E) => {
            let mut out = Sum::default();
            out.push((BTreeMap::new(), Line::number(Rat::ONE)), Rat::ONE);
            out
        }
        Expr::Var(v) => match params.get(v) {
            Some(c) if c.im == 0.0 => {
                crate::expand::note_params(std::slice::from_ref(v));
                Sum::number(rat_of_literal(c.re)?)
            }
            Some(_) => return None,
            None => Sum::line(&Line::var(v)),
        },
        Expr::Neg(a) => Sum::default().plus(&sum(a, params)?, &whole(-1)),
        Expr::Bin(BinOp::Add, a, b) => sum(a, params)?.plus(&sum(b, params)?, &Rat::ONE),
        Expr::Bin(BinOp::Sub, a, b) => sum(a, params)?.plus(&sum(b, params)?, &whole(-1)),
        Expr::Bin(BinOp::Mul, a, b) => sum(a, params)?.times(&sum(b, params)?)?,
        Expr::Bin(BinOp::Div, a, b) => {
            let below = sum(b, params)?;
            let [((m, l), c)] = below.0.iter().collect::<Vec<_>>()[..] else { return None };
            if !m.is_empty() {
                return None;
            }
            let mut one = Sum::default();
            one.push((BTreeMap::new(), l.times(&whole(-1))), Rat::ONE / c);
            sum(a, params)?.times(&one)?
        }
        Expr::Call(Func::Exp, a) => raised(&a[0], params)?,
        Expr::Bin(BinOp::Pow, a, b) => {
            if matches!(**a, Expr::Const(Constant::E)) {
                return raised(b, params);
            }
            let k = sum(b, params)?.rational().map(|k| float(&k)).filter(|k| k.fract() == 0.0 && k.abs() <= POWER)?;
            let base = sum(a, params)?.power(k.abs() as u32)?;
            if k >= 0.0 {
                base
            } else {
                let c = base.rational().filter(|c| !c.is_zero())?;
                Sum::number(Rat::ONE / c)
            }
        }
        _ => return None,
    })
}

/// 1 次式
pub(super) fn line(e: &Expr, params: &Params) -> Option<Line> {
    sum(e, params)?.as_line()
}

fn raised(e: &Expr, params: &Params) -> Option<Sum> {
    let l = sum(e, params)?.as_line()?;
    let mut out = Sum::default();
    out.push((BTreeMap::new(), l), Rat::ONE);
    Some(out)
}

/// 式を、範囲ごとの値に分ける。場合分け・絶対値・最大・最小は、枝ごとに 1 つの範囲
pub(super) fn cells(e: &Expr, params: &Params) -> Option<Vec<Zone>> {
    let mut out = Vec::new();
    let mut todo: Vec<(Vec<Expr>, Expr)> = vec![(Vec::new(), e.clone())];
    while let Some((on, e)) = todo.pop() {
        if out.len() + todo.len() > CELLS {
            return None;
        }
        // 条件にも場合分けが入る（|x| ≤ 1）
        let place = on.iter().position(|m| branch(m).is_some());
        let node = place.map_or_else(|| branch(&e), |k| branch(&on[k]));
        let Some(node) = node else {
            let on = on.iter().map(|m| sum(m, params)?.as_line()).collect::<Option<Vec<_>>>()?;
            let value = sum(&e, params)?;
            if let Some(on) = tidy(on) {
                if !value.is_zero() {
                    out.push(Zone { on, value });
                }
            }
            continue;
        };
        for (more, value) in branches(&node)? {
            let put = |e: &Expr| e.rewrite(&|n: &Expr| (*n == node).then(|| value.clone()));
            let mut on: Vec<Expr> = on.iter().map(put).collect();
            on.extend(more);
            todo.push((on, put(&e)));
        }
    }
    Some(out)
}

/// いちばん内側の、場合に分ける節
fn branch(e: &Expr) -> Option<Expr> {
    let mut found: Option<Expr> = None;
    walk(e, &mut |n| {
        if let Expr::Call(Func::Piece | Func::Abs | Func::Max | Func::Min, args) = n {
            if found.is_none() {
                found = Some(args.iter().find_map(branch).unwrap_or_else(|| n.clone()));
            }
        }
        found.is_some()
    });
    found
}

/// 節の枝（0 以上になる式の並びと値）。重ならないように、前の場合の外という条件も付ける
pub(super) fn branches(node: &Expr) -> Option<Vec<(Vec<Expr>, Expr)>> {
    let Expr::Call(f, args) = node else { return None };
    let neg = |e: &Expr| Expr::Neg(Box::new(e.clone()));
    Some(match (f, args.as_slice()) {
        (Func::Abs, [a]) => vec![(vec![a.clone()], a.clone()), (vec![neg(a)], neg(a))],
        (Func::Max, [a, b]) => vec![(vec![sub(a.clone(), b.clone())], a.clone()), (vec![sub(b.clone(), a.clone())], b.clone())],
        (Func::Min, [a, b]) => vec![(vec![sub(b.clone(), a.clone())], a.clone()), (vec![sub(a.clone(), b.clone())], b.clone())],
        (Func::Piece, args) => {
            // 今までの場合の外（重ならない範囲の並び）
            let mut outside: Vec<Vec<Expr>> = vec![Vec::new()];
            let mut out = Vec::new();
            let mut at = 0;
            while at + 2 < args.len() {
                let Expr::Num(k) = args[at] else { return None };
                let k = k as usize;
                let margins = args.get(at + 2..at + 2 + k)?;
                let value = args.get(at + 2 + k)?;
                for o in &outside {
                    out.push(([o.as_slice(), margins].concat(), value.clone()));
                }
                outside = outside
                    .iter()
                    .flat_map(|o| (0..k).map(move |j| [o.as_slice(), &margins[..j], &[Expr::Neg(Box::new(margins[j].clone()))]].concat()))
                    .collect();
                if outside.len() > 64 {
                    return None;
                }
                at += 3 + k;
            }
            out
        }
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// 範囲
// ---------------------------------------------------------------------------

/// どの 1 次式も正になる点があるか（フーリエ・モツキンの消去。大きくなりすぎたら、あるとみる）
fn open(lines: &[Line]) -> bool {
    let mut now: Vec<Line> = lines.iter().map(Line::scaled).collect();
    loop {
        now.sort();
        now.dedup();
        if now.iter().any(|l| l.at.is_empty() && l.c <= zero()) {
            return false;
        }
        now.retain(|l| !l.at.is_empty());
        if now.is_empty() || now.len() > 200 {
            return true;
        }
        // 組の数がいちばん少ない変数から
        let mut names: Vec<&String> = now.iter().flat_map(|l| l.at.keys()).collect();
        names.sort();
        names.dedup();
        let cost = |v: &str| now.iter().filter(|l| l.of(v) > zero()).count() * now.iter().filter(|l| l.of(v) < zero()).count();
        let Some(v) = names.iter().min_by_key(|v| cost(v)).map(|v| v.to_string()) else { return true };
        let (mut rest, mut up, mut down) = (Vec::new(), Vec::new(), Vec::new());
        for l in now {
            let a = l.of(&v);
            if a.is_zero() { rest.push(l) } else if a > zero() { up.push(l.times(&(Rat::ONE / a))) } else { down.push(l.times(&(Rat::ONE / size(&a)))) }
        }
        for p in &up {
            rest.extend(down.iter().map(|q| p.plus(q, &Rat::ONE).scaled()));
        }
        now = rest;
    }
}

/// 重なった条件・いつも成り立つ条件を除いた並び。中身の無い範囲なら `None`
fn tidy(lines: Vec<Line>) -> Option<Vec<Line>> {
    if !open(&lines) {
        return None;
    }
    let mut out: Vec<Line> = lines.iter().map(Line::scaled).filter(|l| !l.at.is_empty()).collect();
    out.sort();
    out.dedup();
    let mut k = 0;
    while k < out.len() {
        let mut rest = out.clone();
        let l = rest.remove(k);
        rest.push(l.times(&whole(-1)));
        if open(&rest) { k += 1 } else { _ = out.remove(k) }
    }
    Some(out)
}

/// 積（範囲は共通部分）
pub(super) fn product(a: &[Zone], b: &[Zone]) -> Option<Vec<Zone>> {
    let mut out = Vec::new();
    for p in a {
        for q in b {
            let Some(on) = tidy(p.on.iter().chain(&q.on).cloned().collect()) else { continue };
            let value = p.value.times(&q.value)?;
            if !value.is_zero() {
                out.push(Zone { on, value });
            }
            if out.len() > CELLS {
                return None;
            }
        }
    }
    Some(out)
}

/// 変数を 1 次式に替える
pub(super) fn put(cells: &[Zone], v: &str, with: &Line) -> Option<Vec<Zone>> {
    let mut out = Vec::new();
    for c in cells {
        let Some(on) = tidy(c.on.iter().map(|l| l.put(v, with)).collect()) else { continue };
        out.push(Zone { on, value: c.value.put(v, with)? });
    }
    Some(out)
}

/// 変数 `v` について、実数全体で積分する
pub(super) fn over(cells: &[Zone], v: &str) -> Result<Vec<Zone>, Stop> {
    let mut out: Vec<Zone> = Vec::new();
    for c in cells {
        let (mut free, mut low, mut high) = (Vec::new(), Vec::new(), Vec::new());
        for l in &c.on {
            let a = l.of(v);
            if a.is_zero() {
                free.push(l.clone());
                continue;
            }
            // v の根: −(残り)/a
            let mut end = l.times(&(whole(-1) / &a));
            end.at.remove(v);
            if a > zero() { low.push(end) } else { high.push(end) }
        }
        let pick = |list: &[Line]| if list.is_empty() { vec![None] } else { list.iter().cloned().map(Some).collect::<Vec<_>>() };
        for a in pick(&low) {
            for b in pick(&high) {
                let mut on = free.clone();
                on.extend(a.iter().flat_map(|a| low.iter().filter(move |o| *o != a).map(move |o| a.minus(o))));
                on.extend(b.iter().flat_map(|b| high.iter().filter(move |o| *o != b).map(move |o| o.minus(b))));
                if let (Some(a), Some(b)) = (&a, &b) {
                    on.push(b.minus(a));
                }
                let Some(on) = tidy(on) else { continue };
                let value = c.value.primitive(v, b.as_ref(), true)?.plus(&c.value.primitive(v, a.as_ref(), false)?, &whole(-1));
                match out.iter_mut().find(|o| o.on == on) {
                    Some(o) => o.value = o.value.plus(&value, &Rat::ONE),
                    None => out.push(Zone { on, value }),
                }
                if out.len() > CELLS {
                    return Err(Stop::Unknown);
                }
            }
        }
    }
    out.retain(|c| !c.value.is_zero());
    Ok(out)
}

/// 変数の全部で積分した値
pub(super) fn total(cells: &[Zone], vars: &[String]) -> Result<Sum, Stop> {
    let mut now = cells.to_vec();
    for v in vars {
        now = over(&now, v)?;
    }
    Ok(now.iter().fold(Sum::default(), |s, c| s.plus(&c.value, &Rat::ONE)))
}

/// 残った変数が 1 つだけの和を、重ならない区間ごとの値に（値が 0 の区間は除く。端の `None` は無限）
pub(super) fn intervals(cells: &[Zone], v: &str) -> Option<Vec<(Option<Rat>, Option<Rat>, Sum)>> {
    if cells.iter().flat_map(|c| &c.on).any(|l| l.at.keys().any(|k| k != v)) {
        return None;
    }
    let mut cuts: Vec<Rat> = cells.iter().flat_map(|c| &c.on).filter(|l| !l.at.is_empty()).map(|l| -l.c.clone() / l.of(v)).collect();
    cuts.sort();
    cuts.dedup();
    let ends: Vec<Option<Rat>> = [None].into_iter().chain(cuts.into_iter().map(Some)).chain([None]).collect();
    let mut out: Vec<(Option<Rat>, Option<Rat>, Sum)> = Vec::new();
    for w in ends.windows(2) {
        let inside = match (&w[0], &w[1]) {
            (Some(a), Some(b)) => (a + b) / whole(2),
            (Some(a), None) => a + Rat::ONE,
            (None, Some(b)) => b - Rat::ONE,
            _ => zero(),
        };
        let here = cells.iter().filter(|c| c.on.iter().all(|l| l.put(v, &Line::number(inside.clone())).c > zero())).fold(Sum::default(), |s, c| s.plus(&c.value, &Rat::ONE));
        match out.last_mut() {
            Some(last) if last.2 == here && last.1 == w[0] => last.1 = w[1].clone(),
            _ => out.push((w[0].clone(), w[1].clone(), here)),
        }
    }
    out.retain(|p| !p.2.is_zero());
    Some(out)
}

/// 区間 `(a, b)` の上の密度 `s`（変数 `v`）の乱数の、`n` 乗の密度（変数 `to`）。多項式にならなければ `None`
pub(super) fn powered(s: &Sum, v: &str, (a, b): (Option<&Rat>, Option<&Rat>), n: u32, to: &str) -> Option<Vec<Zone>> {
    // 0 をまたぐ区間は、正と負に分ける
    let zero = Rat::ZERO;
    if a.is_none_or(|a| *a < zero) && b.is_none_or(|b| *b > zero) {
        return Some([powered(s, v, (a, Some(&zero)), n, to)?, powered(s, v, (Some(&zero), b), n, to)?].concat());
    }
    let left = b.is_some_and(|b| *b <= zero);
    let raise = |r: &Rat| (0..n).fold(Rat::ONE, |p, _| p * r);
    let mut value = Sum::default();
    for ((m, l), c) in &s.0 {
        let k = m.get(v).copied().unwrap_or(0);
        if !l.at.is_empty() || (k + 1) % n != 0 {
            return None;
        }
        // c xᵏ → (c/n) t^{(k+1)/n − 1}。x < 0 で n が偶数なら xᵏ = (−1)ᵏ|x|ᵏ
        let turn = if left && n % 2 == 0 && k % 2 == 1 { -c.clone() } else { c.clone() };
        let power = (k + 1) / n - 1;
        let key = (if power == 0 { BTreeMap::new() } else { BTreeMap::from([(to.to_string(), power)]) }, l.clone());
        value.push(key, turn / whole(i64::from(n)));
    }
    let mut ends = [a.map(raise), b.map(raise)];
    if left && n % 2 == 0 {
        ends.reverse();
    }
    let at = Line::var(to);
    let on = [ends[0].clone().map(|a| at.minus(&Line::number(a))), ends[1].clone().map(|b| Line::number(b).minus(&at))].into_iter().flatten().collect();
    Some(vec![Zone { on: tidy(on)?, value }])
}

/// 残った変数の式（範囲の外は 0）
pub(super) fn expr(cells: &[Zone]) -> Option<Expr> {
    let mut names: Vec<&String> = cells.iter().flat_map(|c| c.on.iter().flat_map(|l| l.at.keys())).collect();
    names.sort();
    names.dedup();
    let piece = |on: Vec<Expr>, value: Expr| [vec![num(on.len() as f64), num(0.0)], on, vec![value]].concat();
    if let [v] = names.as_slice() {
        // 重ならない区間に直して、1 つの場合分けに
        let v = v.to_string();
        let mut args = Vec::new();
        for (a, b, value) in intervals(cells, &v)? {
            let at = Line::var(&v);
            let mut on = Vec::new();
            on.extend(a.map(|a| at.minus(&Line::number(a)).expr()));
            on.extend(b.map(|b| Line::number(b).minus(&at).expr()));
            args.extend(piece(on.into_iter().collect::<Option<_>>()?, value.expr()?));
        }
        args.extend([num(0.0), num(0.0), num(0.0)]);
        return Some(if args.len() == 3 { num(0.0) } else { call(Func::Piece, args) });
    }
    let mut out: Option<Expr> = None;
    for c in cells {
        let value = c.value.expr()?;
        let on = c.on.iter().map(Line::expr).collect::<Option<Vec<_>>>()?;
        let t = if on.is_empty() { value } else { call(Func::Piece, [piece(on, value), vec![num(0.0), num(0.0), num(0.0)]].concat()) };
        out = Some(match out {
            Some(o) => add(o, t),
            None => t,
        });
    }
    Some(out.unwrap_or(num(0.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(t: &str) -> Expr {
        crate::expand::expand(&crate::parser::parse(t).unwrap(), &Params::new()).unwrap()
    }

    fn whole_of(t: &str, vars: &[&str]) -> String {
        let vars: Vec<String> = vars.iter().map(|v| v.to_string()).collect();
        total(&cells(&read(t), &Params::new()).unwrap(), &vars).unwrap().text(&|v| v.into())
    }

    /// 手で計算した 2 重・3 重の積分
    #[test]
    fn integrals_stay_fractions() {
        assert_eq!(whole_of("@cases(x+y,0<=x<=1,0<=y<=1;0)", &["x", "y"]), "1");
        // ∫∫_{x+y≤1} (x + y) = 1/3
        assert_eq!(whole_of("@cases(x+y,0<=x<=1,0<=y<=1,x+y<=1;0)", &["y", "x"]), "1/3");
        // 三角形 0 ≤ x ≤ y ≤ 1 の 8xy
        assert_eq!(whole_of("@cases(8x y,0<=x<=y,y<=1;0)", &["x", "y"]), "1");
        // ∫∫ |x − y| = 1/3
        assert_eq!(whole_of("@cases(abs(x-y),0<=x<=1,0<=y<=1;0)", &["x", "y"]), "1/3");
        // ∫₀^∞ ∫ₓ^∞ 2e^{−x−y} dy dx = 1
        assert_eq!(whole_of("@cases(2e^(-x-y),0<=x<=y;0)", &["y", "x"]), "1");
        // 単体の体積 1/6
        assert_eq!(whole_of("@cases(1,0<=x,0<=y,0<=z,x+y+z<=1;0)", &["x", "z", "y"]), "1/6");
    }

    /// 残した変数の式と、発散
    #[test]
    fn letters_stay_letters() {
        let c = cells(&read("@cases(x+y,0<=x<=1,0<=y<=1;0)"), &Params::new()).unwrap();
        let left = intervals(&over(&c, "y").unwrap(), "x").unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].2.text(&|v| v.into()), "x + 1/2");
        assert_eq!((left[0].0.clone(), left[0].1.clone()), (Some(zero()), Some(Rat::ONE)));
        let far = cells(&read("@cases(1,0<=x;0)"), &Params::new()).unwrap();
        assert_eq!(over(&far, "x"), Err(Stop::Endless));
        assert_eq!(cells(&read("@cases(1,x^(2)+y^(2)<=1;0)"), &Params::new()), None);
    }
}
