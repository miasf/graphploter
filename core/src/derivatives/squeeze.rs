//! 多変数の極限の等式 $\lim_{(h,k)\to(a,b)}E(h,k)=c$（全微分の定義の文など）を、はさみうちで示す。
//!
//! 点からの距離を $r$ として、$\lvert E-c\rvert\le Cr^\alpha$ となる $\alpha>0$ が式の形から見つかれば、極限は $c$。
//! 見つからなければ何も言わない（今までの道のまま。経路で違う値になれば、そちらが「存在しない」と言う）。
//!
//! | 式 | 上からの見積もり |
//! |---|---|
//! | $h$・$k$ | $r^1$ |
//! | 積・和・$b^p\ (p>0)$ | 指数の和・小さいほう・$p$ 倍 |
//! | $\frac1{h^2+k^2}$・$\frac1{\sqrt{h^2+k^2}}$ | 分母が正定値の多項式なら、下からの見積もり $cr^\beta$ で |
//! | $\sin u$・$\cos u$・$\arctan u$ | 有界（$u\to0$ なら $\lvert\sin u\rvert\le\lvert u\rvert$） |
//! | なめらかな式 | 点での値と偏微分が 0 なら、そのぶん高い次数（テイラー展開） |
//!
//! 場合分けのある関数は、点を除いた近くの全部で同じ枝になるときだけ開く

use std::collections::BTreeSet;

use super::calc::Calc;
use super::{formula, point, spelled::tell, with_definitions};
use crate::exact::commands::expand;
use crate::exact::term::{add, mul, neg, pow, sub, Term};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Expr, Formula, Rel, Tok};
use crate::textbook::{Read, Sheet};

/// テイラー展開で見る次数の上限
const TAYLOR: usize = 4;

pub(super) struct Near<'a, 'b> {
    pub calc: &'a Calc<'b>,
    /// 点からのずれの文字
    pub steps: Vec<String>,
}

fn exponent(e: &Term) -> Option<f64> {
    e.as_rat().map(|q| q.to_f64().value())
}

impl Near<'_, '_> {
    /// 点での値
    fn centre(&self, t: &Term) -> Option<Term> {
        let t = self.steps.iter().try_fold(t.clone(), |t, h| self.calc.put(&t, h, &Term::zero()).ok())?;
        (!t.has_division_by_zero()).then(|| self.calc.simple(&t)).filter(Term::is_number)
    }

    fn nonzero(&self, t: &Term) -> Option<i32> {
        crate::exact::values::real_sign(&self.centre(t)?).filter(|s| *s != 0)
    }

    /// 点の近くで何回でも微分できる式か
    fn regular(&self, t: &Term) -> bool {
        match t {
            Term::Num(_) | Term::Atom(_) => true,
            Term::Sym(s) => self.steps.contains(s),
            Term::Add(v) | Term::Mul(v) => v.iter().all(|x| self.regular(x)),
            Term::Pow(b, e) if e.is_number() => {
                let whole = exponent(e).is_some_and(|p| p.fract() == 0.0);
                let up = exponent(e).is_some_and(|p| p > 0.0);
                self.regular(b) && (whole && up || self.nonzero(b).is_some_and(|s| whole || s > 0))
            }
            Term::Pow(b, e) => self.regular(e) && b.is_number() && self.nonzero(b) == Some(1),
            Term::Fn(Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan, a) => a.iter().all(|x| self.regular(x)),
            Term::Fn(Func::Ln, a) => a.len() == 1 && self.regular(&a[0]) && self.nonzero(&a[0]) == Some(1),
            _ => false,
        }
    }

    /// なめらかな式の、始めの 0 でない次数（`TAYLOR` まで）
    fn taylor(&self, t: &Term) -> f64 {
        let mut now = vec![t.clone()];
        for n in 0..=TAYLOR {
            if now.iter().any(|d| self.centre(d).is_none_or(|v| !v.is_zero() && !self.calc.zero(&v))) || n == TAYLOR {
                return n as f64;
            }
            let next: Option<Vec<Term>> = now.iter().flat_map(|d| self.steps.iter().map(|h| self.calc.diff(d, h).ok())).collect();
            let Some(next) = next else { return n as f64 };
            now = next;
        }
        0.0
    }

    /// $\lvert t\rvert\le Cr^\alpha$ となる $\alpha$（0 なら ∞）
    pub fn above(&self, t: &Term) -> Option<f64> {
        if t.is_zero() {
            return Some(f64::INFINITY);
        }
        let shape = match t {
            Term::Num(_) | Term::Atom(_) => Some(0.0),
            Term::Sym(s) => self.steps.contains(s).then_some(1.0),
            Term::Add(v) => v.iter().map(|x| self.above(x)).collect::<Option<Vec<_>>>().map(|v| v.into_iter().fold(f64::INFINITY, f64::min)),
            Term::Mul(v) => v.iter().map(|x| self.above(x)).collect::<Option<Vec<_>>>().map(|v| v.into_iter().sum()),
            Term::Pow(b, e) => match exponent(e) {
                // 平方根などは、近くの全部で中身が負にならないときだけ
                Some(p) if p >= 0.0 => (p.fract() == 0.0 || self.positive(b)).then(|| self.above(b)).flatten().map(|a| a * p),
                Some(p) => self.below(b).map(|a| a * p),
                // e^{u}（u が有界）
                None => (b.is_number() && self.nonzero(b) == Some(1)).then(|| self.above(e)).flatten().filter(|a| *a >= 0.0).map(|_| 0.0),
            },
            Term::Fn(Func::Abs, a) => self.above(&a[0]),
            Term::Fn(Func::Sin | Func::Atan | Func::Tanh, a) => self.above(&a[0]).map(|a| a.max(0.0)),
            Term::Fn(Func::Cos, a) => self.above(&a[0]).map(|_| 0.0),
            Term::Fn(Func::Exp, a) => self.above(&a[0]).filter(|a| *a >= 0.0).map(|_| 0.0),
            _ => None,
        };
        if matches!(shape, Some(a) if a > 1.0) || !self.regular(t) {
            return shape;
        }
        let smooth = self.taylor(t);
        Some(shape.map_or(smooth, |a| a.max(smooth)))
    }

    /// 点の近くで負にならないと、形で分かるか
    fn positive(&self, t: &Term) -> bool {
        match t {
            Term::Fn(Func::Abs, _) => true,
            Term::Pow(_, e) if exponent(e).is_some_and(|p| p % 2.0 == 0.0) => true,
            Term::Mul(v) => v.iter().all(|x| self.positive(x)),
            _ => self.regular(t) && self.nonzero(t) == Some(1) || self.definite(t).is_some(),
        }
    }

    /// 点を除いた近くで $\lvert t\rvert\ge cr^\beta\ (c>0)$ となる $\beta$
    pub fn below(&self, t: &Term) -> Option<f64> {
        if self.regular(t) && self.nonzero(t).is_some() {
            return Some(0.0);
        }
        match t {
            Term::Mul(v) => v.iter().map(|x| self.below(x)).collect::<Option<Vec<_>>>().map(|v| v.into_iter().sum()),
            Term::Pow(b, e) if exponent(e).is_some_and(|p| p > 0.0) => self.below(b).map(|a| a * exponent(e).unwrap_or(1.0)),
            Term::Fn(Func::Abs, a) => self.below(&a[0]),
            _ => self.definite(t),
        }
    }

    /// 正定値の多項式 $\sum c_ih_i^{2m_i}+\dots$・2 次形式の、下からの次数
    fn definite(&self, t: &Term) -> Option<f64> {
        let items = match expand(t) {
            Term::Add(v) => v,
            t => vec![t],
        };
        let mut parts: Vec<(f64, Vec<f64>)> = Vec::new();
        for t in &items {
            let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
            let (mut c, mut p) = (1.0, vec![0.0; self.steps.len()]);
            for f in &factors {
                let (b, e) = if let Term::Pow(b, e) = f { (&**b, exponent(e)) } else { (f, Some(1.0)) };
                match b {
                    Term::Sym(s) => p[self.steps.iter().position(|h| h == s)?] += e?,
                    _ if f.is_number() => c *= crate::exact::ball::eval(f, 80).ok()?.to_f64().0,
                    _ => return None,
                }
            }
            parts.push((c, p));
        }
        let alone = |p: &[f64]| p.iter().filter(|e| **e > 0.0).count() == 1;
        let mixed: Vec<&(f64, Vec<f64>)> = parts.iter().filter(|(_, p)| !alone(p)).collect();
        let side = |i: usize| parts.iter().filter(|(_, p)| alone(p) && p[i] > 0.0).collect::<Vec<_>>();
        let mut most = 0.0f64;
        for i in 0..self.steps.len() {
            let own = side(i);
            if own.is_empty() || own.iter().any(|(c, p)| *c <= 0.0 || p[i] % 2.0 != 0.0) {
                return None;
            }
            most = most.max(own.iter().map(|(_, p)| p[i]).fold(f64::INFINITY, f64::min));
        }
        let even = |(c, p): &(f64, Vec<f64>)| *c > 0.0 && p.iter().all(|e| e % 2.0 == 0.0);
        if mixed.iter().all(|m| even(m)) {
            return Some(most);
        }
        // a h² + b hk + c k²
        let [(b, p)] = mixed.as_slice() else { return None };
        let square = |i: usize| side(i).iter().filter(|(_, p)| p[i] == 2.0).map(|(c, _)| *c).sum::<f64>();
        (self.steps.len() == 2 && p == &vec![1.0, 1.0] && 4.0 * square(0) * square(1) > b * b * (1.0 + 1e-9)).then_some(2.0)
    }

    /// 点を除いた近くの全部で同じ、条件の真偽。`put` は引数を入れた式
    fn holds(&self, f: &Formula, put: &dyn Fn(&Expr) -> Option<Term>) -> Option<bool> {
        let gap = |a: &Expr, b: &Expr| Some(self.calc.simple(&sub(put(a)?, put(b)?)));
        let apart = |d: &Term| if d.is_zero() || self.calc.zero(d) { Some(false) } else { self.below(d).map(|_| true) };
        match f {
            Formula::True => Some(true),
            Formula::False => Some(false),
            Formula::Ne(a, b) => apart(&gap(a, b)?),
            Formula::Chain(c) => {
                let mut all = true;
                for (k, r) in c.rels.iter().enumerate() {
                    let d = gap(&c.exprs[k], &c.exprs[k + 1])?;
                    all &= match r {
                        Rel::Eq => !apart(&d)?,
                        _ => {
                            let s = self.nonzero(&d).filter(|_| self.regular(&d))?;
                            matches!(r, Rel::Gt | Rel::Ge) == (s > 0)
                        }
                    };
                }
                Some(all)
            }
            Formula::Not(f) => self.holds(f, put).map(|b| !b),
            Formula::And(v) | Formula::Or(v) => {
                let or = matches!(f, Formula::Or(_));
                let each: Vec<Option<bool>> = v.iter().map(|f| self.holds(f, put)).collect();
                if each.contains(&Some(or)) {
                    return Some(or);
                }
                if each.iter().all(|h| *h == Some(!or)) {
                    return Some(!or);
                }
                // x≠0 ∨ y≠0・x=0 ∧ y=0: どれかが 0 でないこと
                let gaps = v.iter().zip(&each).filter(|(_, h)| h.is_none()).map(|(f, _)| match f {
                    Formula::Ne(a, b) if or => gap(a, b),
                    Formula::Chain(c) if !or && c.rels.as_slice() == [Rel::Eq] => gap(&c.exprs[0], &c.exprs[1]),
                    _ => None,
                }).collect::<Option<Vec<_>>>()?;
                let squares = add(gaps.into_iter().map(|d| pow(d, Term::int(2))).collect());
                self.below(&squares).map(|_| or)
            }
            _ => None,
        }
    }

    /// 場合分けを、点を除いた近くの枝に
    fn opened(&self, body: &Expr, put: &dyn Fn(&Expr) -> Option<Term>) -> Option<Expr> {
        let failed = std::cell::Cell::new(false);
        let out = super::point::conditions(body).rewrite(&|e| {
            let Expr::Op { op, args } = e else { return None };
            if op != "cases" {
                return None;
            }
            let picked = args.iter().find_map(|case| {
                let Expr::Op { args, .. } = case else { return Some(None) };
                let all: Option<Vec<bool>> = args[1..].iter().map(|c| if let Expr::Cond(f) = c { self.holds(f, put) } else { None }).collect();
                match all {
                    None => Some(None),
                    Some(v) => v.iter().all(|h| *h).then(|| self.opened(&args[0], put)),
                }
            }).flatten();
            failed.set(failed.get() || picked.is_none());
            picked
        });
        (!failed.get()).then_some(out)
    }

    /// 符号の決まっている絶対値を外す
    fn plain(&self, t: &Term) -> Term {
        let all = |v: &[Term]| v.iter().map(|x| self.plain(x)).collect::<Vec<_>>();
        match t {
            Term::Fn(Func::Abs, a) if a.len() == 1 => {
                let u = self.plain(&a[0]);
                match self.nonzero(&u).filter(|_| self.regular(&u)) {
                    Some(s) if s > 0 => u,
                    Some(_) => neg(u),
                    None => Term::Fn(Func::Abs, vec![u]),
                }
            }
            Term::Add(v) => add(all(v)),
            Term::Mul(v) => mul(all(v)),
            Term::Pow(b, e) => pow(self.plain(b), self.plain(e)),
            Term::Fn(f, a) => Term::Fn(*f, all(a)),
            t => t.clone(),
        }
    }
}

/// 場合分けのある関数の呼び出しを、近くの枝の式に
fn resolved(text: &str, near: &Near, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(f)) = s.tok(k).filter(|_| s.start(k) >= from && s.tok(k + 1) == Some(&Tok::LParen)) else { continue };
        let Some((letters, body)) = point::body(sheet, f) else { continue };
        let end = s.close(k + 1)?;
        let args = s.arguments(k + 1, end);
        (args.len() == letters.len()).then_some(())?;
        let args = args.iter().map(|a| formula::read(a, near.calc).ok()).collect::<Option<Vec<_>>>()?;
        let put = |e: &Expr| point::filled(e, &args, near.calc);
        let t = if args.iter().all(Term::is_number) { point::branch(&body, &args, near.calc, &Default::default())? } else { put(&near.opened(&body, &put)?)? };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({})", near.calc.engine(&t)?));
        from = s.end(end);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 極限 1 つが `to` に等しいと示せるか
fn tends(vars: &[String], at: &[String], body: &str, to: &str, sheet: &Sheet) -> Option<()> {
    with_definitions(sheet, || {
        let calc = Calc::new(sheet.params, BTreeSet::new());
        // ずれの文字（計算した式を文に戻すので、1 文字の名前）
        let mut busy = vec![body.to_string()];
        let steps: Vec<String> = vars
            .iter()
            .map(|_| {
                let l = super::letter(sheet, &busy.iter().map(String::as_str).collect::<Vec<_>>());
                busy.push(l.clone());
                l
            })
            .collect();
        let near = Near { calc: &calc, steps: steps.clone() };
        // 点を原点に移す
        let s = Scan::new(body)?;
        let (mut text, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let Some(Tok::Var(v)) = s.tok(k) else { continue };
            let Some(i) = vars.iter().position(|w| w == v) else { continue };
            text.push_str(&s.chars(from, s.start(k)));
            text.push_str(&if at[i].trim() == "0" { steps[i].clone() } else { format!("(({})+{})", at[i], steps[i]) });
            from = s.end(k);
        }
        text.push_str(&s.chars(from, s.len()));
        let text = resolved(&text, &near, sheet)?;
        let t = near.plain(&formula::read(&text, &calc).ok()?);
        let to = formula::read(to, &calc).ok().filter(Term::is_number)?;
        let rest = sub(t, to);
        let small = |t: &Term| near.above(t).is_some_and(|a| a > 0.0);
        (small(&rest) || small(&calc.simple(&rest))).then_some(())
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.trim_start().starts_with("@mlim(") || line.matches('=').count() != 1 || line.contains(|c| "∈⦃⇔⇒∧∨¬∀∃≠<>≤≥".contains(c)) {
        return Ok(None);
    }
    let Some((left, right)) = line.split_once('=') else { return Ok(None) };
    let Some(s) = Scan::new(left) else { return Ok(None) };
    let hit = (|| {
        let end = s.close(1)?;
        let args = s.arguments(1, end);
        let [vars, at] = args.as_slice() else { return None };
        let (v, a) = (Scan::new(vars)?, Scan::new(at)?);
        let (v, a) = (v.arguments(0, v.close(0)?), a.arguments(0, a.close(0)?));
        ((2..=3).contains(&v.len()) && v.len() == a.len()).then_some(())?;
        let v: Vec<String> = v.iter().map(|n| crate::views::unwritten(n.trim())).collect();
        let body = s.from(end + 1);
        // 極限の後ろに足した項は、極限の外
        let b = Scan::new(&body)?;
        (!b.outside(|t| matches!(t, Tok::Plus | Tok::Minus | Tok::Comma))).then_some(())?;
        tends(&v, &a, &body, right, sheet)
    })();
    if hit.is_none() {
        return Ok(None);
    }
    super::remember(super::slope::names(line, sheet));
    tell(notes, "はさみうちで示しました（点からの距離 r について、左右の差の大きさは C·r^α（α > 0）以下）".into());
    Ok(Some(format!("({0})=({0})", right.trim())))
}
