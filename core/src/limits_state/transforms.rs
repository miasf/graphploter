//! 文字の残る広義積分の等式 $\int_{-\infty}^{\infty}e^{-x^2}e^{-ikx}dx=\sqrt\pi\,e^{-k^2/4}$ を、文字のまま計算して比べる（文書 44 の CN5。
//! 計算は [`crate::exact::fourier`]）。文字は実数で、いくつあってもよい。積分 1 つに、掛け算・足し算の付いた形も受ける

use super::{apart, eval, say};
use crate::eval::Params;
use crate::exact::assume::{refine, Assumptions, Props};
use crate::exact::commands::expand;
use crate::exact::convert::Converter;
use crate::exact::diff::subst;
use crate::exact::fourier;
use crate::exact::limit::Point;
use crate::exact::term::{has_i, pow, sub, Term};
use crate::exact::{ball, num};
use crate::functions::Func;
use crate::parser::{Chain, Expr, Rel};
use std::cell::RefCell;

/// 積分の値の代わりに置く名前
const HOLE: &str = "#J";

/// 式の中の、∞ までの積分 1 つを取り出し、そこを [`HOLE`] にした式
fn hollow(e: &Expr) -> (Expr, Vec<Expr>) {
    let found = RefCell::new(Vec::new());
    let new = e.rewrite(&|x| match x {
        Expr::Binder { op, args, .. } if op == "int" && args.len() == 2 && args.iter().any(|a| a.infinity_sign().is_some()) => {
            found.borrow_mut().push(x.clone());
            Some(Expr::Var(HOLE.into()))
        }
        _ => None,
    });
    (new, found.into_inner())
}

/// 条件 $q\,a>0$ の、$q$ を除いた形（$2a>0$ は $a>0$）
fn plain(t: &Term) -> Term {
    let (q, core) = crate::exact::term::split_coeff(t);
    if num::sign(&q) < 0 { crate::exact::term::neg(core) } else { core }
}

fn condition(t: &Term) -> String {
    match t {
        // −a > 0
        Term::Mul(v) if matches!(v.as_slice(), [q, Term::Sym(_)] if q.as_rat().is_some_and(|q| num::sign(q) < 0)) => format!("{} < 0", say::term(&v[1])),
        // n + 1 > 0 は n > −1
        Term::Add(v) => {
            let (fixed, rest): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(Term::is_number);
            match rest.as_slice() {
                [n @ Term::Sym(_)] => format!("{} > {}", say::term(n), say::term(&expand(&crate::exact::term::neg(crate::exact::term::add(fixed))))),
                _ => format!("{} > 0", say::term(t)),
            }
        }
        t => format!("{} > 0", say::term(t)),
    }
}

/// 正の数の積の根号を分ける（$(2\pi)^{-1/2}=2^{-1/2}\pi^{-1/2}$）
fn split_roots(t: &Term) -> Term {
    use crate::exact::term::{add, is_positive_number, mul};
    match t {
        Term::Add(v) => add(v.iter().map(split_roots).collect()),
        Term::Mul(v) => mul(v.iter().map(split_roots).collect()),
        Term::Pow(b, e) => match &**b {
            Term::Mul(v) if e.as_rat().is_some() && v.iter().all(is_positive_number) => mul(v.iter().map(|b| pow(b.clone(), (**e).clone())).collect()),
            b => pow(split_roots(b), (**e).clone()),
        },
        t => t.clone(),
    }
}

/// 値だけの行の、文字のままの値と条件の文（「b > 0 のとき √π·…」）。1 つの積分に、掛け算・足し算の付いた形も
pub(super) fn told(e: &Expr, letters: &[String], params: &Params) -> Option<String> {
    let (outer, found) = hollow(e);
    let [Expr::Binder { var, args, body, .. }] = found.as_slice() else { return None };
    if letters.contains(var) || eval::endless(&outer) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut c = Converter::new(&defs, params);
    let mut end = |e: &Expr| match e.infinity_sign() {
        Some(1) => Some(Point::PlusInf),
        Some(_) => Some(Point::MinusInf),
        None => c.with_letters(letters, &[], e).ok().map(Point::Finite),
    };
    let (a, b) = (end(&args[0])?, end(&args[1])?);
    let inside: Vec<String> = letters.iter().cloned().chain([var.clone()]).collect();
    let f = c.with_letters(&inside, &[], body).ok()?;
    let real = inside.iter().fold(Assumptions::new(), |a, n| a.with(n, Props::REAL));
    let waved = fourier::waved_top(&f, var, &real);
    let found = match &waved {
        Some(_) => fourier::waved_closed(&f, var, &a, &b, &real)?,
        None => fourier::closed(&f, var, &a, &b, &real)?,
    };
    let outer = c.with_letters(&letters.iter().cloned().chain([HOLE.to_string()]).collect::<Vec<_>>(), &[], &outer).ok()?;
    let value = subst(&outer, HOLE, &found.value);
    if value.has_division_by_zero() {
        return None;
    }
    let mut conds: Vec<String> = Vec::new();
    for t in &found.positive {
        let t = condition(&plain(t));
        if !conds.contains(&t) {
            conds.push(t);
        }
    }
    conds.extend(found.nonzero.iter().map(|t| format!("{} ≠ 0", say::term(&crate::exact::term::split_coeff(t).1))));
    let value = say::term(&value);
    if value.contains(['@', '{', '#']) {
        return None;
    }
    // 肩の係数が正なら振れ幅が限りなく大きくなり、0 なら、余弦は 0 に近づかない（正弦は、角が 0 なら中身がいつも 0 なので言わない）
    fn cosines(t: &Term) -> bool {
        match t {
            Term::Fn(Func::Cos, v) => !matches!(&v[0], Term::Add(_)),
            Term::Fn(..) => false,
            Term::Add(v) | Term::Mul(v) => v.iter().all(cosines),
            Term::Pow(b, e) => cosines(b) && cosines(e),
            _ => true,
        }
    }
    let rest = match (&waved, found.positive.as_slice()) {
        (Some(_), [Term::Sym(n)]) if cosines(&f) => format!("、{} ≤ 0 では発散", say::term(&Term::Sym(n.clone()))),
        _ => String::new(),
    };
    Some(match conds.join("、").as_str() {
        "" => format!("どの実数 {} でも {value}", letters.iter().map(|n| crate::expand::screen_name(n).to_string()).collect::<Vec<_>>().join("、")),
        c => format!("{c} のとき {value}{rest}"),
    })
}

/// 等式の答えの文（決められなければ None）
pub(super) fn answer(chain: &Chain, letters: &[String], params: &Params) -> Option<String> {
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    let ((l, in_l), (r, in_r)) = (hollow(l), hollow(r));
    let all: Vec<Expr> = in_l.into_iter().chain(in_r).collect();
    let [Expr::Binder { var, args, body, .. }] = all.as_slice() else { return None };
    if letters.contains(var) || [&l, &r].iter().any(|e| eval::endless(e)) {
        return None;
    }
    let end = |c: &mut Converter, e: &Expr| match e.infinity_sign() {
        Some(1) => Some(Point::PlusInf),
        Some(_) => Some(Point::MinusInf),
        None => c.with_letters(letters, &[], e).ok().map(Point::Finite),
    };
    let defs = crate::expand::current_defs();
    let mut c = Converter::new(&defs, params);
    let (a, b) = (end(&mut c, &args[0])?, end(&mut c, &args[1])?);
    let inside: Vec<String> = letters.iter().cloned().chain([var.clone()]).collect();
    let f = c.with_letters(&inside, &[], body).ok()?;
    let real = inside.iter().fold(Assumptions::new(), |a, n| a.with(n, Props::REAL));
    let found = fourier::closed(&f, var, &a, &b, &real)?;
    // 1/σ² > 0 は、値があればいつも
    let even = |t: &Term| matches!(t, Term::Pow(b, e) if matches!(**b, Term::Sym(_)) && e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok()).is_some_and(|k| k % 2 == 0));
    let positive: Vec<Term> = found.positive.iter().map(plain).filter(|t| !even(t)).collect();
    let outer: Vec<String> = letters.iter().cloned().chain([HOLE.to_string()]).collect();
    let mut side = |e: &Expr| c.with_letters(&outer, &[], e).ok().map(|t| subst(&t, HOLE, &found.value)).filter(|t| !t.has_division_by_zero());
    let (p, q) = (side(&l)?, side(&r)?);
    let gap = sub(p.clone(), q.clone());

    // どの文字が正なら成り立つか。条件の文字は始めから正で、正と仮定する文字の少ない順に試す（$\sqrt{\sigma^2}=\sigma$ は σ > 0 のときだけ）
    let given: Vec<&String> = positive.iter().filter_map(|t| if let Term::Sym(n) = t { letters.iter().find(|l| *l == n) } else { None }).collect();
    let open: Vec<&String> = letters.iter().filter(|n| !given.contains(n)).collect();
    let mut choices: Vec<u32> = (0..1u32 << open.len()).collect();
    choices.sort_by_key(|m| m.count_ones());
    let proved = choices.into_iter().find_map(|m| {
        let extra: Vec<&String> = open.iter().enumerate().filter(|(k, _)| m >> k & 1 == 1).map(|(_, n)| *n).collect();
        // 正の文字は a = r² と置いて、根号を開く
        let mut rooted = gap.clone();
        let mut asm = letters.iter().fold(Assumptions::new(), |a, n| a.with(n, Props::REAL));
        let mut names = letters.to_vec();
        for n in given.iter().chain(&extra) {
            let r = format!("#r{n}");
            rooted = subst(&rooted, n, &pow(Term::Sym(r.as_str().into()), Term::int(2)));
            asm = asm.with(&r, Props::POSITIVE);
            names.push(r);
        }
        let zero = |t: &Term| crate::discrete::letters::vanishes(t, &names) || crate::discrete::letters::cleared(t);
        ((m == 0 && zero(&gap)) || zero(&expand(&split_roots(&refine(&rooted, &asm))))).then_some(extra)
    });
    if let Some(extra) = proved {
        let show = |n: &String| crate::expand::screen_name(n).to_string();
        // 正と分かった文字は、0 でないことも済み
        let apart_from: Vec<String> = found.nonzero.iter().map(|t| crate::exact::term::split_coeff(t).1).filter(|t| !matches!(t, Term::Sym(n) if extra.iter().chain(&given).any(|m| *m == n))).map(|t| format!("{} ≠ 0", say::term(&t))).collect();
        let mut out = match positive.iter().map(condition).chain(extra.iter().map(|n| format!("{} > 0", show(n)))).chain(apart_from).collect::<Vec<_>>().join("、").as_str() {
            "" => format!("成り立つ（真）。両辺が決まるどの実数 {} でも", letters.iter().map(show).collect::<Vec<_>>().join("、")),
            c => format!("{c} のとき成り立つ（真）"),
        };
        if !positive.is_empty() {
            out += &format!("。{} は、積分が収束するための条件", positive.iter().map(condition).collect::<Vec<_>>().join("、"));
        }
        return Some(out + "（積分を文字のまま計算した式が、もう片方と同じ）");
    }
    // 収束する範囲の数を入れて、両辺がはっきり違えば偽
    const TRIES: [(i64, u64); 6] = [(1, 1), (2, 1), (1, 2), (3, 1), (-1, 1), (5, 2)];
    for k in 0..TRIES.len().pow(2) {
        let at: Vec<(&String, Term)> = letters
            .iter()
            .enumerate()
            .map(|(j, n)| {
                let (a, b) = TRIES[(k / if j % 2 == 0 { 1 } else { TRIES.len() } + j / 2) % TRIES.len()];
                (n, Term::rat(a, b))
            })
            .collect();
        let put = |t: &Term| at.iter().fold(t.clone(), |t, (n, v)| subst(&t, n, v));
        let holds = positive.iter().all(|t| ball::value(&put(t), 64).is_ok_and(|v| v.is_real() && !v.contains_zero() && v.to_f64().0 > 0.0))
            && found.nonzero.iter().all(|t| ball::value(&put(t), 64).is_ok_and(|v| !v.contains_zero()));
        let (x, y) = (put(&p), put(&q));
        if !holds || !x.is_number() || !y.is_number() || x.has_division_by_zero() || y.has_division_by_zero() {
            continue;
        }
        if apart(&sub(x.clone(), y.clone())).is_some() {
            let shown = |t: &Term| {
                let v = ball::value(t, 64).map(|v| v.to_f64()).unwrap_or((f64::NAN, f64::NAN));
                if has_i(t) && v.1.abs() > 1e-12 { crate::discrete::complex_text(num_complex::Complex64::new(v.0, v.1)) } else { super::number(t) }
            };
            let place = at.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), say::term(v))).collect::<Vec<_>>().join("、");
            return Some(format!("成り立たない（偽）。反例: {place}（左 {}、右 {}）", shown(&x), shown(&y)));
        }
    }
    None
}
