//! 文を、同じ真偽の、ほかの道が読める文に開く。
//!
//! - [`functions`]: 中身が積分・無限和・極限の関数の値 $F(s)$（$F(s)=\int_0^\infty e^{-st}f(t)dt$ の行）を、その記法に開く
//! - [`shifted`]: 差が整数という条件 $x-y\in\mathbb Z\Rightarrow\dots$ を、整数の文字 $k$ で $x=y+k$ と置いた文に
//! - [`signs`]: 積分の中の $\lvert x-y\rvert$ のように、$x$ の符号で場合の分かれる $\forall x\in\mathbb R$ を、$x>0$・$x=0$・$x<0$ の 3 つに
//! - [`conclusions`]: 結論が「かつ」の文を、結論ごとの文に
//! - [`sides`]: 三角不等式の成り立つ 3 辺 $a,b,c$ を、$a=y+z,\ b=z+x,\ c=x+y$（$x,y,z>0$）と置いた文に
//! - [`partials`]: 量化した座標の偏微分 $u_x$ を、微分した式に（量化した文字に数を入れても、微分した後の値になる）

use crate::eval::Params;
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{Expr, Formula, SetE};

pub(super) const FUNCTIONS: &str = "積分・和で決めた関数の値を、その積分・和に開いて調べました";
pub(super) const SIDES: &str = "三角不等式の成り立つ 3 辺を a = y + z、b = z + x、c = x + y と置いて調べました";
pub(super) const SHIFTED: &str = "差が整数という条件を、整数の文字を足した式に置き換えて調べました";

fn hollow(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Binder { op, .. } if matches!(op.as_str(), "int" | "sum" | "prod" | "lim" | "seqlim")) || matches!(x, Expr::Op { op, .. } if op == "intset"));
        None
    });
    hit.get()
}

/// 積分・無限和・極限で決めた関数の値を開いた文
pub(crate) fn functions(f: &Formula, _: &Params) -> Option<Formula> {
    let defs = crate::expand::current_defs();
    let deep = |e: &Expr| matches!(e, Expr::Apply { name, primes: 0, .. } if matches!(defs.get(name), Some(Def::Function { body, .. }) if hollow(body)));
    let hit = std::cell::Cell::new(false);
    let out = f.rewrite_exprs(&|e| {
        if !deep(e) {
            return None;
        }
        hit.set(true);
        Some(super::induction::opened(e))
    });
    // 積分の中の積分は、点ごとの近似が粗く、近似の値の差で偽と言えない
    let nested = std::cell::Cell::new(false);
    let _ = out.rewrite_exprs(&|e| {
        if let Expr::Binder { op, body, .. } = e {
            nested.set(nested.get() || op == "int" && hollow(body));
        }
        None
    });
    (hit.get() && !nested.get() && out != *f).then_some(out)
}

/// $\forall x\,(E\in\mathbb Z\land A\Rightarrow B)$ の $E=\pm x+r$ を、$x=\pm(k-r)$ と置いた $\forall k\in\mathbb Z\,(A\Rightarrow B)$ に
pub(super) fn shifted(f: &Formula, _: &Params) -> Option<Formula> {
    let mut heads: Vec<(String, Option<SetE>)> = Vec::new();
    let mut at = f;
    while let Formula::Quant { exists: false, var, range, body } = at {
        heads.push((var.clone(), range.as_deref().cloned()));
        at = body;
    }
    let Formula::Implies(p, q) = at else { return None };
    let parts = crate::logic::conjuncts(p);
    let real = |r: &Option<SetE>| matches!(r, None | Some(SetE::Numbers('ℝ')));
    let (k, e, i) = parts.iter().enumerate().find_map(|(k, g)| {
        let Formula::In(e, SetE::Numbers('ℤ')) = g else { return None };
        heads.iter().enumerate().find_map(|(i, (v, r))| {
            let slope = crate::diff::diff(e, v).ok()?;
            let one = matches!(super::rational(&slope), Some(q) if q == crate::exact::num::Rat::ONE || q == -crate::exact::num::Rat::ONE);
            (one && real(r) && linear(e, v)).then_some((k, e.clone(), i))
        })
    })?;
    let (v, _) = heads[i].clone();
    let up = super::rational(&crate::diff::diff(&e, &v).ok()?)? == crate::exact::num::Rat::ONE;
    let rest = crate::expand::expand(&e.substitute(&|n: &str| (n == v).then_some(Expr::Num(0.0))), &Params::new()).ok()?;
    let whole = format!("{v}'");
    let gap = crate::diff::sub(Expr::Var(whole.clone()), rest);
    let value = if up { gap } else { crate::diff::neg(gap) };
    let put = |f: &Formula| crate::logic::substitute(f, &|n: &str| (n == v).then(|| value.clone()));
    let mut given: Vec<Formula> = parts.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, f)| put(f)).collect();
    let then = put(q);
    let body = match given.len() {
        0 => then,
        1 => Formula::Implies(Box::new(given.remove(0)), Box::new(then)),
        _ => Formula::Implies(Box::new(Formula::And(given)), Box::new(then)),
    };
    heads.remove(i);
    heads.push((whole, Some(SetE::Numbers('ℤ'))));
    Some(heads.into_iter().rev().fold(body, |b, (v, r)| Formula::Quant { exists: false, var: v, range: r.map(Box::new), body: Box::new(b) }))
}

/// 整数の全体への距離: $\exists\varepsilon>0\ \forall n\in\mathbb Z\ \lvert cn+r\rvert\ge\varepsilon$ は $\frac rc\notin\mathbb Z$ と同じ
/// （格子 $c\mathbb Z$ は間が空いているので、点が入らなければ離れている）。$c$ は 0 でない分数
pub(super) fn apart(f: &Formula, _: &Params) -> Option<Formula> {
    fn gap(f: &Formula) -> Option<Formula> {
        let Formula::Quant { exists: true, var: e, range: Some(r), body } = f else { return None };
        let SetE::Interval { lo: Expr::Num(lo), hi, lo_open: true, .. } = &**r else { return None };
        if *lo != 0.0 || hi.infinity_sign() != Some(1) {
            return None;
        }
        let Formula::Quant { exists: false, var: n, range: Some(z), body } = &**body else { return None };
        let (SetE::Numbers('ℤ'), Formula::Chain(crate::parser::Chain { exprs, rels, .. })) = (&**z, &**body) else { return None };
        use crate::parser::Rel;
        let size = match (&exprs[..], &rels[..]) {
            ([a, Expr::Var(b)], [Rel::Ge | Rel::Gt]) | ([Expr::Var(b), a], [Rel::Le | Rel::Lt]) if b == e => a,
            _ => return None,
        };
        let Expr::Call(Func::Abs, inside) = size else { return None };
        let inside = &inside[0];
        if inside.uses_var(e) {
            return None;
        }
        let c = super::rational(&crate::expand::expand(&crate::diff::diff(inside, n).ok()?, &Params::new()).ok()?).filter(|c| !c.is_zero())?;
        let rest = inside.substitute(&|m: &str| (m == n).then_some(Expr::Num(0.0)));
        Some(Formula::Not(Box::new(Formula::In(crate::diff::div(rest, super::literal::written(&c)), SetE::Numbers('ℤ')))))
    }
    mapped(f, &gap)
}

/// 文の中の部分の文を、`one` で書き直す（外から順に。書き直した所の中は見ない）。直す所が無ければ None
fn mapped(f: &Formula, one: &dyn Fn(&Formula) -> Option<Formula>) -> Option<Formula> {
    fn go(f: &Formula, one: &dyn Fn(&Formula) -> Option<Formula>, changed: &std::cell::Cell<bool>) -> Formula {
        if let Some(g) = one(f) {
            changed.set(true);
            return g;
        }
        let b = |f: &Formula| Box::new(go(f, one, changed));
        match f {
            Formula::Quant { exists, var, range, body } => Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: b(body) },
            Formula::Not(a) => Formula::Not(b(a)),
            Formula::And(v) => Formula::And(v.iter().map(|f| go(f, one, changed)).collect()),
            Formula::Or(v) => Formula::Or(v.iter().map(|f| go(f, one, changed)).collect()),
            Formula::Implies(p, q) => Formula::Implies(b(p), b(q)),
            Formula::Iff(p, q) => Formula::Iff(b(p), b(q)),
            f => f.clone(),
        }
    }
    let changed = std::cell::Cell::new(false);
    let out = go(f, one, &changed);
    changed.get().then_some(out)
}

/// 文字を残した最大・最小の値 $\forall a>0\,\left(\max_{x\in[0,a]}f(x)=c\right)$ を、定義の文「どの $x$ でも $f(x)\le c$、ある $x$ で $f(x)=c$」に
pub(super) fn extremes(f: &Formula, _: &Params) -> Option<Formula> {
    if !matches!(f, Formula::Quant { .. }) {
        return None;
    }
    let read = |e: &Expr| match e {
        Expr::Binder { op, var, args, body } if matches!(op.as_str(), "max" | "min") => {
            let [lo, hi] = args.as_slice() else { return None };
            let range = SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: false, hi_open: false };
            Some((format!("{op}of"), SetE::Builder { point: (**body).clone(), cond: Box::new(Formula::In(Expr::Var(var.clone()), range)) }))
        }
        Expr::Op { op, args } if matches!(op.as_str(), "maxof" | "minof") => match args.as_slice() {
            [Expr::Cond(g)] => if let Formula::Set(s) = &**g { Some((op.clone(), s.clone())) } else { None },
            _ => None,
        },
        _ => None,
    };
    let one = |f: &Formula| {
        let Formula::Chain(crate::parser::Chain { exprs, rels, .. }) = f else { return None };
        let ([l, r], [crate::parser::Rel::Eq]) = (&exprs[..], &rels[..]) else { return None };
        match (read(l), read(r)) {
            (Some((op, s)), None) => Some(super::extreme(&op, &s, r)),
            (None, Some((op, s))) => Some(super::extreme(&op, &s, l)),
            _ => None,
        }
    };
    let g = mapped(f, &one)?;
    super::memberships::plain(&g, &Params::new()).or(Some(g))
}

/// $\exists n\in\mathbb Z\,(x=y+cn)$ は $\frac{x-y}c\in\mathbb Z$ と同じ（$c$ は 0 でない分数）。「かつ」のほかの条件に $n$ が無ければ、そのまま残す
pub(super) fn lattice(f: &Formula, _: &Params) -> Option<Formula> {
    let one = |f: &Formula| {
        let Formula::Quant { exists: true, var: n, range: Some(z), body } = f else { return None };
        if !matches!(**z, SetE::Numbers('ℤ')) {
            return None;
        }
        let parts: Vec<Formula> = crate::logic::conjuncts(body).into_iter().cloned().collect();
        let uses = |f: &Formula| {
            let mut v = Vec::new();
            f.collect_vars(&mut v);
            v.contains(n)
        };
        let [k] = (0..parts.len()).filter(|k| uses(&parts[*k])).collect::<Vec<_>>()[..] else { return None };
        let Formula::Chain(crate::parser::Chain { exprs, rels, .. }) = &parts[k] else { return None };
        let ([l, r], [crate::parser::Rel::Eq]) = (&exprs[..], &rels[..]) else { return None };
        let gap = crate::diff::sub(l.clone(), r.clone());
        let c = super::rational(&crate::expand::expand(&crate::diff::diff(&gap, n).ok()?, &Params::new()).ok()?).filter(|c| !c.is_zero())?;
        let rest = gap.substitute(&|m: &str| (m == n).then_some(Expr::Num(0.0)));
        // 1 次式は、項をまとめた形に
        let rest = crate::diff::div(rest, super::literal::written(&c));
        let mut names = Vec::new();
        rest.collect_vars(&mut names);
        let rest = super::polynomial_of(&rest, &names).map_or(rest, |p| super::weighted::poly_expr(&p, &names));
        let whole = Formula::In(rest, SetE::Numbers('ℤ'));
        let mut out: Vec<Formula> = parts.into_iter().enumerate().map(|(j, p)| if j == k { whole.clone() } else { p }).collect();
        Some(if out.len() == 1 { out.remove(0) } else { Formula::And(out) })
    };
    mapped(f, &one)
}

pub(super) const APART: &str = "整数の並びは間が空いているので、入らない点からは離れていることを使いました";

/// $\forall x\,(A\Rightarrow B\land C)$ を $\forall x\,(A\Rightarrow B)\land\forall x\,(A\Rightarrow C)$ に（∃! は「ある」と「2 つ無い」の「かつ」）
pub(super) fn conclusions(f: &Formula, _: &Params) -> Option<Formula> {
    fn parts(f: &Formula) -> Vec<Formula> {
        match f {
            Formula::Quant { exists: false, var, range, body } => parts(body).into_iter().map(|b| Formula::Quant { exists: false, var: var.clone(), range: range.clone(), body: Box::new(b) }).collect(),
            Formula::Implies(a, b) => parts(b).into_iter().map(|b| Formula::Implies(a.clone(), Box::new(b))).collect(),
            Formula::And(v) => v.iter().flat_map(parts).collect(),
            f => vec![f.clone()],
        }
    }
    if !matches!(f, Formula::Quant { exists: false, .. }) {
        return None;
    }
    let v = parts(f);
    (v.len() > 1).then_some(Formula::And(v))
}

/// $\forall a,b,c>0\,(a+b>c\land b+c>a\land c+a>b\Rightarrow\varphi)$ の 3 辺を、正の数 3 つの和に。$x=\frac{b+c-a}2$ などは 1 対 1 なので、同じ真偽
pub(super) fn sides(f: &Formula, _: &Params) -> Option<Formula> {
    let page = super::weighted::read(f)?;
    let positive = |r: &Option<SetE>| matches!(r, Some(SetE::Interval { lo: Expr::Num(lo), hi, lo_open: true, .. }) if *lo == 0.0 && hi.infinity_sign() == Some(1));
    let names: Vec<String> = page.letters.iter().filter(|l| positive(&l.1)).map(|l| l.0.clone()).collect();
    let all: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
    // 条件が p + q > r か（順は問わない）。r の番号
    let longest = |g: &Formula, t: &[&String; 3]| -> Option<usize> {
        let Formula::Chain(c) = g else { return None };
        let ([l, r], [rel]) = (&c.exprs[..], &c.rels[..]) else { return None };
        let gap = match rel {
            crate::parser::Rel::Gt => crate::diff::sub(l.clone(), r.clone()),
            crate::parser::Rel::Lt => crate::diff::sub(r.clone(), l.clone()),
            _ => return None,
        };
        let p = super::weighted::fraction(&gap, &all)?;
        (0..3).find(|&k| {
            let want = (0..3).fold(Expr::Num(0.0), |e, j| {
                let v = Expr::Var(t[j].clone());
                if j == k { crate::diff::sub(e, v) } else { crate::diff::add(e, v) }
            });
            super::weighted::fraction(&want, &all).is_some_and(|w| w.num == p.num && p.den.as_constant().is_some_and(|c| c == crate::exact::num::Rat::ONE))
        })
    };
    let n = names.len();
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let t = [&names[i], &names[j], &names[k]];
                let found: Vec<Option<usize>> = page.given.iter().map(|g| longest(g, &t)).collect();
                if !(0..3).all(|v| found.contains(&Some(v))) {
                    continue;
                }
                let new: Vec<String> = t.iter().map(|v| format!("{v}'")).collect();
                let put = |f: &Formula| {
                    crate::logic::substitute(f, &|v: &str| {
                        let at = t.iter().position(|n| *n == v)?;
                        let own: Vec<Expr> = (0..3).filter(|m| *m != at).map(|m| Expr::Var(new[m].clone())).collect();
                        Some(crate::diff::add(own[0].clone(), own[1].clone()))
                    })
                };
                let out = super::weighted::Page {
                    letters: page.letters.iter().map(|(v, r)| (t.iter().position(|n| *n == v).map_or_else(|| v.clone(), |at| new[at].clone()), r.clone())).collect(),
                    given: page.given.iter().zip(&found).filter(|(_, f)| f.is_none()).map(|(g, _)| put(g)).collect(),
                    core: put(&page.core),
                };
                return Some(out.back());
            }
        }
    }
    None
}

/// 足し算・引き算・符号だけで `v` を含むか
fn linear(e: &Expr, v: &str) -> bool {
    use crate::parser::BinOp;
    match e {
        _ if !e.uses_var(v) => true,
        Expr::Var(_) => true,
        Expr::Neg(a) => linear(a, v),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => linear(a, v) && linear(b, v),
        _ => false,
    }
}

/// 実数の全体を動く文字を、符号ごとに分けた 3 つの文
pub(super) fn signs(f: &Formula) -> Option<[Formula; 3]> {
    let hit = std::cell::Cell::new((false, false));
    let _ = f.rewrite_exprs(&|e| {
        let (a, b) = hit.get();
        hit.set((a || hollow(e), b || matches!(e, Expr::Call(Func::Abs, _))));
        None
    });
    // 関数の行の中の絶対値も
    let absolute = hit.get().1 || crate::expand::reaches(f, &|shown| shown.contains("Call(Abs,"));
    if !hit.get().0 || !absolute {
        return None;
    }
    fn split(f: &Formula, side: usize) -> Option<Formula> {
        let Formula::Quant { exists: false, var, range, body } = f else { return None };
        let free = matches!(range.as_deref(), None | Some(SetE::Numbers('ℝ')));
        if !free {
            return Some(Formula::Quant { exists: false, var: var.clone(), range: range.clone(), body: Box::new(split(body, side)?) });
        }
        let far = |v: f64| Expr::Num(v);
        // 分けた側では、|x| は x か −x
        let signed = |minus: bool| {
            Box::new(super::induction::unfolded(body).rewrite_exprs(&|e| match e {
                Expr::Call(Func::Abs, v) if v[0] == Expr::Var(var.clone()) => Some(if minus { crate::diff::neg(v[0].clone()) } else { v[0].clone() }),
                _ => None,
            }))
        };
        let part = |lo: Expr, hi: Expr| Some(Box::new(SetE::Interval { lo, hi, lo_open: true, hi_open: true }));
        let again = |range| Formula::Quant { exists: false, var: var.clone(), range, body: signed(side == 1) };
        Some(match side {
            0 => again(part(far(0.0), far(f64::INFINITY))),
            1 => again(part(Expr::Neg(Box::new(far(f64::INFINITY))), far(0.0))),
            _ => super::fill(body, var, &far(0.0)),
        })
    }
    Some([split(f, 0)?, split(f, 1)?, split(f, 2)?])
}

/// 量化した座標での偏微分 $u_x$（$u(x,y)$ の行があるとき）を、微分した式に
pub(crate) fn partials(f: &Formula, params: &Params) -> Formula {
    let defs = crate::expand::current_defs();
    f.rewrite_exprs(&|e| {
        let Expr::Index { name, index } = e else { return None };
        let by = crate::expand::partial_subscript(index)?;
        let Some(Def::Function { args, .. }) = defs.get(name) else { return None };
        if !by.iter().all(|v| args.iter().any(|a| a == v)) {
            return None;
        }
        crate::expand::expand(e, params).ok().or_else(|| {
            // 実部・虚部で決めた関数は、値の形 u_x(x,y) で
            let [v] = by.as_slice() else { return None };
            let own = args.iter().map(|a| Expr::Var(a.clone()));
            Some(Expr::Op { op: crate::parser::INDEXED.into(), args: [Expr::Var(name.clone()), Expr::Var((*v).into())].into_iter().chain(own).collect() })
        })
    })
}
