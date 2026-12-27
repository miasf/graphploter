//! 決めていない整数 $n,k$ の、1 の $n$ 乗根の上の和 $\sum_{z^n=1}z^k$ の条件つきの答え: $n\mid k$ なら $n$、そうでなければ $0$。
//!
//! $z=e^{2\pi ij/n}$ を入れた等比級数で、公比 $e^{2\pi ik/n}$ が 1 になるのは $n\mid k$ のときだけ。中身は $c\,z^e$（$e$ は整数の文字の式、
//! $c$ は $z$ を含まない式）1 つの形だけを受ける。根を番号で書いた $\sum_{j=0}^{n-1}e^{2\pi ijk/n}$ も同じ（[`powers`]）。等式の行は、もう片側が $n\mid k$ で分けた場合分けのときに、場合ごとに比べる

use super::say;
use crate::equation::Plot;
use crate::eval::Params;
use crate::exact::assume::Props;
use crate::exact::commands::expand;
use crate::exact::convert::Converter;
use crate::exact::diff::subst;
use crate::exact::integrate::has;
use crate::exact::term::{add, mul, sub, Term};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};

/// $\sum_{z^n=1}cz^e$
struct Sum {
    n: Expr,
    e: Term,
    /// $c$
    front: Term,
}

/// `@sumset(z; z^n=1) 中身` の、文字と根の数と中身
fn shape(e: &Expr) -> Option<(&str, &Expr, &Expr)> {
    let Expr::Op { op, args } = e else { return None };
    let ("sumset", [Expr::Var(z), Expr::Cond(cond), body]) = (op.as_str(), args.as_slice()) else { return None };
    let Formula::Chain(Chain { exprs, rels, .. }) = &**cond else { return None };
    match (exprs.as_slice(), rels.as_slice()) {
        ([Expr::Bin(BinOp::Pow, base, n), Expr::Num(1.0)], [Rel::Eq]) if matches!(&**base, Expr::Var(v) if v == z) && !n.uses_var(z) => Some((z, n, body)),
        _ => None,
    }
}

/// 根を番号で書いた和 $\sum_{j=0}^{n-1}$・$\sum_{j=1}^n$ の、番号・n・中身
fn numbered(e: &Expr) -> Option<(&str, &Expr, &Expr)> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let ("sum", [Expr::Num(lo), hi]) = (op.as_str(), args.as_slice()) else { return None };
    let n = match hi {
        Expr::Bin(BinOp::Sub, n, one) if *lo == 0.0 && matches!(**one, Expr::Num(v) if v == 1.0) => &**n,
        n if *lo == 1.0 => n,
        _ => return None,
    };
    matches!(n, Expr::Var(_)).then_some((var, n, body))
}

/// $c\,e^{2\pi ije/n}$ の c と e
fn powers(e: &Expr, letters: &[String], params: &Params) -> Option<Sum> {
    use crate::exact::term::{pow, Atom};
    let (j, n, body) = numbered(e)?;
    let Expr::Var(name) = n else { return None };
    let defs = crate::expand::current_defs();
    let mut c = Converter::new(&defs, params);
    let all: Vec<String> = letters.iter().cloned().chain([j.to_string()]).collect();
    let t = expand(&c.with_letters(&all, &all, body).ok()?);
    let (mut front, mut exponent) = (Vec::new(), Vec::new());
    for f in if let Term::Mul(v) = &t { v.clone() } else { vec![t.clone()] } {
        match &f {
            f if !has(f, j) => front.push(f.clone()),
            Term::Pow(b, x) if **b == Term::Atom(Atom::E) => exponent.push((**x).clone()),
            _ => return None,
        }
    }
    let turn = mul(vec![Term::int(2), Term::Atom(Atom::Pi), Term::Atom(Atom::I), Term::Sym(j.into())]);
    let e = expand(&mul(vec![add(exponent), Term::Sym(name.clone()), pow(turn, Term::int(-1))]));
    (!has(&e, j) && whole(&e, letters)).then(|| Sum { n: n.clone(), e, front: mul(front) })
}

fn letters_of(e: &Expr) -> Option<Vec<String>> {
    let (z, n, body) = shape(e).or_else(|| numbered(e))?;
    let mut out: Vec<String> = Vec::new();
    for v in super::row::free(n).into_iter().chain(super::row::free(body)) {
        if v != z && !out.contains(&v) {
            out.push(v);
        }
    }
    Some(out)
}

fn read(e: &Expr, letters: &[String], params: &Params) -> Option<Sum> {
    let Some((z, n, body)) = shape(e) else { return powers(e, letters, params) };
    let defs = crate::expand::current_defs();
    let mut c = Converter::new(&defs, params);
    // 根の数は、文字 1 つ
    if !matches!(n, Expr::Var(_)) {
        return None;
    }
    let old = c.hold(z, Term::Sym(z.into()), Props::NONE);
    let t = c.with_letters(letters, letters, body);
    c.release(z, old);
    let t = expand(&t.ok()?);
    let (mut front, mut power) = (Vec::new(), Vec::new());
    for f in if let Term::Mul(v) = &t { v.clone() } else { vec![t.clone()] } {
        match &f {
            f if !has(f, z) => front.push(f.clone()),
            Term::Sym(_) => power.push(Term::one()),
            Term::Pow(b, k) if **b == Term::Sym(z.into()) && !has(k, z) => power.push((**k).clone()),
            _ => return None,
        }
    }
    let e = expand(&add(power));
    // 指数は、文字に整数を入れればいつも整数になる式だけ
    whole(&e, letters).then(|| Sum { n: n.clone(), e, front: mul(front) })
}

/// 整数の係数の、文字の多項式か
fn whole(t: &Term, letters: &[String]) -> bool {
    match t {
        Term::Num(q) => crate::exact::num::as_int(q).is_some(),
        Term::Sym(n) => letters.contains(n),
        Term::Add(v) | Term::Mul(v) => v.iter().all(|t| whole(t, letters)),
        Term::Pow(b, e) => whole(b, letters) && e.as_rat().and_then(crate::exact::num::as_int).is_some_and(|k| k >= crate::exact::num::Int::ZERO),
        _ => false,
    }
}

impl Sum {
    fn name(&self) -> String {
        if let Expr::Var(n) = &self.n { n.clone() } else { String::new() }
    }

    /// $n\mid e$ のときの値
    fn value(&self) -> Term {
        mul(vec![Term::Sym(self.name()), self.front.clone()])
    }

    fn told(&self) -> String {
        let (n, v) = (crate::expand::screen_name(&self.name()), say::term(&self.value()));
        let e = say::term(&self.e);
        if self.e.is_zero() {
            return format!("1 以上のどの整数 {n} でも {v}");
        }
        if self.e == Term::one() || self.e == Term::int(-1) {
            return format!("{n} = 1 のとき {}、{n} ≥ 2 の整数なら 0", say::term(&subst(&self.value(), &self.name(), &Term::one())));
        }
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(&self.e, &mut names);
        let e = if e.contains(' ') { format!("({e})") } else { e };
        let others = if names.is_empty() { String::new() } else { format!("、{} は整数", names.iter().map(|n| crate::expand::screen_name(n).to_string()).collect::<Vec<_>>().join("、")) };
        format!("{n} ∣ {e}（{n} が {e} を割り切る）のとき {v}、割り切らないとき 0（{n} は 1 以上の整数{others}）")
    }
}

/// 条件が「$n\mid k$ か」と「$k=0$ か」だけで決まる形か（剰余 mod(k,n) と 0 の比べ、n・k と 0 の比べの組み合わせ）
fn divisibility(f: &Formula, n: &Expr, k: &Expr) -> bool {
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    let left = |e: &Expr| e == n || e == k || matches!(e, Expr::Call(Func::Mod, a) if matches!(a.as_slice(), [a, b] if a == k && b == n));
    let pair = |a: &Expr, b: &Expr| left(a) && zero(b) || zero(a) && left(b);
    match f {
        Formula::True | Formula::False => true,
        Formula::Chain(c) => matches!((c.exprs.as_slice(), c.rels.as_slice()), ([a, b], [Rel::Eq]) if pair(a, b)),
        Formula::Ne(a, b) => pair(a, b),
        Formula::Not(a) => divisibility(a, n, k),
        Formula::And(v) | Formula::Or(v) => v.iter().all(|f| divisibility(f, n, k)),
        _ => false,
    }
}

/// 等式の行の答え
fn claimed(chain: &Chain, letters: &[String], params: &Params) -> Option<String> {
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    let sums = |e: &Expr| shape(e).is_some() || numbered(e).is_some();
    let (sum, other, swapped) = match (sums(l), sums(r)) {
        (true, false) => (read(l, letters, params)?, r, false),
        (false, true) => (read(r, letters, params)?, l, true),
        _ => return None,
    };
    let Expr::Op { op, args } = other else { return None };
    let Term::Sym(k) = &sum.e else { return None };
    let (n, k) = (sum.name(), k.clone());
    if op != "cases" || n == k {
        return None;
    }
    let (en, ek) = (Expr::Var(n.clone()), Expr::Var(k.clone()));
    let defs = crate::expand::current_defs();
    let mut c = Converter::new(&defs, params);
    // 割り切る・割り切らない・k = 0 の 3 つで、条件の全部が決まる
    for (a, b) in [(3, 6), (3, 4), (3, 0)] {
        let divides = b % a == 0;
        let olds = [(&n, a), (&k, b)].map(|(name, v)| (name, c.hold(name, Term::int(v), Props::NONE)));
        let mut chosen = None;
        for case in args {
            let Expr::Op { op, args } = case else { return None };
            let (value, conds) = args.split_first().filter(|_| op == "case")?;
            let mut all = true;
            for cond in conds {
                let ok = match cond {
                    Expr::Cond(f) => divisibility(f, &en, &ek),
                    Expr::Op { op, args } if op == "rel:=" => matches!(args.as_slice(), [x, y] if divisibility(&Formula::Chain(Chain { exprs: vec![x.clone(), y.clone()], rels: vec![Rel::Eq], pos: vec![0, 0] }), &en, &ek)),
                    _ => false,
                };
                if !ok {
                    return None;
                }
                all &= c.condition(cond).ok()??;
            }
            if all {
                chosen = Some(value.clone());
                break;
            }
        }
        for (name, old) in olds.into_iter().rev() {
            c.release(name, old);
        }
        let Some(value) = chosen else { continue };
        let (f, g) = (if divides { sum.value() } else { Term::zero() }, c.with_letters(letters, letters, &value).ok()?);
        let d = expand(&sub(f.clone(), g.clone()));
        let at = |t: &Term| subst(&subst(t, &n, &Term::int(a)), &k, &Term::int(b));
        if d.is_zero() || b == 0 && expand(&subst(&d, &k, &Term::zero())).is_zero() {
            continue;
        }
        let (x, y) = (at(&f), at(&g));
        if super::same_value(&x, &y)? {
            return None;
        }
        let (x, y) = if swapped { (y, x) } else { (x, y) };
        let show = crate::expand::screen_name;
        return Some(format!("成り立たない（偽）。反例: {} = {a}、{} = {b}（左 {}、右 {}）", show(&n), show(&k), say::term(&x), say::term(&y)));
    }
    Some(format!("成り立つ（真）。1 以上のどの整数 {} と、どの整数 {} でも（1 の {0} 乗根の等比級数）", crate::expand::screen_name(&n), crate::expand::screen_name(&k)))
}

/// 今までの道の結果 `old` に、条件つきの答えを付ける
pub(super) fn settle(source: &str, params: &Params, old: Result<Plot, String>) -> Result<Plot, String> {
    if !(source.contains("@sumset(") && source.contains(")=1)") || source.contains("@sum(") && source.contains("pi")) {
        return old;
    }
    let Ok(chains) = crate::parser::parse_system_with(source, &crate::expand::names()) else { return old };
    let [chain] = chains.as_slice() else { return old };
    let missing = |old: &Result<Plot, String>| matches!(old, Err(e) if e.contains("使えません"));
    match (chain.exprs.as_slice(), chain.rels.is_empty()) {
        ([e], true) => {
            let Some(names) = letters_of(e).filter(|n| !n.is_empty()) else { return old };
            if names.iter().any(|n| crate::expand::is_defined(n) && !params.contains_key(n)) {
                return old;
            }
            let Some(sum) = read(e, &names, params) else { return old };
            // 文字のままの条件は、スライダーの今の値の行にも添える
            match old {
                Err(e) if e.contains("使えません") => Err(format!("{e}。{}", sum.told())),
                Ok(p) => {
                    crate::expand::add_note(&sum.told());
                    Ok(p)
                }
                old => old,
            }
        }
        ([l, r], false) if missing(&old) || super::row::open(&old) => {
            let Some(names) = [l, r].into_iter().find_map(letters_of) else { return old };
            let letters: Vec<String> = names.into_iter().filter(|n| !params.contains_key(n) && !crate::expand::is_defined(n)).collect();
            match claimed(chain, &letters, params) {
                Some(kind) => {
                    crate::value::remember(Vec::new());
                    crate::expand::clear_notes();
                    crate::expand::set_kind(kind);
                    Ok(Plot::Multi(Vec::new()))
                }
                None => old,
            }
        }
        _ => old,
    }
}
