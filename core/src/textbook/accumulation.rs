//! 集積点・孤立点の言葉と、定理で決まる閉包。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | 「$0$ は $S$ の集積点」・「$2$ は $S$ の孤立点」 | $0\in S'$・$2\in S\land\lnot(2\in S')$（$S'$ は導集合） |
//! | 「$S$ は集積点をもつ」 | $\lnot(S'=\emptyset)$ |
//! | $\overline{\{\sin n\mid n\in\mathbb N\}}$ | $[-1,1]$（番号の係数が $\pi$ の無理数倍。有理数倍なら、1 周期の値を並べた集合） |
//! | $\overline{\{n\alpha-\lfloor n\alpha\rfloor\mid n\in\mathbb N\}}$ | $[0,1]$（$\alpha$ が無理数） |
//! | $\overline{\{m+n\sqrt2\mid m,n\in\mathbb Z\}}$ | $\mathbb R$（2 つの係数の比が無理数） |
//!
//! 無理数かどうかは、係数を $1,\pi,\sqrt2,\sqrt3,\dots$ の有理数倍の和に直して決める（$\pi$ は超越数、平方の因子の無い数の平方根どうしは
//! $\mathbb Q$ の上で 1 次独立）。$e/\pi$ のように、無理数かが知られていない比の集合は読まない

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{rat_of_literal, sign, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};
use std::collections::BTreeMap;

/// 基底の数: 平方の因子の無い正の整数の平方根（1 は有理数）・その π 倍・e
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Base {
    Root(u64),
    /// $\pi\sqrt k$
    Pi(u64),
    E,
}

const ONE: Base = Base::Root(1);
const PI: Base = Base::Pi(1);

/// 有理数を係数とする、基底の数の和
#[derive(Debug, Clone, PartialEq, Default)]
struct Sum(BTreeMap<Base, Rat>);

impl Sum {
    fn rational(r: Rat) -> Sum {
        Sum([(ONE, r)].into_iter().filter(|x| x.1 != Rat::ZERO).collect())
    }

    fn add(&self, o: &Sum, times: &Rat) -> Sum {
        let mut out = self.0.clone();
        for (b, r) in &o.0 {
            let new = out.get(b).cloned().unwrap_or(Rat::ZERO) + r.clone() * times.clone();
            out.insert(*b, new);
        }
        out.retain(|_, r| *r != Rat::ZERO);
        Sum(out)
    }

    fn scaled(&self, by: &Rat) -> Sum {
        Sum::default().add(self, by)
    }

    fn zero(&self) -> bool {
        self.0.is_empty()
    }

    /// 有理数なら、その値
    fn plain(&self) -> Option<Rat> {
        match self.0.len() {
            0 => Some(Rat::ZERO),
            1 => self.0.get(&ONE).cloned(),
            _ => None,
        }
    }

    /// 積。π は代数的な数倍、e は有理数倍だけ
    fn mul(&self, o: &Sum) -> Option<Sum> {
        let mut out = Sum::default();
        for (a, r) in &self.0 {
            for (b, s) in &o.0 {
                let (base, k) = match (a, b) {
                    (Base::Root(1), b) => (*b, 1),
                    (a, Base::Root(1)) => (*a, 1),
                    (Base::Root(a), Base::Root(b)) => root(a.checked_mul(*b)?)?,
                    (Base::Root(a), Base::Pi(b)) | (Base::Pi(a), Base::Root(b)) => match root(a.checked_mul(*b)?)? {
                        (Base::Root(c), k) => (Base::Pi(c), k),
                        _ => return None,
                    },
                    _ => return None,
                };
                out = out.add(&Sum([(base, r.clone() * s.clone())].into_iter().collect()), &Rat::from(k));
            }
        }
        Some(out)
    }

    /// 比 self / o が有理数か。e と π のように、独立かが知られていない組があれば None
    fn proportional(&self, o: &Sum) -> Option<bool> {
        let has = |b: Base| self.0.contains_key(&b) || o.0.contains_key(&b);
        if has(Base::E) && self.0.keys().chain(o.0.keys()).any(|b| !matches!(b, Base::Root(1) | Base::E)) {
            return None;
        }
        let Some((b, r)) = o.0.iter().next() else { return None };
        let k = self.0.get(b).cloned().unwrap_or(Rat::ZERO) / r.clone();
        Some(*self == o.scaled(&k))
    }
}

/// $\sqrt n$ を、平方の因子の無い数の平方根と整数の積に
fn root(n: u64) -> Option<(Base, u64)> {
    if n == 0 || n > 1_000_000 {
        return None;
    }
    let (mut free, mut out, mut d) = (n, 1, 2);
    while d * d <= free {
        while free % (d * d) == 0 {
            free /= d * d;
            out *= d;
        }
        d += 1;
    }
    Some((Base::Root(free), out))
}

/// 文字について 1 次の式: 文字ごとの係数と、定数
#[derive(Clone, Default)]
struct Linear {
    by: BTreeMap<String, Sum>,
    rest: Sum,
}

impl Linear {
    fn constant(s: Sum) -> Linear {
        Linear { by: BTreeMap::new(), rest: s }
    }

    fn add(&self, o: &Linear, times: i32) -> Linear {
        let times = Rat::from(times);
        let mut by = self.by.clone();
        for (v, s) in &o.by {
            let new = by.get(v).cloned().unwrap_or_default().add(s, &times);
            by.insert(v.clone(), new);
        }
        by.retain(|_, s| !s.zero());
        Linear { by, rest: self.rest.add(&o.rest, &times) }
    }

    fn mul(&self, o: &Linear) -> Option<Linear> {
        let (a, b) = if self.by.is_empty() { (self, o) } else { (o, self) };
        a.by.is_empty().then_some(())?;
        let by = b.by.iter().map(|(v, s)| Some((v.clone(), a.rest.mul(s)?))).collect::<Option<BTreeMap<_, _>>>()?;
        Some(Linear { by: by.into_iter().filter(|(_, s)| !s.zero()).collect(), rest: a.rest.mul(&b.rest)? })
    }
}

fn linear(e: &Expr, letters: &[String]) -> Option<Linear> {
    let go = |e: &Expr| linear(e, letters);
    Some(match e {
        Expr::Num(v) => Linear::constant(Sum::rational(rat_of_literal(*v)?)),
        Expr::Const(Constant::Pi) => Linear::constant(Sum([(PI, Rat::ONE)].into_iter().collect())),
        Expr::Const(Constant::E) => Linear::constant(Sum([(Base::E, Rat::ONE)].into_iter().collect())),
        Expr::Var(v) if letters.contains(v) => Linear { by: [(v.clone(), Sum::rational(Rat::ONE))].into_iter().collect(), rest: Sum::default() },
        Expr::Neg(a) => Linear::default().add(&go(a)?, -1),
        Expr::Bin(BinOp::Add, a, b) => go(a)?.add(&go(b)?, 1),
        Expr::Bin(BinOp::Sub, a, b) => go(a)?.add(&go(b)?, -1),
        Expr::Bin(BinOp::Mul, a, b) => go(a)?.mul(&go(b)?)?,
        Expr::Bin(BinOp::Div, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            b.by.is_empty().then_some(())?;
            // 分母は 1 つの項だけ: 1/√k = √k/k
            let (base, r) = b.rest.0.iter().next().filter(|_| b.rest.0.len() == 1)?;
            let turned = match base {
                Base::Root(k) => Sum([(*base, Rat::ONE / (r.clone() * Rat::from(*k)))].into_iter().collect()),
                _ => {
                    // π で割るのは、上も π の倍数のときだけ
                    let strip = |s: &Sum| s.0.iter().map(|(b, x)| (b == base).then(|| x.clone() / r.clone())).collect::<Option<Vec<_>>>().map(|v| Sum::rational(v.into_iter().next().unwrap_or(Rat::ZERO)));
                    let by = a.by.iter().map(|(v, s)| Some((v.clone(), strip(s)?))).collect::<Option<_>>()?;
                    return Some(Linear { by, rest: strip(&a.rest)? });
                }
            };
            a.mul(&Linear::constant(turned))?
        }
        Expr::Call(Func::Sqrt, v) => {
            let [a] = &v[..] else { return None };
            let a = go(a)?;
            let r = a.by.is_empty().then(|| a.rest.plain())??;
            (sign(&r) > 0).then_some(())?;
            let (p, q) = (u64::try_from(r.numerator().clone()).ok()?, u64::try_from(r.denominator().clone()).ok()?);
            let (base, k) = root(p.checked_mul(q)?)?;
            Linear::constant(Sum([(base, Rat::from(k) / Rat::from(q))].into_iter().collect()))
        }
        _ => return None,
    })
}

/// 式 $a\,v+b$ の係数 a を、$r\pi$（2 つ目が真）か有理数 r に。係数がほかの数なら None
pub(super) fn slope(e: &Expr, v: &str) -> Option<(Rat, bool)> {
    // ほかの文字 c の入った sin(a+c) も、v の係数だけを見る
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    let l = linear(e, &names)?;
    let by = l.by.get(v)?;
    match (by.0.len(), by.0.get(&PI), by.plain()) {
        (1, Some(r), _) => Some((r.clone(), true)),
        (_, _, Some(r)) => Some((r, false)),
        _ => None,
    }
}

/// 定理で決まる閉包
struct Orbit {
    closure: String,
    /// 閉包の点が、どれも集積点か（有限集合なら、どれも集積点でない）
    dense: bool,
    why: String,
}

/// 可算集合を動く文字の 1 次式の像 $\{a+b\sqrt2\mid a,b\in\mathbb Q\}$ で、定数でないもの（可算無限集合）か
pub(crate) fn countable_image(point: &str, over: &str) -> bool {
    let Some(letters) = ranges(over) else { return false };
    let names: Vec<String> = letters.iter().map(|l| l.0.clone()).collect();
    crate::parser::parse(point).ok().and_then(|e| linear(&e, &names)).is_some_and(|l| !l.by.is_empty())
}

/// 文字の動く数の集合
#[derive(Debug, Clone, Copy, PartialEq)]
enum Over {
    Naturals,
    Integers,
    Rationals,
}

/// 可算な数の集合を動く文字だけの範囲 `n∈ℕ`・`m,n∈ℤ`・`(m∈ℤ)∧(n∈ℤ)`
fn ranges(text: &str) -> Option<Vec<(String, Over)>> {
    let mut out = Vec::new();
    let mut waiting: Vec<String> = Vec::new();
    for part in split(text, |c| matches!(c, ',' | '∧')) {
        let t = bare(part);
        let (names, over) = match t.split_once('∈') {
            Some((n, o)) => (n.trim(), Some(o.trim())),
            None => (t, None),
        };
        (names.len() == 1 && names.starts_with(|c: char| c.is_ascii_lowercase())).then_some(())?;
        waiting.push(names.to_string());
        if let Some(o) = over {
            let whole = match o {
                "ℤ" => Over::Integers,
                "ℕ" => Over::Naturals,
                "ℚ" => Over::Rationals,
                _ => return None,
            };
            out.extend(waiting.drain(..).map(|n| (n, whole)));
        }
    }
    (waiting.is_empty() && !out.is_empty()).then_some(out)
}

/// 定数を足す・掛ける形 $A+B\cdot g$ の、$A,B$ と g
fn affine(e: &Expr) -> Option<(Rat, Rat, &Expr)> {
    let number = |e: &Expr| linear(e, &[]).and_then(|l| l.rest.plain());
    Some(match e {
        Expr::Neg(a) => {
            let (p, q, g) = affine(a)?;
            (-p, -q, g)
        }
        Expr::Bin(BinOp::Add, a, b) => match (number(a), number(b)) {
            (Some(k), None) => affine(b).map(|(p, q, g)| (p + k, q, g))?,
            (None, Some(k)) => affine(a).map(|(p, q, g)| (p + k, q, g))?,
            _ => return None,
        },
        Expr::Bin(BinOp::Mul, a, b) if number(a).is_some() => {
            let (k, (p, q, g)) = (number(a)?, affine(b)?);
            (p * k.clone(), q * k, g)
        }
        g => (Rat::ZERO, Rat::ONE, g),
    })
}

fn written(r: &Rat) -> String {
    let (p, q) = (r.numerator().to_string(), r.denominator().to_string());
    if q == "1" { p } else { format!("(({p})/({q}))") }
}

fn orbit(inside: &str, sheet: &Sheet) -> Option<Orbit> {
    // {cos n} は、n の範囲を省いた形
    let (point, letters) = match inside.split_once('∣') {
        Some((p, over)) => (p, ranges(over.trim())?),
        None => {
            let names: Vec<String> = crate::generic::Scan::new(inside)?.names().into_iter().collect();
            let [n] = &names[..] else { return None };
            matches!(n.as_str(), "n" | "m" | "k").then_some(())?;
            (inside, vec![(n.clone(), Over::Naturals)])
        }
    };
    let names: Vec<String> = letters.iter().map(|l| l.0.clone()).collect();
    if names.iter().any(|n| sheet.params.contains_key(n)) || crate::generic::Scan::new(point)?.names().iter().any(|n| !names.contains(n)) {
        return None;
    }
    let e = crate::parser::parse(point.trim()).ok()?;
    if letters.iter().any(|l| l.1 == Over::Rationals) {
        let l = linear(&e, &names)?;
        let (r, _) = letters.iter().find(|x| x.1 == Over::Rationals && l.by.contains_key(&x.0))?;
        return Some(Orbit { closure: "ℝ".into(), dense: true, why: format!("{r} が有理数を動くので、0 でない数の有理数倍が数直線に詰まります") });
    }
    match &letters[..] {
        [(a, Over::Integers), (b, Over::Integers)] if a != b => {
            let l = linear(&e, &names)?;
            let (x, y) = (l.by.get(a)?, l.by.get(b)?);
            if let (Some(true), Some(base)) = (x.proportional(y), y.0.keys().next().filter(|b| matches!(b, Base::Root(2..)))) {
                // 比が有理数 p/q なら、1 つの数の整数倍の全部
                let (r, name) = (x.0.get(base)?.clone() / y.0.get(base)?.clone(), if let Base::Root(k) = base { *k } else { return None });
                (y.0.len() == 1 && l.rest.zero()).then_some(())?;
                // x = (p/q)y なら、mx + ny の全体は y/q の整数倍
                let step = y.0.get(base)?.clone() / Rat::from(r.denominator().clone());
                return Some(Orbit { closure: format!("⦃k*{}*sqrt({name})∣k∈ℤ⦄", written(&step)), dense: false, why: format!("{a} と {b} の係数の比は有理数なので、値は {}√{name} の整数倍だけです", if step == Rat::ONE { String::new() } else { written(&step) }) });
            }
            (x.proportional(y) == Some(false)).then(|| Orbit { closure: "ℝ".into(), dense: true, why: format!("{a} と {b} の係数の比は無理数なので、0 でなくいくらでも 0 に近い値があり、その整数倍が数直線に詰まります") })
        }
        [(n, _)] => {
            let (shift, scale, g) = affine(&e)?;
            (scale != Rat::ZERO).then_some(())?;
            // sin(αn+β)・cos(αn+β)
            if let Expr::Call(Func::Sin | Func::Cos, v) = g {
                let [inner] = &v[..] else { return None };
                let l = linear(inner, &names)?;
                let by = l.by.get(n)?;
                if by.proportional(&Sum([(PI, Rat::ONE)].into_iter().collect()))? {
                    // 有理数倍: 値は 1 周期の分だけ
                    let turn = by.0.get(&PI)?.clone() / Rat::from(2);
                    let period = u64::try_from(turn.denominator().clone()).ok().filter(|p| *p <= 24)?;
                    // 角の残りも π の有理数倍のものだけ
                    let rest = if l.rest.zero() { Rat::ZERO } else { l.rest.0.get(&PI).filter(|_| l.rest.0.len() == 1)?.clone() };
                    let (step, name) = (by.0.get(&PI)?.clone(), if matches!(g, Expr::Call(Func::Sin, _)) { "sin" } else { "cos" });
                    let values: Vec<String> = (1..=period).map(|k| format!("({}+{}*{name}({}*pi))", written(&shift), written(&scale), written(&(step.clone() * Rat::from(k) + rest.clone())))).collect();
                    return Some(Orbit { closure: format!("⦃{}⦄", values.join(",")), dense: false, why: format!("{n} の係数は π の有理数倍なので、値は {period} 個ごとに繰り返し、集合は有限集合です") });
                }
                let wide = if sign(&scale) < 0 { -scale } else { scale };
                return Some(Orbit { closure: format!("[{},{}]", written(&(shift.clone() - wide.clone())), written(&(shift + wide))), dense: true, why: format!("{n} の係数は π の有理数倍でないので、角は円周に詰まります（クロネッカーの定理）") });
            }
            // tan(αn+β)
            if let Expr::Call(Func::Tan, v) = g {
                let [inner] = &v[..] else { return None };
                let l = linear(inner, &names)?;
                return (l.by.get(n)?.proportional(&Sum([(PI, Rat::ONE)].into_iter().collect())) == Some(false)).then(|| Orbit { closure: "ℝ".into(), dense: true, why: format!("{n} の係数は π の有理数倍でないので、角は円周に詰まり、tan の値は数直線に詰まります（クロネッカーの定理）") });
            }
            // nα − ⌊nα⌋
            let Expr::Bin(BinOp::Sub, x, f) = &e else { return None };
            let Expr::Call(Func::Floor, v) = &**f else { return None };
            let l = linear(x, &names)?;
            (v.len() == 1 && v[0] == **x && l.rest.zero()).then_some(())?;
            let by = l.by.get(n)?;
            match by.plain() {
                None => (by.proportional(&Sum::rational(Rat::ONE)) == Some(false)).then(|| Orbit { closure: "[0,1]".into(), dense: true, why: format!("{n} の係数は無理数なので、小数部分は [0, 1] に詰まります（クロネッカーの定理）") }),
                Some(r) => {
                    let q = u64::try_from(r.denominator().clone()).ok().filter(|q| *q <= 60)?;
                    let values: Vec<String> = (0..q).map(|k| written(&(Rat::from(k) / Rat::from(q)))).collect();
                    Some(Orbit { closure: format!("⦃{}⦄", values.join(",")), dense: false, why: format!("{n} の係数は有理数なので、小数部分は分母 {q} の分数だけです") })
                }
            }
        }
        _ => None,
    }
}

/// 名前か、そのまま書いた集合の、波括弧の中
fn inner(text: &str, sheet: &Sheet) -> Option<String> {
    let t = bare(text);
    if let Some(i) = braced(t) {
        return Some(i.to_string());
    }
    let name = name_of(t)?;
    let right = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_deref() == Some(name.as_str())).map(|(_, r)| r.trim().to_string()))?;
    Some(braced(bare(&right))?.to_string())
}

/// 閉包の印のうち、定理で決まるものを、その集合に
fn closed(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let mut out = line.to_string();
    let mut whole = false;
    for head in ["@cl(", "conj("] {
        let mut at = 0;
        while let Some(k) = out[at..].find(head).map(|k| k + at) {
            let open = k + head.len() - 1;
            let end = matching(&out[open..])? + open;
            at = end;
            let set = out[open + 1..end].to_string();
            let Some(o) = inner(&set, sheet).and_then(|i| orbit(&i, sheet)) else { continue };
            if !notes.contains(&o.why) {
                notes.push(o.why);
            }
            whole |= o.closure == "ℝ";
            at = k + o.closure.len();
            out.replace_range(k..=end, &o.closure);
        }
    }
    if out == line {
        return None;
    }
    // 左が ℝ だけの等式は、名前を決める行と読まれる
    if let (true, Some((l, r))) = (whole, out.split_once('=')) {
        if !r.contains(['=', '⇒', '⇔']) && (l.trim() == "ℝ" || r.trim() == "ℝ") {
            let other = if l.trim() == "ℝ" { r.trim() } else { l.trim() };
            return Some(format!("ℝ⊆{other}"));
        }
    }
    Some(out)
}

/// 「p は S の集積点」の、点・集合・言葉
fn said(line: &str) -> Option<(String, String, &'static str, bool)> {
    let (point, tail) = line.split_once('は')?;
    let tail = tail.trim();
    let tail = ["である", "です"].iter().find_map(|e| tail.strip_suffix(e)).unwrap_or(tail);
    let (tail, yes) = match ["ではない", "でない"].iter().find_map(|e| tail.strip_suffix(e)) {
        Some(t) => (t, false),
        None => (tail, true),
    };
    for word in ["集積点", "孤立点"] {
        if let Some(set) = tail.trim_end().strip_suffix(word).and_then(|t| t.trim_end().strip_suffix('の')) {
            return Some((point.trim().into(), set.trim().into(), word, yes));
        }
        for (end, yes) in [("をもつ", true), ("を持つ", true), ("がある", true), ("をもたない", false), ("を持たない", false), ("がない", false)] {
            if tail.strip_suffix(end).is_some_and(|t| t.trim() == word) {
                return Some((String::new(), point.trim().into(), word, yes));
            }
        }
    }
    None
}

/// 次元が文字の直積の閉包 $\overline{\mathbb Q^n}=\mathbb R^n$・$\mathbb R^n\subseteq\overline{\mathbb Q^n}$（稠密の文）
fn powers(line: &str, notes: &mut Vec<String>) -> Option<String> {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let (all, rest) = ["n", "m", "d", "k"].iter().find_map(|n| {
        let room = format!("ℝ^({n})");
        let tail = t.strip_prefix(&format!("{room}⊆@cl(")).or_else(|| t.strip_prefix(&format!("{room}=@cl("))).and_then(|r| r.strip_suffix(')')).or_else(|| t.strip_prefix("@cl(").and_then(|r| r.strip_suffix(&format!(")={room}"))))?;
        tail.strip_suffix(&format!("^({n})")).map(|b| (room, b.to_string()))
    })?;
    let truth = match bare(&rest) {
        "ℚ" | "ℝ∖ℚ" => true,
        "ℤ" | "ℕ" => false,
        _ => return None,
    };
    notes.push(if truth { format!("{all} のどの点も、座標ごとに {rest} の数でいくらでも近くに取れます").replace("^(n)", "ⁿ") } else { format!("座標がどれも 1/2 の点から半径 1/2 の中に、{rest} の点だけを座標とする点はありません") });
    Some(answer(Answer { kind: if truth { "成り立つ（真）" } else { "成り立たない（偽）" }.into(), latex: String::new() }))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    // 数の集合の導集合 ℚ′
    if let Some((k, c)) = line.char_indices().find(|(k, c)| "ℚℤℕℝ".contains(*c) && line[k + c.len_utf8()..].starts_with(['\'', 'ʹ', '′'])) {
        let after = &line[k + c.len_utf8()..];
        let after = &after[after.chars().next().map_or(0, char::len_utf8)..];
        let alone = !after.starts_with(['\'', 'ʹ', '′', '(']) && !line[..k].ends_with(|c: char| c.is_alphanumeric());
        if alone {
            notes.push("′ は導集合（集積点全体の集合）と読みました".into());
            return Ok(Some(format!("{}@derived({c}){after}", &line[..k])));
        }
    }
    if let Some(t) = line.contains("@cl(").then(|| powers(line, notes)).flatten() {
        return Ok(Some(t));
    }
    if (line.contains("@cl(") || line.contains("conj(")) && line.contains(['=', '⊂', '⊆', '⊃', '⊇', '∈', '∉', '≠']) && !line.contains(['⇒', '⇔']) {
        return Ok(closed(line, sheet, notes));
    }
    if !line.contains("集積点") && !line.contains("孤立点") || line.contains(['⇒', '⇔', '∧', '∨', '¬']) {
        return Ok(None);
    }
    let Some((point, set, word, yes)) = said(line) else { return Ok(None) };
    // 決まった数の集合だけ（名前なら、集合に決めた行のあるもの）
    let known = |n: &str| sheet.lines.iter().any(|l| l.trim() != line && l.split_once('=').is_some_and(|(h, r)| h.trim() == n && r.contains(['⦃', '[', '(', 'ℚ', 'ℤ', 'ℝ', 'ℕ'])));
    let single = set.len() == 1 && set.starts_with(|c: char| c.is_ascii_alphabetic());
    if set.is_empty() || set.contains('は') || single && !known(&set) || point.contains(',') {
        return Ok(None);
    }
    let turned = |t: String, yes: bool| if yes { t } else { format!("¬({t})") };
    let fixed = inner(&set, sheet).and_then(|i| orbit(&i, sheet));
    if let Some(o) = &fixed {
        notes.push(o.why.clone());
    }
    notes.push(if word == "集積点" { "p が S の集積点なのは、p のどの近くにも、p でない S の点があることです" } else { "p が S の孤立点なのは、p が S の点で、集積点でないことです" }.into());
    let told = |truth: bool| Some(answer(Answer { kind: if truth { "成り立つ（真）" } else { "成り立たない（偽）" }.into(), latex: String::new() }));
    Ok(match (word, point.is_empty(), fixed) {
        ("集積点", true, Some(o)) => told(o.dense == yes),
        ("集積点", true, None) => Some(format!("@derived({set}){}∅", if yes { '⊈' } else { '=' })),
        ("集積点", false, Some(o)) if o.dense => Some(turned(format!("({point})∈{}", o.closure), yes)),
        ("集積点", false, Some(_)) => told(!yes),
        ("集積点", false, None) => Some(turned(format!("({point})∈@derived({set})"), yes)),
        (_, false, None) => Some(turned(format!("(({point})∈{set})∧¬(({point})∈@derived({set}))"), yes)),
        _ => None,
    })
}
