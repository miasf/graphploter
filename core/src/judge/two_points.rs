//! 2 点での値を比べる不等式 $0<a<b\Rightarrow\frac{b-a}b<\ln\frac ba<\frac{b-a}a$・$a<b\Rightarrow e^a<\frac{e^b-e^a}{b-a}<e^b$
//! （平均値の定理を使う、教科書の不等式）を、1 変数の不等式に直す。
//!
//! - 対数: $b=at\ (t>1)$ と置くと $\ln b-\ln a=\ln t$。両辺の差が $a^m g(t)$ の形なら、符号は $g(t)$ の符号
//! - 指数: $b=a+h\ (h>0)$ と置くと $e^b=e^ae^h$。差が $e^{ma}g(h)$ の形なら、符号は $g(h)$ の符号
//!
//! 残った 1 変数の文は、いつもの判定に渡す。形が合わなければ何もしない

use crate::eval::Params;
use crate::exact::num::{as_int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use crate::textbook::chance::poly::{Frac, Poly};

use super::Answer;

pub(super) const WHY: &str = "2 点の比 t = b/a（指数関数では差 h = b − a）の 1 変数の不等式に直して調べました";

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Ratio,
    Shift,
}

struct Reader<'a> {
    a: &'a str,
    b: &'a str,
    way: Way,
}

fn constant(p: &Poly) -> Option<Rat> {
    match p.0.len() {
        0 => Some(Rat::ZERO),
        1 => p.0.iter().next().filter(|(k, _)| k.is_empty()).map(|(_, c)| c.clone()),
        _ => None,
    }
}

impl Reader<'_> {
    /// t・h は `#t`、$\ln a,\ln t$ は `#A,#T`、$e^a,e^h$ は `#A,#T`
    fn read(&self, e: &Expr) -> Option<Frac> {
        let go = |e: &Expr| self.read(e);
        Some(match e {
            Expr::Var(n) if n == self.a => Frac::of(Poly::var("#a")),
            Expr::Var(n) if n == self.b => Frac::of(if self.way == Way::Ratio { Poly::var("#a").mul(&Poly::var("#t"))? } else { Poly::var("#a").add(&Poly::var("#t")) }),
            Expr::Num(v) => Frac::of(Poly::num(crate::exact::num::rat_of_literal(*v)?)),
            Expr::Neg(x) => go(x)?.neg(),
            Expr::Bin(BinOp::Add, x, y) => go(x)?.add(&go(y)?)?,
            Expr::Bin(BinOp::Sub, x, y) => go(x)?.sub(&go(y)?)?,
            Expr::Bin(BinOp::Mul, x, y) => go(x)?.mul(&go(y)?)?,
            Expr::Bin(BinOp::Div, x, y) => go(x)?.div(&go(y)?)?,
            Expr::Bin(BinOp::Pow, x, y) if matches!(**x, Expr::Const(Constant::E)) => self.exp(y)?,
            Expr::Call(Func::Exp, v) if v.len() == 1 => self.exp(&v[0])?,
            Expr::Bin(BinOp::Pow, x, y) => {
                let n = go(y)?;
                let n: i64 = as_int(&(constant(&n.0)? / constant(&n.1)?))?.try_into().ok().filter(|n: &i64| n.abs() <= 6)?;
                let p = go(x)?.pow(n.unsigned_abs() as u32)?;
                if n < 0 { Frac::of(Poly::num(Rat::ONE)).div(&p)? } else { p }
            }
            Expr::Call(Func::Ln, v) if v.len() == 1 && self.way == Way::Ratio => {
                let f = go(&v[0])?;
                let mut out = Poly::num(Rat::ZERO);
                for (p, sign) in [(&f.0, 1i64), (&f.1, -1)] {
                    let (k, _) = p.0.iter().next().filter(|(_, c)| p.0.len() == 1 && **c == Rat::ONE)?;
                    for (n, e) in k {
                        let log = match n.as_str() {
                            "#a" => "#A",
                            "#t" => "#T",
                            _ => return None,
                        };
                        out = out.add(&Poly::var(log).scale(&Rat::from(sign * i64::from(*e))));
                    }
                }
                Frac::of(out)
            }
            _ => return None,
        })
    }

    fn exp(&self, x: &Expr) -> Option<Frac> {
        (self.way == Way::Shift).then_some(())?;
        let f = self.read(x)?;
        let by = Rat::ONE / constant(&f.1)?;
        let mut out = Frac::of(Poly::num(Rat::ONE));
        for (k, c) in &f.0.scale(&by).0 {
            let (n, 1) = k.iter().next().filter(|_| k.len() == 1).map(|(n, e)| (n.as_str(), *e))? else { return None };
            let name = match n {
                "#a" => "#A",
                "#t" => "#T",
                _ => return None,
            };
            let e: i64 = as_int(c)?.try_into().ok().filter(|e: &i64| e.abs() <= 6)?;
            let p = Frac::of(Poly::var(name)).pow(e.unsigned_abs() as u32)?;
            out = if e < 0 { out.div(&p)? } else { out.mul(&p)? };
        }
        Some(out)
    }

    /// $a$（$e^a$）の同じべきを外した、1 変数の式
    fn single(&self, p: &Poly) -> Option<Poly> {
        let (out_of, never) = if self.way == Way::Ratio { ("#a", "#A") } else { ("#A", "#a") };
        let mut power = None;
        let mut out = Poly::num(Rat::ZERO);
        for (k, c) in &p.0 {
            if k.contains_key(never) {
                return None;
            }
            let e = k.get(out_of).copied().unwrap_or(0);
            if *power.get_or_insert(e) != e {
                return None;
            }
            let mut k = k.clone();
            k.remove(out_of);
            out.0.insert(k, c.clone());
        }
        // 正の t・e^h の共通のべきも外す
        for n in ["#t", "#T"] {
            if n == "#T" && self.way == Way::Ratio {
                continue;
            }
            let least = out.0.keys().map(|k| k.get(n).copied().unwrap_or(0)).min().unwrap_or(0);
            if least > 0 {
                out = Poly(out.0.into_iter().map(|(mut k, c)| {
                    let e = k.remove(n).unwrap_or(0) - least;
                    if e > 0 {
                        k.insert(n.into(), e);
                    }
                    (k, c)
                }).collect());
            }
        }
        Some(out)
    }

    fn expr(&self, p: &Poly) -> Option<Expr> {
        let t = || Expr::Var("t".into());
        let mut out: Option<Expr> = None;
        for (k, c) in &p.0 {
            let c = super::literal::written(c);
            let mut one = c;
            for (n, e) in k {
                let v = match (n.as_str(), self.way) {
                    ("#t", _) => t(),
                    ("#T", Way::Ratio) => Expr::Call(Func::Ln, vec![t()]),
                    ("#T", Way::Shift) => Expr::Call(Func::Exp, vec![t()]),
                    _ => return None,
                };
                let v = if *e == 1 { v } else { Expr::Bin(BinOp::Pow, Box::new(v), Box::new(Expr::Num(f64::from(*e)))) };
                one = Expr::Bin(BinOp::Mul, Box::new(one), Box::new(v));
            }
            out = Some(match out {
                None => one,
                Some(o) => Expr::Bin(BinOp::Add, Box::new(o), Box::new(one)),
            });
        }
        Some(out.unwrap_or(Expr::Num(0.0)))
    }
}

/// $a<b$ と $0<a$ だけの条件なら、(a, b, 正か)
fn ordered(f: &Formula, names: [&str; 2]) -> Option<(String, String, bool)> {
    let (mut pair, mut positive) = (None, false);
    let chains: Vec<&Chain> = match f {
        Formula::Chain(c) => vec![c],
        Formula::And(v) => v.iter().map(|g| if let Formula::Chain(c) = g { Some(c) } else { None }).collect::<Option<_>>()?,
        _ => return None,
    };
    let mut above_zero = Vec::new();
    for c in chains {
        for (k, r) in c.rels.iter().enumerate() {
            let (l, g) = match r {
                Rel::Lt => (&c.exprs[k], &c.exprs[k + 1]),
                Rel::Gt => (&c.exprs[k + 1], &c.exprs[k]),
                _ => return None,
            };
            match (l, g) {
                (Expr::Var(l), Expr::Var(g)) if names.contains(&l.as_str()) && names.contains(&g.as_str()) && l != g => pair = Some((l.clone(), g.clone())),
                (Expr::Num(z), Expr::Var(g)) if *z == 0.0 => above_zero.push(g.clone()),
                _ => return None,
            }
        }
    }
    let (a, b) = pair?;
    positive |= above_zero.contains(&a);
    Some((a, b, positive))
}

pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    // 速い形の見分け
    let Formula::Quant { exists: false, var: p, range: s, body } = f else { return None };
    let Formula::Quant { exists: false, var: q, range: u, body } = &**body else { return None };
    let Formula::Implies(given, claim) = &**body else { return None };
    let Formula::Chain(c) = &**claim else { return None };
    let positive = |r: &Option<Box<SetE>>| matches!(r.as_deref(), Some(SetE::Interval { lo: Expr::Num(z), lo_open: true, .. }) if *z == 0.0);
    let real = |r: &Option<Box<SetE>>| matches!(r.as_deref(), None | Some(SetE::Numbers('ℝ'))) || positive(r);
    if !real(s) || !real(u) {
        return None;
    }
    let (a, b, above) = ordered(given, [p, q])?;
    let above = above || positive(s) && positive(u);
    let text = format!("{claim:?}");
    let way = if text.contains("Ln") && above {
        Way::Ratio
    } else if text.contains("Exp") || text.contains("Const(E)") {
        Way::Shift
    } else {
        return None;
    };
    let reader = Reader { a: &a, b: &b, way };
    let sides: Vec<Frac> = c.exprs.iter().map(|e| reader.read(e)).collect::<Option<_>>()?;
    // e^a<e^b のような、関数の値だけの比べ方は、単調性の道が答える
    if !sides.iter().any(|f| [&f.0, &f.1].iter().any(|p| p.0.keys().any(|k| k.contains_key("#t")))) {
        return None;
    }
    let range = SetE::Interval { lo: Expr::Num(if way == Way::Ratio { 1.0 } else { 0.0 }), hi: Expr::Num(f64::INFINITY), lo_open: true, hi_open: true };
    let all = |e: &Expr, r: Rel| -> Option<(bool, Vec<(String, String)>)> {
        let body = Formula::Chain(Chain { exprs: vec![e.clone(), Expr::Num(0.0)], rels: vec![r], pos: vec![0; 2] });
        let g = Formula::Quant { exists: false, var: "t".into(), range: Some(Box::new(range.clone())), body: Box::new(body) };
        match super::decide(&g, params)?.0 {
            Answer::Known(t, w) => Some((t, w)),
            _ => None,
        }
    };
    for (k, r) in c.rels.iter().enumerate() {
        let d = sides[k + 1].sub(&sides[k])?;
        let (top, below) = (reader.expr(&reader.single(&d.0)?)?, reader.expr(&reader.single(&d.1)?)?);
        // 分母の符号
        let up = if all(&below, Rel::Gt)?.0 { true } else if all(&below, Rel::Lt)?.0 { false } else { return None };
        let want = match (r, up) {
            (Rel::Lt, true) | (Rel::Gt, false) => Rel::Gt,
            (Rel::Gt, true) | (Rel::Lt, false) => Rel::Lt,
            (Rel::Le, true) | (Rel::Ge, false) => Rel::Ge,
            (Rel::Ge, true) | (Rel::Le, false) => Rel::Le,
            (Rel::Eq, _) => return None,
        };
        let (truth, shown) = all(&top, want)?;
        if !truth {
            // a = 1, b = t（指数では a = 0, b = h）
            let first = if way == Way::Ratio { "= 1" } else { "= 0" };
            return Some((false, shown.into_iter().take(1).flat_map(|(_, v)| [(a.clone(), first.to_string()), (b.clone(), v)]).collect()));
        }
    }
    Some((true, Vec::new()))
}
