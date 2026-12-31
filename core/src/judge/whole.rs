//! 商と位数の定義をそのまま書いた文（$x-y\in\mathbb Z\Rightarrow5x-5y\in\mathbb Z$・$\frac{3n}7\in\mathbb Z$・$\exists\lambda\in\mathbb C\setminus\{0\}\ q=\lambda p$）を、整数の計算で決める。
//! ほかの道が「決められない」と答えた文にだけ使う。
//!
//! 1. 整数の文字だけの $E\in\mathbb Z$ を、余りの条件に（[`opened`]）: $\frac{3n}7\in\mathbb Z\iff3n\bmod7=0$。無理数 θ（$\sqrt2$・$\pi$・$e$）が 1 種類なら、
//!    $a\theta+b\in\mathbb Z$（$a$・$b$ は分数）は $a=0$ かつ $b\in\mathbb Z$ と同じ
//! 2. 条件が余りだけの文は、どの文字も法の最小公倍数を周期に持つので、1 周の全部を調べる（[`round`]）
//! 3. ∀ だけの文の反例・∃ だけの文の例を、小さい整数の組から探す（[`small`]）。無かったときは何も言わない
//! 4. 実数の文字の 1 次式どうしの $L_1,\dots,L_k\in\mathbb Z\Rightarrow L\in\mathbb Z$ は、$L$ が $L_j$（と整数の文字と 1）の整数倍の和なら真（[`spanned`]）。
//!    定数の無い式なら、和でないときは偽（分数の係数の $L_j$ の整数倍の和の全体は格子で、格子の双対の双対は元の格子なので、外れる点がある）
//! 5. $\forall x\in\mathbb R$ の反例に $\sqrt2$ を入れる。$\forall x\in\mathbb Q\ \exists n$ は $x=p/q$ と書いて $n=q$ を入れる（[`rational`]）
//! 6. 複素数の文字 1 つの 1 次の等式（[`scalar`]）と、整数の番号の累乗 $c=b^kd$（[`power`]）。係数の実部・虚部が分数のときだけ

use super::residues::{number, Reader, Q};
use super::Answer;
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::exact::term::{re_im, Term};
use crate::functions::Func;
use crate::logic::substitute;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use num_complex::Complex64;
use std::collections::BTreeMap;

/// 1 周・小さい組を調べる数の目安（時間の守り）
const ROUND: i128 = 300_000;
const SMALL: usize = 40_000;

/// 真偽と、例・反例
type Told = (bool, Vec<(String, String)>);

pub(super) fn decide(f: &Formula, params: &Params) -> Option<Answer> {
    if let Formula::Not(g) = f {
        return match decide(g, params)? {
            Answer::Known(t, shown) => Some(Answer::Known(!t, shown)),
            open => Some(open),
        };
    }
    let f = &super::induction::unfolded(f);
    let mut changed = false;
    let g = opened(f, &mut Vec::new(), params, &mut changed);
    if changed {
        if let Some((Answer::Known(t, shown), _)) = super::decide(&g, params) {
            return Some(Answer::Known(t, shown));
        }
    }
    let told = round(&g, params).or_else(|| small(&g, params)).or_else(|| spanned(f, params)).or_else(|| rational(f, params))?;
    Some(Answer::Known(told.0, told.1))
}

// ---------------------------------------------------------------------------
// 1. E ∈ ℤ を余りの条件に
// ---------------------------------------------------------------------------

fn num(v: i128) -> Expr {
    Expr::Num(v as f64)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 整数の値の式 ÷ 正の整数
#[derive(Clone)]
struct Over {
    top: Expr,
    down: i128,
}

/// f64 でそのまま表せる整数だけ
fn fits(v: i128) -> Option<i128> {
    (v.abs() < 1 << 50).then_some(v)
}

fn common(a: i128, b: i128) -> i128 {
    let (mut x, mut y) = (a.abs(), b.abs());
    while y != 0 {
        (x, y) = (y, x % y);
    }
    x.max(1)
}

impl Over {
    fn of(v: Q) -> Option<Over> {
        Some(Over { top: num(fits(v.0)?), down: fits(v.1)? })
    }

    fn plus(self, o: Over, sign: BinOp) -> Option<Over> {
        let down = fits(self.down.checked_mul(o.down / common(self.down, o.down))?)?;
        let up = |p: Over| if p.down == down { p.top } else { bin(BinOp::Mul, num(down / p.down), p.top) };
        Some(Over { top: bin(sign, up(self), up(o)), down })
    }

    fn times(self, o: Over) -> Option<Over> {
        Some(Over { top: bin(BinOp::Mul, self.top, o.top), down: fits(self.down.checked_mul(o.down)?)? })
    }
}

/// 無理数
#[derive(Clone, PartialEq)]
enum Theta {
    Root(i128),
    Named(Constant),
}

/// $b+a\theta$（$a$・$b$ は整数の式 ÷ 整数。`a` が無ければ、無理数の無い式）
#[derive(Clone)]
struct Split {
    plain: Option<Over>,
    times: Option<(Over, Theta)>,
}

struct Whole<'a> {
    /// 整数を動く文字と、自然数か
    letters: &'a [(String, bool)],
    params: &'a Params,
}

impl Whole<'_> {
    fn split(&self, e: &Expr) -> Option<Split> {
        let plain = |o: Over| Split { plain: Some(o), times: None };
        Some(match e {
            Expr::Num(v) => plain(Over::of(number(*v)?)?),
            Expr::Const(c @ (Constant::Pi | Constant::E)) => Split { plain: None, times: Some((Over { top: num(1), down: 1 }, Theta::Named(*c))) },
            Expr::Var(v) if self.letters.iter().any(|l| l.0 == *v) => plain(Over { top: e.clone(), down: 1 }),
            Expr::Var(v) => plain(Over::of(number(self.params.get(v).filter(|c| c.im == 0.0)?.re)?)?),
            Expr::Call(Func::Sqrt, a) => {
                let [Expr::Num(v)] = a.as_slice() else { return None };
                let n = number(*v)?.whole().filter(|n| *n >= 0)?;
                let r = (n as f64).sqrt().round() as i128;
                if r * r == n {
                    plain(Over { top: num(r), down: 1 })
                } else {
                    Split { plain: None, times: Some((Over { top: num(1), down: 1 }, Theta::Root(n))) }
                }
            }
            Expr::Neg(a) => {
                let s = self.split(a)?;
                let minus = |o: Over| Over { top: Expr::Neg(Box::new(o.top)), down: o.down };
                Split { plain: s.plain.map(minus), times: s.times.map(|(o, t)| (minus(o), t)) }
            }
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let (a, b) = (self.split(a)?, self.split(b)?);
                let zero = || Over { top: num(0), down: 1 };
                let theta = match (&a.times, &b.times) {
                    (Some(x), Some(y)) if x.1 != y.1 => return None,
                    (Some(x), _) | (_, Some(x)) => Some(x.1.clone()),
                    _ => None,
                };
                let join = |x: Option<Over>, y: Option<Over>| if x.is_none() && y.is_none() { Some(None) } else { x.unwrap_or_else(zero).plus(y.unwrap_or_else(zero), *op).map(Some) };
                let times = join(a.times.map(|t| t.0), b.times.map(|t| t.0))?;
                Split { plain: join(a.plain, b.plain)?, times: times.zip(theta) }
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.split(a)?, self.split(b)?);
                let (s, o) = match (&a.times, &b.times) {
                    (_, None) => (a, b.plain?),
                    (None, _) => (b, a.plain?),
                    _ => return None,
                };
                Split { plain: s.plain.map(|p| p.times(o.clone())).map_or(Some(None), |p| p.map(Some))?, times: s.times.map(|(p, t)| p.times(o.clone()).map(|p| (p, t))).map_or(Some(None), |p| p.map(Some))? }
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let q = Reader::constant(b, self.params).filter(|_| !self.letters.iter().any(|l| b.uses_var(&l.0)))?;
                let over = Over::of(Q::new(q.1, q.0)?)?;
                let s = self.split(a)?;
                Split { plain: s.plain.map(|p| p.times(over.clone())).map_or(Some(None), |p| p.map(Some))?, times: s.times.map(|(p, t)| p.times(over.clone()).map(|p| (p, t))).map_or(Some(None), |p| p.map(Some))? }
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let base = self.split(a)?;
                let base = base.plain.filter(|p| p.down == 1 && base.times.is_none())?;
                // 0 以上と分かる番号だけ
                let fine = match &**k {
                    Expr::Num(v) => v.fract() == 0.0 && (0.0..=64.0).contains(v),
                    Expr::Var(v) => self.letters.iter().any(|l| l.0 == *v && l.1),
                    _ => false,
                };
                fine.then(|| plain(Over { top: bin(BinOp::Pow, base.top, (**k).clone()), down: 1 }))?
            }
            _ => return None,
        })
    }

    /// E ∈ ℤ と同じ条件
    fn belongs(&self, e: &Expr) -> Option<Formula> {
        let s = self.split(e)?;
        let zero = |e: Expr| Formula::Chain(Chain { pos: vec![0; 2], exprs: vec![e, num(0)], rels: vec![Rel::Eq] });
        let mut all = Vec::new();
        if let Some((a, _)) = s.times {
            all.push(zero(a.top));
        }
        if let Some(b) = s.plain.filter(|b| b.down > 1) {
            all.push(zero(Expr::Call(Func::Mod, vec![b.top, num(b.down)])));
        }
        Some(match all.len() {
            0 => Formula::True,
            1 => all.remove(0),
            _ => Formula::And(all),
        })
    }
}

/// 論理の形をたどって、中の条件を書き直す
fn each(f: &Formula, go: &mut dyn FnMut(&Formula) -> Formula) -> Formula {
    match f {
        Formula::Not(a) => Formula::Not(Box::new(go(a))),
        Formula::And(v) => Formula::And(v.iter().map(go).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(go).collect()),
        Formula::Implies(a, b) => Formula::Implies(Box::new(go(a)), Box::new(go(b))),
        Formula::Iff(a, b) => Formula::Iff(Box::new(go(a)), Box::new(go(b))),
        Formula::Xor(a, b) => Formula::Xor(Box::new(go(a)), Box::new(go(b))),
        f => f.clone(),
    }
}

fn whole_kind(range: Option<&SetE>) -> Option<bool> {
    match range {
        Some(SetE::Numbers('ℕ')) => Some(true),
        Some(SetE::Numbers('ℤ')) => Some(false),
        _ => None,
    }
}

fn opened(f: &Formula, letters: &mut Vec<(String, bool)>, params: &Params, changed: &mut bool) -> Formula {
    match f {
        Formula::Quant { exists, var, range, body } => {
            let outer = letters.clone();
            letters.retain(|l| l.0 != *var);
            if let Some(natural) = whole_kind(range.as_deref()) {
                letters.push((var.clone(), natural));
            }
            let body = opened(body, letters, params, changed);
            *letters = outer;
            Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(body) }
        }
        Formula::In(e, SetE::Numbers('ℤ')) if !matches!(e, Expr::Var(_)) => match (Whole { letters, params }).belongs(e) {
            Some(g) => {
                *changed = true;
                g
            }
            None => f.clone(),
        },
        f => each(f, &mut |g| opened(g, letters, params, changed)),
    }
}

// ---------------------------------------------------------------------------
// 2・3. 整数の文字だけの文
// ---------------------------------------------------------------------------

/// 量化の頭（どれも ℤ か ℕ の全体）と中身
fn heads(f: &Formula) -> Option<(Vec<(bool, String, bool)>, &Formula)> {
    let (mut out, mut at) = (Vec::new(), f);
    while let Formula::Quant { exists, var, range, body } = at {
        out.push((*exists, var.clone(), whole_kind(range.as_deref())?));
        at = body;
    }
    let mut names: Vec<&String> = out.iter().map(|h| &h.1).collect();
    names.sort();
    names.dedup();
    (!out.is_empty() && names.len() == out.len()).then_some((out, at))
}

/// 文字に数を入れた真偽（正確に）
fn holds(f: &Formula, at: &mut Params, names: &[String], values: &[i128]) -> Option<bool> {
    for (n, v) in names.iter().zip(values) {
        at.insert(n.clone(), Complex64::new(*v as f64, 0.0));
    }
    Reader::fixed(at).holds(f, 0)
}

/// 整数の係数の多項式か
fn polynomial(e: &Expr, names: &[String], params: &Params) -> bool {
    let go = |e: &Expr| polynomial(e, names, params);
    match e {
        Expr::Num(v) => v.fract() == 0.0,
        Expr::Var(v) => names.contains(v) || params.get(v).is_some_and(|c| c.im == 0.0 && c.re.fract() == 0.0),
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
        Expr::Bin(BinOp::Pow, a, k) => go(a) && matches!(**k, Expr::Num(k) if k.fract() == 0.0 && (0.0..=64.0).contains(&k)),
        _ => false,
    }
}

fn least(a: i128, b: i128) -> Option<i128> {
    (a / common(a, b)).checked_mul(b).filter(|m| *m <= ROUND)
}

/// 余りと、ルジャンドル・ヤコビの記号（上の数を下の数で割った余りだけで決まる）の、和・差・積・べきの周期
fn cycle(e: &Expr, names: &[String], params: &Params) -> Option<i128> {
    match e {
        e if !names.iter().any(|n| e.uses_var(n)) => Some(1),
        Expr::Call(Func::Mod | Func::LegendreSymbol | Func::JacobiSymbol, a) => {
            let [top, Expr::Num(m)] = a.as_slice() else { return None };
            polynomial(top, names, params).then_some(())?;
            number(*m)?.whole().filter(|m| *m >= 1)
        }
        Expr::Neg(a) => cycle(a, names, params),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => least(cycle(a, names, params)?, cycle(b, names, params)?),
        Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(k) if k.fract() == 0.0 && k >= 0.0) => cycle(a, names, params),
        _ => None,
    }
}

/// 条件が余りだけなら、法の最小公倍数
fn turn(f: &Formula, names: &[String], params: &Params) -> Option<i128> {
    let value = |e: &Expr| cycle(e, names, params);
    match f {
        Formula::True | Formula::False => Some(1),
        Formula::Not(a) => turn(a, names, params),
        Formula::And(v) | Formula::Or(v) => v.iter().try_fold(1, |m, g| least(m, turn(g, names, params)?)),
        Formula::Implies(a, b) | Formula::Iff(a, b) | Formula::Xor(a, b) => least(turn(a, names, params)?, turn(b, names, params)?),
        Formula::Chain(c) => c.exprs.iter().try_fold(1, |m, e| least(m, value(e)?)),
        Formula::Ne(a, b) => least(value(a)?, value(b)?),
        _ => None,
    }
}

fn round(f: &Formula, params: &Params) -> Option<Told> {
    let (heads, body) = heads(f)?;
    let names: Vec<String> = heads.iter().map(|h| h.1.clone()).collect();
    let m = turn(body, &names, params)?;
    m.checked_pow(u32::try_from(heads.len()).ok()?).filter(|n| *n <= ROUND)?;
    let mut at = params.clone();
    let mut values = vec![1; heads.len()];
    fn walk(k: usize, heads: &[(bool, String, bool)], m: i128, values: &mut Vec<i128>, see: &mut dyn FnMut(&[i128]) -> Option<bool>) -> Option<(bool, Vec<i128>)> {
        let Some((exists, ..)) = heads.get(k) else { return Some((see(values)?, values.clone())) };
        for v in 1..=m {
            values[k] = v;
            let got = walk(k + 1, heads, m, values, see)?;
            if got.0 == *exists {
                return Some(got);
            }
        }
        Some((!exists, Vec::new()))
    }
    let (truth, found) = walk(0, &heads, m, &mut values, &mut |v| holds(body, &mut at, &names, v))?;
    // 例・反例は、答えの向きの量化が続く所まで
    let shown = heads.iter().zip(found).take_while(|(h, _)| h.0 == truth).map(|(h, v)| (h.1.clone(), format!("= {v}"))).collect();
    Some((truth, shown))
}

fn small(f: &Formula, params: &Params) -> Option<Told> {
    let (heads, body) = heads(f)?;
    let want = heads[0].0;
    if heads.iter().any(|h| h.0 != want) {
        return None;
    }
    let names: Vec<String> = heads.iter().map(|h| h.1.clone()).collect();
    let mut at = params.clone();
    let value = |natural: bool, k: usize| {
        let k = k as i128;
        if natural { k + 1 } else if k % 2 == 1 { (k + 1) / 2 } else { -k / 2 }
    };
    let mut size = 2usize;
    // 小さい箱から
    while size.checked_pow(names.len() as u32).is_some_and(|n| n <= SMALL) {
        for n in 0..size.pow(names.len() as u32) {
            let mut rest = n;
            let values: Vec<i128> = heads
                .iter()
                .map(|h| {
                    let v = value(h.2, rest % size);
                    rest /= size;
                    v
                })
                .collect();
            // 値の無い組は飛ばす
            if holds(body, &mut at, &names, &values) == Some(want) {
                return Some((want, names.into_iter().zip(values).map(|(n, v)| (n, format!("= {v}"))).collect()));
            }
        }
        size *= 2;
    }
    None
}

// ---------------------------------------------------------------------------
// 4. 実数の文字の 1 次式
// ---------------------------------------------------------------------------

/// 1 次式の係数（最後は定数）。分数だけ
fn linear(e: &Expr, names: &[String], params: &Params) -> Option<Vec<Q>> {
    let n = names.len() + 1;
    let go = |e: &Expr| linear(e, names, params);
    let constant = |v: &[Q]| v[..n - 1].iter().all(|c| c.0 == 0);
    let by = |v: Vec<Q>, q: Q| v.into_iter().map(|c| c.mul(q)).collect::<Option<Vec<_>>>();
    Some(match e {
        Expr::Var(v) if names.contains(v) => names.iter().map(|m| Q(i128::from(m == v), 1)).chain([Q(0, 1)]).collect(),
        Expr::Num(_) | Expr::Var(_) => {
            let mut out = vec![Q(0, 1); n];
            out[n - 1] = Reader::constant(e, params)?;
            out
        }
        Expr::Neg(a) => by(go(a)?, Q(-1, 1))?,
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let b = by(go(b)?, Q(if *op == BinOp::Add { 1 } else { -1 }, 1))?;
            go(a)?.into_iter().zip(b).map(|(x, y)| x.add(y)).collect::<Option<Vec<_>>>()?
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            if constant(&a) { by(b, a[n - 1])? } else if constant(&b) { by(a, b[n - 1])? } else { return None }
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let b = go(b)?;
            constant(&b).then_some(())?;
            by(go(a)?, Q::new(b[n - 1].1, b[n - 1].0)?)?
        }
        _ => return None,
    })
}

/// 「かつ」でつないだ E ∈ ℤ の全部（ほかの条件があれば None）
fn members<'a>(f: &'a Formula, out: &mut Vec<&'a Expr>) -> Option<()> {
    match f {
        Formula::And(v) => v.iter().try_for_each(|g| members(g, out)),
        Formula::In(e, SetE::Numbers('ℤ')) => {
            out.push(e);
            Some(())
        }
        _ => None,
    }
}

/// $\forall x,\dots\ (L_1,\dots,L_k\in\mathbb Z\Rightarrow L\in\mathbb Z)$ を、整数倍の和で書けるかから
fn spanned(f: &Formula, params: &Params) -> Option<Told> {
    let (mut names, mut whole, mut at) = (Vec::new(), Vec::new(), f);
    while let Formula::Quant { exists: false, var, range, body } = at {
        match range.as_deref() {
            Some(SetE::Numbers('ℤ' | 'ℕ')) => whole.push(names.len()),
            None | Some(SetE::Numbers('ℝ' | 'ℚ')) => {}
            _ => return None,
        }
        if names.contains(var) {
            return None;
        }
        names.push(var.clone());
        at = body;
    }
    let (given, wanted) = match at {
        Formula::Implies(a, b) => (Some(&**a), &**b),
        b => (None, b),
    };
    let (mut from, mut to) = (Vec::new(), Vec::new());
    if names.is_empty() || given.is_some_and(|g| members(g, &mut from).is_none()) || members(wanted, &mut to).is_none() {
        return None;
    }
    let read = |v: &[&Expr]| v.iter().map(|e| linear(e, &names, params)).collect::<Option<Vec<_>>>();
    let (mut from, to) = (read(&from)?, read(&to)?);
    let n = names.len();
    let even = from.iter().chain(&to).all(|v| v[n].0 == 0);
    let unit = |k: usize| (0..=n).map(|j| Q(i128::from(j == k), 1)).collect::<Vec<_>>();
    from.extend(whole.iter().map(|k| unit(*k)));
    let given = from.clone();
    from.push(unit(n));
    if combination(from, to.clone())? {
        return Some((true, Vec::new()));
    }
    even.then(|| (false, missing(&names, &given, &to)))
}

/// 前提の 1 次式が全部整数で、結論のどれかが整数でない、分母の小さい点（見つからなければ空）
fn missing(names: &[String], from: &[Vec<Q>], to: &[Vec<Q>]) -> Vec<(String, String)> {
    let value = |v: &[Q], at: &[i128], d: i128| v.iter().zip(at).try_fold(Q(0, 1), |s, (c, x)| s.add(c.mul(Q::new(*x, d)?)?));
    let whole = |v: &[Q], at: &[i128], d: i128| value(v, at, d).map(|q| q.1 == 1);
    for d in 2i128..=60 {
        let Some(all) = usize::try_from(d).ok().and_then(|d| d.checked_pow(names.len() as u32)).filter(|n| *n <= SMALL) else { break };
        for n in 0..all as i128 {
            // 0 は自然数でないので、1 から d まで
            let at: Vec<i128> = (0..names.len() as u32).map(|k| (n / d.pow(k)) % d + 1).collect();
            if from.iter().all(|v| whole(v, &at, d) == Some(true)) && to.iter().any(|v| whole(v, &at, d) == Some(false)) {
                let shown = |x: i128| Q::new(x, d).map_or(String::new(), |q| if q.1 == 1 { q.0.to_string() } else { format!("{}/{}", q.0, q.1) });
                return names.iter().zip(at).map(|(n, x)| (n.clone(), format!("= {}", shown(x)))).collect();
            }
        }
    }
    Vec::new()
}

/// どの `to` も、`from` の整数倍の和か
fn combination(from: Vec<Vec<Q>>, to: Vec<Vec<Q>>) -> Option<bool> {
    let mut down = 1i128;
    for c in from.iter().chain(&to).flatten() {
        down = down.checked_mul(c.1 / common(down, c.1))?;
    }
    let whole = |v: Vec<Q>| v.into_iter().map(|c| c.0.checked_mul(down / c.1)).collect::<Option<Vec<i128>>>();
    let mut rows = from.into_iter().map(whole).collect::<Option<Vec<_>>>()?;
    let mut to = to.into_iter().map(whole).collect::<Option<Vec<_>>>()?;
    let less = |a: &mut Vec<i128>, b: &[i128], q: i128| -> Option<()> {
        a.iter_mut().zip(b).try_for_each(|(x, y)| {
            *x = x.checked_sub(y.checked_mul(q)?)?;
            Some(())
        })
    };
    for k in 0..to.first()?.len() {
        // 互除法で、k 列目が 0 でない行を 1 つに
        loop {
            let Some(p) = (0..rows.len()).filter(|&r| rows[r][k] != 0).min_by_key(|&r| rows[r][k].abs()) else { break };
            let pivot = rows[p].clone();
            let mut done = true;
            for (r, row) in rows.iter_mut().enumerate().filter(|(r, row)| *r != p && row[k] != 0) {
                debug_assert!(r != p);
                less(row, &pivot, row[k].div_euclid(pivot[k]))?;
                done &= row[k] == 0;
            }
            if done {
                rows.swap_remove(p);
                for t in &mut to {
                    if t[k] % pivot[k] == 0 {
                        less(t, &pivot, t[k] / pivot[k])?;
                    }
                }
                break;
            }
        }
        if to.iter().any(|t| t[k] != 0) {
            return Some(false);
        }
    }
    Some(true)
}

// ---------------------------------------------------------------------------
// 5. ∀x ∈ ℝ・∀x ∈ ℚ ∃n
// ---------------------------------------------------------------------------

/// 中に E ∈ ℤ があるか
fn asks(f: &Formula) -> bool {
    match f {
        Formula::In(_, SetE::Numbers('ℤ')) => true,
        Formula::Not(a) | Formula::Quant { body: a, .. } => asks(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(asks),
        Formula::Implies(a, b) | Formula::Iff(a, b) | Formula::Xor(a, b) => asks(a) || asks(b),
        _ => false,
    }
}

/// n と x の多項式の、（n の次数, x の次数）ごとの係数
fn monomials(e: &Expr, n: &str, x: &str, params: &Params) -> Option<BTreeMap<(u32, u32), Q>> {
    let go = |e: &Expr| monomials(e, n, x, params);
    let one = |k: (u32, u32), c: Q| Some(BTreeMap::from([(k, c)]));
    let times = |a: &BTreeMap<(u32, u32), Q>, b: &BTreeMap<(u32, u32), Q>| {
        let mut out: BTreeMap<(u32, u32), Q> = BTreeMap::new();
        for (i, c) in a {
            for (j, d) in b {
                let at = out.entry((i.0 + j.0, i.1 + j.1)).or_insert(Q(0, 1));
                *at = at.add(c.mul(*d)?)?;
            }
        }
        Some(out)
    };
    match e {
        Expr::Var(v) if v == n => one((1, 0), Q(1, 1)),
        Expr::Var(v) if v == x => one((0, 1), Q(1, 1)),
        Expr::Num(_) | Expr::Var(_) => one((0, 0), Reader::constant(e, params)?),
        Expr::Neg(a) => times(&go(a)?, &one((0, 0), Q(-1, 1))?),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let mut out = go(a)?;
            for (k, c) in go(b)? {
                let at = out.entry(k).or_insert(Q(0, 1));
                *at = at.add(c.mul(Q(if *op == BinOp::Add { 1 } else { -1 }, 1))?)?;
            }
            Some(out)
        }
        Expr::Bin(BinOp::Mul, a, b) => times(&go(a)?, &go(b)?),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(n) && !b.uses_var(x) => {
            let q = Reader::constant(b, params)?;
            times(&go(a)?, &one((0, 0), Q::new(q.1, q.0)?)?)
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let k = Reader::constant(k, params)?.whole().filter(|k| (0..=12).contains(k))?;
            let a = go(a)?;
            (0..k).try_fold(one((0, 0), Q(1, 1))?, |p, _| times(&p, &a))
        }
        _ => None,
    }
}

fn rational(f: &Formula, params: &Params) -> Option<Told> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    if !asks(body) {
        return None;
    }
    if matches!(range.as_deref(), None | Some(SetE::Numbers('ℝ'))) {
        let root = Expr::Call(Func::Sqrt, vec![Expr::Num(2.0)]);
        let g = substitute(body, &|n: &str| (n == var).then(|| root.clone()));
        return match super::decide(&g, params)? {
            (Answer::Known(false, _), _) => Some((false, vec![(var.clone(), "= √2".into())])),
            _ => None,
        };
    }
    let (Some(SetE::Numbers('ℚ')), Formula::Quant { exists: true, var: n, range: inner, body }) = (range.as_deref(), &**body) else { return None };
    whole_kind(inner.as_deref())?;
    // x = p/q（q ≥ 1）に、n = Lq（L は係数の分母の公倍数）を入れると、n の次数が 1 以上で x の次数以上の項は整数
    let settled = |m: BTreeMap<(u32, u32), Q>| {
        let l = m.values().try_fold(1i128, |l, c| l.checked_mul(c.1 / common(l, c.1)));
        l.is_some() && m.iter().all(|((i, j), c)| c.0 == 0 || i >= j && (c.1 == 1 || *i >= 1))
    };
    let sure = |g: &Formula| match g {
        Formula::In(e, SetE::Numbers('ℤ')) => monomials(e, n, var, params).is_some_and(settled),
        // q ≥ 1 から出る大小
        Formula::Chain(c) => {
            let at = |e: &Expr| matches!(e, Expr::Var(v) if v == n);
            let small = |e: &Expr, most: f64| matches!(e, Expr::Num(v) if *v <= most);
            match (c.exprs.as_slice(), c.rels.as_slice()) {
                ([a, b], [Rel::Ge]) => at(a) && small(b, 1.0),
                ([a, b], [Rel::Gt]) => at(a) && small(b, 0.0),
                ([a, b], [Rel::Le]) => at(b) && small(a, 1.0),
                ([a, b], [Rel::Lt]) => at(b) && small(a, 0.0),
                _ => false,
            }
        }
        Formula::Ne(a, b) => matches!((a, b), (Expr::Var(v), Expr::Num(z)) | (Expr::Num(z), Expr::Var(v)) if v == n && *z <= 0.0),
        _ => false,
    };
    let mut parts = Vec::new();
    crate::relation::conjuncts(body, &mut parts);
    (!parts.is_empty() && parts.iter().all(sure)).then(|| (true, Vec::new()))
}

// ---------------------------------------------------------------------------
// 6. 複素数
// ---------------------------------------------------------------------------

/// 実部と虚部が分数の複素数
#[derive(Clone, PartialEq)]
struct Gauss(Rat, Rat);

impl Gauss {
    fn read(t: &Term) -> Option<Gauss> {
        let (a, b) = re_im(t)?;
        Some(Gauss(a.as_rat()?.clone(), b.as_rat()?.clone()))
    }

    fn one() -> Gauss {
        Gauss(Rat::from(1), Rat::from(0))
    }

    fn zero(&self) -> bool {
        self.size() == Rat::from(0)
    }

    fn size(&self) -> Rat {
        &self.0 * &self.0 + &self.1 * &self.1
    }

    fn times(&self, o: &Gauss) -> Gauss {
        Gauss(&self.0 * &o.0 - &self.1 * &o.1, &self.0 * &o.1 + &self.1 * &o.0)
    }

    fn less(&self, o: &Gauss) -> Gauss {
        Gauss(&self.0 - &o.0, &self.1 - &o.1)
    }

    /// 0 でない数で割る
    fn over(&self, o: &Gauss) -> Gauss {
        let s = o.size();
        let p = self.times(&Gauss(o.0.clone(), -o.1.clone()));
        Gauss(p.0 / &s, p.1 / s)
    }

    fn shown(&self) -> String {
        let zero = Rat::from(0);
        match (self.0 == zero, self.1 == zero) {
            (_, true) => format!("= {}", self.0),
            (true, _) => format!("= {}i", if self.1 == Rat::from(1) { String::new() } else { self.1.to_string() }),
            _ => format!("= {} + ({})i", self.0, self.1),
        }
    }
}

/// 複素数の文字か、整数の番号の、$\exists$ の等式 1 つの文。ほかの形は None
pub(crate) fn complex(f: &Formula, params: &Params) -> Option<Told> {
    match f {
        Formula::Not(a) => complex(a, params).map(|(t, shown)| (!t, shown)),
        Formula::Quant { exists: true, var, range, body } => {
            let (zero, range) = match range.as_deref()? {
                SetE::Numbers('ℂ') => (true, None),
                SetE::Diff(a, b) if **a == SetE::Numbers('ℂ') && matches!(&**b, SetE::Finite(v) if matches!(v.as_slice(), [Expr::Num(z)] if *z == 0.0)) => (false, None),
                s => (true, Some(whole_kind(Some(s))?)),
            };
            let Formula::Chain(Chain { exprs, rels, .. }) = &**body else { return None };
            let ([a, b], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
            match range {
                None => scalar(var, zero, a, b, params),
                Some(natural) => power(var, natural, a, b, params),
            }
        }
        _ => None,
    }
}

/// 組の成分（組でない式は 1 つ）
fn parts(e: &Expr) -> Option<Vec<Expr>> {
    Some(match e {
        Expr::Tuple(v) => v.clone(),
        Expr::Neg(a) => parts(a)?.into_iter().map(|x| Expr::Neg(Box::new(x))).collect(),
        Expr::Bin(op, a, b) => {
            let (x, y) = (parts(a)?, parts(b)?);
            match (op, x.len(), y.len()) {
                (_, 1, 1) => vec![e.clone()],
                (BinOp::Add | BinOp::Sub, n, m) if n == m => x.into_iter().zip(y).map(|(x, y)| bin(*op, x, y)).collect(),
                (BinOp::Mul, 1, _) => y.into_iter().map(|y| bin(BinOp::Mul, x[0].clone(), y)).collect(),
                (BinOp::Mul | BinOp::Div, _, 1) => x.into_iter().map(|x| bin(*op, x, y[0].clone())).collect(),
                _ => return None,
            }
        }
        // 文字と組の積 t(1,2) が、関数の呼び出しに読まれたもの
        Expr::Apply { name, primes: 0, args } if args.len() > 1 && !crate::expand::is_defined(name) => args.iter().map(|x| bin(BinOp::Mul, Expr::Var(name.clone()), x.clone())).collect(),
        e => vec![e.clone()],
    })
}

/// 式の中の文字の次数が 1 以下か（掛け算・足し算・数での割り算だけ）
fn degree(e: &Expr, var: &str) -> Option<u32> {
    if !e.uses_var(var) {
        return Some(0);
    }
    Some(match e {
        Expr::Var(_) => 1,
        Expr::Neg(a) => degree(a, var)?,
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => degree(a, var)?.max(degree(b, var)?),
        Expr::Bin(BinOp::Mul, a, b) => degree(a, var)? + degree(b, var)?,
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(var) => degree(a, var)?,
        _ => return None,
    })
}

/// $\exists\lambda\ a=b$: 成分ごとに $r+s\lambda=0$ を解いて、同じ λ になるか
fn scalar(var: &str, zero: bool, a: &Expr, b: &Expr, params: &Params) -> Option<Told> {
    let (a, b) = (parts(a)?, parts(b)?);
    if a.len() != b.len() {
        return None;
    }
    let mut found: Option<Gauss> = None;
    let mut never = false;
    for (x, y) in a.into_iter().zip(b) {
        let d = bin(BinOp::Sub, x, y);
        if degree(&d, var)? > 1 {
            return None;
        }
        let at = |v: f64| Gauss::read(&crate::exact::term_of(&d.rewrite(&|e: &Expr| matches!(e, Expr::Var(n) if n == var).then_some(Expr::Num(v))), params)?);
        let r = at(0.0)?;
        let s = at(1.0)?.less(&r);
        if s.zero() {
            never |= !r.zero();
            continue;
        }
        let v = Gauss(-r.0, -r.1).over(&s);
        never |= found.as_ref().is_some_and(|f| *f != v);
        found = Some(v);
    }
    if never || !zero && found.as_ref().is_some_and(Gauss::zero) {
        return Some((false, Vec::new()));
    }
    Some((true, vec![(var.into(), found.unwrap_or_else(Gauss::one).shown())]))
}

/// $\exists k\in\mathbb Z\ c=b^kd$: 絶対値の 2 乗 $\lvert b\rvert^{2k}=\lvert c/d\rvert^2$ から k は 1 つに決まる
fn power(var: &str, natural: bool, a: &Expr, b: &Expr, params: &Params) -> Option<Told> {
    let (c, e) = match (a.uses_var(var), b.uses_var(var)) {
        (false, true) => (a, b),
        (true, false) => (b, a),
        _ => return None,
    };
    // 積の因子の中の、ただ 1 つの累乗
    fn factors<'e>(e: &'e Expr, var: &str, out: &mut Vec<&'e Expr>) -> Option<Expr> {
        if !e.uses_var(var) {
            return Some(e.clone());
        }
        match e {
            Expr::Bin(BinOp::Pow, b, k) if !b.uses_var(var) && matches!(&**k, Expr::Var(v) if v == var) => {
                out.push(b);
                Some(Expr::Num(1.0))
            }
            Expr::Bin(BinOp::Mul, x, y) => Some(bin(BinOp::Mul, factors(x, var, out)?, factors(y, var, out)?)),
            Expr::Bin(BinOp::Div, x, y) if !y.uses_var(var) => Some(bin(BinOp::Div, factors(x, var, out)?, (**y).clone())),
            Expr::Neg(x) => Some(Expr::Neg(Box::new(factors(x, var, out)?))),
            _ => None,
        }
    }
    let mut bases = Vec::new();
    let d = factors(e, var, &mut bases)?;
    let [base] = bases.as_slice() else { return None };
    let read = |e: &Expr| Gauss::read(&crate::exact::term_of(e, params)?);
    let (c, d, base) = (read(c)?, read(&d)?, read(base)?);
    if d.zero() || base.zero() {
        return None;
    }
    if c.zero() {
        return Some((false, Vec::new()));
    }
    let ratio = c.over(&d);
    let (size, want) = (base.size(), ratio.size());
    let one = Rat::from(1);
    let raised = |k: i64| {
        let step = if k < 0 { Gauss::one().over(&base) } else { base.clone() };
        let (mut p, mut out, mut n) = (step, Gauss::one(), k.unsigned_abs());
        while n > 0 {
            if n & 1 == 1 {
                out = out.times(&p);
            }
            p = p.times(&p);
            n >>= 1;
        }
        out
    };
    let told = |k: Option<i64>| Some(k.map_or((false, Vec::new()), |k| (true, vec![(var.to_string(), format!("= {k}"))])));
    if size == one {
        // 分数の成分で、何乗かで 1 に戻るのは ±1・±i だけ
        let turns = base.0 == Rat::from(0) || base.1 == Rat::from(0);
        return if want != one { told(None) } else if turns { told((1..=4).find(|k| raised(*k) == ratio)) } else { None };
    }
    let k = want.to_f64().value().ln() / size.to_f64().value().ln();
    if !k.is_finite() || k.abs() > 2000.0 {
        return None;
    }
    let near = k.round() as i64;
    told((near - 1..=near + 1).filter(|k| !natural || *k >= 1).find(|k| raised(*k) == ratio))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Formula {
        crate::parser::parse_formula(text, &[]).unwrap_or_else(|e| panic!("{text}: {}", e.message))
    }

    #[test]
    fn whole_numbers() {
        for (text, want) in [
            ("@exists(k∈ℕ) 2^(k)*((1)/(3))∈ℤ", Some(false)),
            ("@exists(k∈ℕ) 6^(k)*((5)/(12))∈ℤ", Some(true)),
            ("@forall(m∈ℕ) @forall(n∈ℕ) ((3m)/(7))-((3n)/(7))∈ℤ⇒m=n", Some(false)),
            ("@forall(m∈ℤ) @forall(n∈ℤ) mod(m-n,7)=0⇔((3m)/(7))-((3n)/(7))∈ℤ", Some(true)),
            ("@forall(m∈ℤ) @forall(n∈ℤ) mod(m-n,7)=0⇔((3m)/(14))-((3n)/(14))∈ℤ", Some(false)),
            ("@forall(x) @forall(y) x-y∈ℤ⇒5x-5y∈ℤ", Some(true)),
            // 2(x+y) − (x−y) は、x+y と x−y の整数倍の和。x は、そうでない
            ("@forall(x) @forall(y) (x+y∈ℤ∧x-y∈ℤ)⇒x+3y∈ℤ", Some(true)),
            ("@forall(x) @forall(y) (x+y∈ℤ∧x-y∈ℤ)⇒2x∈ℤ", Some(true)),
            ("@forall(x) @forall(y) (x+y∈ℤ∧x-y∈ℤ)⇒x∈ℤ", Some(false)),
            ("@forall(u) @forall(v) 3u-3v∈ℤ⇒u-v∈ℤ", Some(false)),
            ("@forall(x) x+((1)/(2))∈ℤ⇒2x∈ℤ", Some(true)),
            // 定数のある式は、整数倍の和で書けないだけでは決めない
            ("@forall(x) x+((1)/(2))∈ℤ⇒((x)/(2))-((1)/(4))∈ℤ", None),
            ("@forall(x∈ℚ) @exists(n∈ℕ) n>=1∧nx∈ℤ", Some(true)),
            ("@forall(x∈ℚ) @exists(n∈ℕ) ((nx)/(2))∈ℤ", Some(true)),
            // n·x² は、分母が n でなく n² で割れることが要る
            ("@forall(x∈ℚ) @exists(n∈ℕ) nx^(2)∈ℤ", None),
        ] {
            let got = decide(&read(text), &Params::new()).map(|a| matches!(a, Answer::Known(true, _)));
            assert_eq!(got, want, "{text}");
        }
    }
}
