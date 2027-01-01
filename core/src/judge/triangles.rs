//! 三角不等式の形の文 $\forall x,y,z\ d(x,z)\le d(x,y)+d(y,z)$（$d=F(|x-y|)$ など）と、簡単な点での反例。
//!
//! - 真（[`shown`]）: 実数の文字が絶対値 $|P|$ の中だけに出て、絶対値の中が $R=\pm P\pm Q$ の 3 つずつなら、
//!   $|P|,|Q|,|R|$ は「どれか 1 つが残り 2 つの和」になる。だから $s,t\ge0$ の 2 文字の文 3 つ
//!   （$(|P|,|Q|,|R|)=(s,t,s+t),(s+t,s,t),(s,s+t,t)$）が全部真なら、元の文も真
//! - 偽（[`missed`]）: 根号のある式は、反例を探す代数の道が使えないので、$0,\pm1,\pm2$ などの点を近似で見て、
//!   はっきり外れた点だけを、正確な計算で確かめる

use crate::eval::{Params, Program};
use crate::exact::assume::Props;
use crate::exact::term::{add, sub, Term};
use crate::functions::Func;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};
use std::cell::Cell;

/// いちばん外の ∀（範囲は ℝ）の文字と、残りの文
fn opened(f: &Formula) -> Option<(Vec<(String, Option<SetE>)>, &Formula)> {
    let (mut vars, mut at) = (Vec::new(), f);
    while let Formula::Quant { exists: false, var, range, body } = at {
        if vars.iter().any(|(v, _)| v == var) {
            return None;
        }
        vars.push((var.clone(), range.as_deref().cloned()));
        at = body;
    }
    (!vars.is_empty()).then_some((vars, at))
}

fn whole(s: &Option<SetE>) -> bool {
    matches!(s, None | Some(SetE::Numbers('ℝ')))
}

/// 絶対値の中の式を、符号の違いを除いて集める
fn insides(body: &Formula, term: &dyn Fn(&Expr) -> Option<Term>) -> Option<Vec<(Expr, Term)>> {
    let list = std::cell::RefCell::new((Vec::<(Expr, Term)>::new(), true));
    let _ = body.rewrite_exprs(&|e| {
        if let Expr::Call(Func::Abs, v) = e {
            let mut l = list.borrow_mut();
            match term(&v[0]) {
                Some(t) if v.len() == 1 => {
                    if !l.0.iter().any(|(_, u)| same(&t, u)) {
                        l.0.push((v[0].clone(), t));
                    }
                }
                _ => l.1 = false,
            }
        }
        None
    });
    let (found, fine) = list.into_inner();
    fine.then_some(found)
}

fn zero(t: &Term) -> bool {
    crate::complex_rows::neat(t).as_rat().is_some_and(|r| r.is_zero())
}

/// 符号の違いだけの式か
fn same(a: &Term, b: &Term) -> bool {
    zero(&sub(a.clone(), b.clone())) || zero(&add(vec![a.clone(), b.clone()]))
}

/// 絶対値と割り算のある文か（$d=\frac{|x-y|}{1+|x-y|}$ の三角不等式。代数の道は分母を払って長くなる）
pub(super) fn quotient(f: &Formula) -> bool {
    // 決めた関数 d(x, y) の中の絶対値も見る
    let f = &super::induction::unfolded(f);
    let Some((vars, body)) = opened(f) else { return false };
    let (size, over) = (Cell::new(false), Cell::new(false));
    let _ = body.rewrite_exprs(&|e| {
        size.set(size.get() || matches!(e, Expr::Call(Func::Abs, _)));
        over.set(over.get() || matches!(e, Expr::Bin(crate::parser::BinOp::Div, ..)));
        None
    });
    vars.len() > 1 && size.get() && over.get()
}

/// 絶対値の 3 つの組に分けて、真と示せるか
pub(super) fn shown(f: &Formula, params: &Params) -> bool {
    let f = &super::induction::unfolded(f);
    let go = || -> Option<bool> {
        let (vars, body) = opened(f)?;
        if vars.len() < 2 || !vars.iter().all(|v| whole(&v.1)) {
            return None;
        }
        let known: Vec<(&str, Term, Props)> = vars.iter().map(|(v, _)| (v.as_str(), Term::Sym(v.clone()), Props::REAL)).collect();
        let term = |e: &Expr| crate::complex_rows::term_of(e, &known, params).ok().map(|t| crate::complex_rows::neat(&t));
        let all = insides(body, &term)?;
        if !(3..=6).contains(&all.len()) {
            return None;
        }
        // 3 つ組に分ける。組にならないものがあれば、この道ではない
        let mut left: Vec<usize> = (0..all.len()).collect();
        let mut triples = Vec::new();
        while let Some(a) = left.first().copied() {
            let (b, c) = left.iter().flat_map(|&b| left.iter().map(move |&c| (b, c))).find(|&(b, c)| {
                let (p, q, r) = (&all[a].1, &all[b].1, &all[c].1);
                a < b && b < c && (same(&add(vec![p.clone(), q.clone()]), r) || same(&sub(p.clone(), q.clone()), r))
            })?;
            left.retain(|k| ![a, b, c].contains(k));
            triples.push([a, b, c]);
        }
        let letters = [["#s1", "#t1"], ["#s2", "#t2"]];
        let ways = 3usize.pow(triples.len() as u32);
        for w in 0..ways {
            // 組ごとに、どれが和か
            let mut size: Vec<Option<Expr>> = vec![None; all.len()];
            for (k, (triple, [s, t])) in triples.iter().zip(letters).enumerate() {
                let sum = w / 3usize.pow(k as u32) % 3;
                let (s, t) = (Expr::Var(s.into()), Expr::Var(t.into()));
                let mut parts = vec![s.clone(), t.clone()].into_iter();
                for (j, &i) in triple.iter().enumerate() {
                    size[i] = if j == sum { Some(crate::diff::add(s.clone(), t.clone())) } else { parts.next() };
                }
            }
            let put = body.rewrite_exprs(&|e| match e {
                Expr::Call(Func::Abs, v) => {
                    let t = term(&v[0])?;
                    size[all.iter().position(|(_, u)| same(&t, u))?].clone()
                }
                _ => None,
            });
            let mut rest = Vec::new();
            put.collect_vars(&mut rest);
            if vars.iter().any(|(v, _)| rest.contains(v)) {
                return None;
            }
            let range = SetE::Interval { lo: Expr::Num(0.0), hi: crate::parser::parse("∞").ok()?, lo_open: false, hi_open: true };
            let whole = letters[..triples.len()].iter().flatten().rev().fold(put, |body, v| Formula::Quant { exists: false, var: (*v).into(), range: Some(Box::new(range.clone())), body: Box::new(body) });
            if !matches!(super::decide(&whole, params).map(|a| a.0), Some(super::Answer::Known(true, _))) {
                return None;
            }
        }
        Some(true)
    };
    go() == Some(true)
}

/// 近似での文の値（真か）と、いちばん近い境目までの差
type Seen = (bool, f64);

enum Rough {
    Chain(Vec<Program>, Vec<Rel>),
    And(Vec<Rough>),
    Or(Vec<Rough>),
    Not(Box<Rough>),
}

impl Rough {
    fn read(f: &Formula, vars: &[&str], params: &Params) -> Option<Rough> {
        let all = |v: &[Formula]| v.iter().map(|g| Rough::read(g, vars, params)).collect::<Option<Vec<_>>>();
        Some(match f {
            Formula::Chain(Chain { exprs, rels, .. }) => {
                Rough::Chain(exprs.iter().map(|e| Program::compile_with(e, vars, params).ok()).collect::<Option<Vec<_>>>()?, rels.clone())
            }
            Formula::And(v) => Rough::And(all(v)?),
            Formula::Or(v) => Rough::Or(all(v)?),
            Formula::Not(a) => Rough::Not(Box::new(Rough::read(a, vars, params)?)),
            Formula::Implies(a, b) => Rough::Or(vec![Rough::Not(Box::new(Rough::read(a, vars, params)?)), Rough::read(b, vars, params)?]),
            _ => return None,
        })
    }

    fn at(&self, p: &[f64]) -> Option<Seen> {
        Some(match self {
            Rough::Chain(progs, rels) => {
                let cols: Vec<[f64; 1]> = p.iter().map(|v| [*v]).collect();
                let cols: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
                let v: Vec<f64> = progs.iter().map(|g| { let mut out = [f64::NAN]; g.eval_batch_real(&cols, &mut out); out[0] }).collect();
                if v.iter().any(|v| !v.is_finite()) {
                    return None;
                }
                let each = v.windows(2).zip(rels).map(|(w, r)| {
                    let gap = if matches!(r, Rel::Lt | Rel::Le) { w[1] - w[0] } else { w[0] - w[1] };
                    let size = gap.abs() / (1.0 + w[0].abs().max(w[1].abs()));
                    match r {
                        // 等しいか、はっきり違うかの、どちらとも言えない点は使わない
                        Rel::Eq if size < 1e-12 => Some((true, 1.0)),
                        Rel::Eq => (size > 1e-6).then_some((false, size)),
                        _ => Some((gap > 0.0, size)),
                    }
                });
                each.collect::<Option<Vec<_>>>()?.into_iter().reduce(both)?
            }
            Rough::And(v) => v.iter().map(|g| g.at(p)).collect::<Option<Vec<_>>>()?.into_iter().reduce(both)?,
            Rough::Or(v) => {
                let v = v.iter().map(|g| g.at(p).map(|s| (!s.0, s.1))).collect::<Option<Vec<_>>>()?;
                let s = v.into_iter().reduce(both)?;
                (!s.0, s.1)
            }
            Rough::Not(g) => g.at(p).map(|s| (!s.0, s.1))?,
        })
    }
}

/// 「かつ」: 真なら小さいほうの差、偽なら偽の中の大きいほうの差
fn both(a: Seen, b: Seen) -> Seen {
    match (a.0, b.0) {
        (true, true) => (true, a.1.min(b.1)),
        (false, false) => (false, a.1.max(b.1)),
        (false, true) => a,
        (true, false) => b,
    }
}

/// 狭い不等号 <・> があるか
fn tight(f: &Formula, hit: &Cell<bool>) {
    match f {
        Formula::Chain(c) => hit.set(hit.get() || c.rels.iter().any(|r| matches!(r, Rel::Lt | Rel::Gt))),
        Formula::And(v) | Formula::Or(v) => v.iter().for_each(|g| tight(g, hit)),
        Formula::Not(a) => tight(a, hit),
        Formula::Implies(_, b) => tight(b, hit),
        _ => {}
    }
}

/// 簡単な点での反例。近似ではっきり外れ、正確な計算でも偽と言えたものだけ
pub(super) fn missed(f: &Formula, params: &Params) -> Option<Vec<(String, String)>> {
    const TRIED: usize = 6;
    let f = &super::induction::unfolded(f);
    let (vars, body) = opened(f)?;
    if vars.len() > 8 || !vars.iter().all(|(_, r)| whole(r) || matches!(r, Some(SetE::Interval { .. }))) {
        return None;
    }
    let names: Vec<&str> = vars.iter().map(|v| v.0.as_str()).collect();
    let rough = Rough::read(body, &names, params)?;
    let grid: &[f64] = if vars.len() <= 2 { &[0.0, 1.0, -1.0, 2.0, -2.0, 0.5, -0.5, 3.0, -3.0, 4.0, 9.0, 0.25, -0.25] } else if vars.len() == 3 { &[0.0, 1.0, -1.0, 2.0, -2.0, 0.5, 4.0] } else if vars.len() <= 4 { &[0.0, 1.0, -1.0, 2.0] } else if vars.len() <= 5 { &[0.0, 1.0, 2.0, 0.5, 3.0] } else if vars.len() <= 6 { &[0.0, 1.0, 2.0, 0.5] } else { &[0.0, 1.0, 2.0] };
    // 範囲の外の点は、はじめから数えない（端の開閉は、後で正確に見る）
    let ends: Vec<Option<(f64, f64)>> = vars
        .iter()
        .map(|(_, r)| match r {
            Some(SetE::Interval { lo, hi, lo_open, hi_open }) => {
                let end = |e: &Expr| crate::logic::end_value(e, params).or(e.infinity_sign().map(|s| f64::from(s) * f64::INFINITY));
                let (a, b) = (end(lo)?, end(hi)?);
                Some((if *lo_open { a.next_up() } else { a }, if *hi_open { b.next_down() } else { b }))
            }
            _ => None,
        })
        .collect();
    let strict = Cell::new(false);
    tight(body, &strict);
    let strict = strict.get();
    let mut found: Vec<(f64, Vec<f64>)> = Vec::new();
    for k in 0..grid.len().pow(vars.len() as u32) {
        let p: Vec<f64> = (0..vars.len()).map(|j| grid[k / grid.len().pow(j as u32) % grid.len()]).collect();
        if !p.iter().zip(&ends).all(|(v, e)| e.is_none_or(|(a, b)| a <= *v && *v <= b)) {
            continue;
        }
        // はっきり外れる点と、ちょうど等しいために狭い不等号の外れる点
        if let Some((false, gap)) = rough.at(&p).filter(|s| s.1 > 1e-6 || strict && s.1 < 1e-12) {
            // 0 と 1 の多い点を先に
            found.push((p.iter().map(|v| v.abs() + if v.fract() == 0.0 { 0.0 } else { 4.0 } + if *v < 0.0 { 0.5 } else { 0.0 }).sum::<f64>() - gap * 1e-3, p));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let value = |v: f64| if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) };
    found.into_iter().take(TRIED).find_map(|(_, p)| {
        let inside = vars.iter().zip(&p).all(|((_, r), v)| match r {
            Some(s @ SetE::Interval { .. }) => crate::belongs::holds(&Formula::In(value(*v), s.clone()), params) == Some(true),
            _ => true,
        });
        let at = vars.iter().zip(&p).fold(body.clone(), |g, ((n, _), v)| super::fill(&g, n, &value(*v)));
        (inside && crate::belongs::holds(&at, params) == Some(false))
            .then(|| vars.iter().zip(&p).map(|((n, _), v)| (n.clone(), format!("= {}", crate::equation::format_number(*v).replace('-', "−")))).collect())
    })
}
