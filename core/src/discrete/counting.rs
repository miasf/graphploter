//! 二項係数・順列の数・階乗の、文字のままの等式 $\binom nr=\binom n{n-r}$・$\binom nr=\binom{n-1}{r-1}+\binom{n-1}r$・${}_nP_r=\frac{n!}{(n-r)!}$ の行。
//!
//! 文字は整数で、出てくる $\binom ab$・${}_aP_b$ がどれも $0\le b\le a$、階乗の引数が $0$ 以上の範囲だけを言う（範囲の外の決め方は、本によって違う）。
//!
//! 1. 範囲の中の小さい整数を全部入れて比べる。違えば、それを反例に「偽」
//! 2. $\binom ab=\frac{\Gamma(a+1)}{\Gamma(b+1)\Gamma(a-b+1)}$ に直した差が、式の計算だけで 0 になれば「真」
//! 3. どちらでもなければ「調べた何組では成り立つ」

use num_complex::Complex64 as C;

use super::letters::vanishes;
use super::shown;
use crate::eval::Params;
use crate::exact::term::{add, call, mul, neg, pow, Term};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::scene::Scene;
use crate::views::{Row, Shaped};

/// 文字の入った二項係数・順列の数があるか
pub(crate) fn counts(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        if let Expr::Call(Func::NCr | Func::NPr, v) = x {
            found.set(found.get() || v.iter().any(|a| !matches!(a, Expr::Num(_))));
        }
        None
    });
    found.get()
}

/// 0 以上でなければならない式（$\binom ab$ の $b$ と $a-b$、$\Gamma(a)$ の $a-1$）
pub(crate) fn needs(e: &Expr) -> Vec<Expr> {
    let out = std::cell::RefCell::new(Vec::new());
    let minus = |a: &Expr, b: Expr| Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b));
    let _ = e.rewrite(&|x| {
        if let Expr::Call(f, v) = x {
            match (f, v.as_slice()) {
                (Func::NCr | Func::NPr, [a, b]) => out.borrow_mut().extend([b.clone(), minus(a, b.clone())]),
                (Func::Gamma, [a]) => out.borrow_mut().push(minus(a, Expr::Num(1.0))),
                _ => {}
            }
        }
        None
    });
    out.into_inner()
}

/// 二項係数・順列の数をガンマ関数に
fn gammas(t: &Term) -> Term {
    let each = |v: &[Term]| v.iter().map(gammas).collect::<Vec<_>>();
    let next = |t: Term| call(Func::Gamma, vec![crate::exact::commands::expand(&add(vec![t, Term::int(1)]))]);
    let under = |v: Vec<Term>| pow(mul(v), Term::int(-1));
    match t {
        Term::Fn(f @ (Func::NCr | Func::NPr), v) if v.len() == 2 => {
            let (a, b) = (gammas(&v[0]), gammas(&v[1]));
            // 下の数が決まった $\binom aj=\frac{a(a-1)\cdots(a-j+1)}{j!}$ は、a の多項式
            if let Some(j) = b.as_rat().and_then(crate::exact::num::as_int).and_then(|j| i64::try_from(&j).ok()).filter(|j| (0..=400).contains(j) && !a.is_number()) {
                let down = (0..j).map(|i| add(vec![a.clone(), Term::int(-i)])).chain(if *f == Func::NCr { Some(under(vec![call(Func::Gamma, vec![Term::int(j + 1)])])) } else { None });
                return mul(down.collect());
            }
            let rest = next(add(vec![a.clone(), neg(b.clone())]));
            mul(vec![next(a), under(if *f == Func::NCr { vec![next(b), rest] } else { vec![rest] })])
        }
        Term::Fn(f, v) => call(*f, each(v)),
        Term::Add(v) => add(each(v)),
        Term::Mul(v) => mul(each(v)),
        Term::Pow(b, e) => pow(gammas(b), gammas(e)),
        other => other.clone(),
    }
}

/// 文字が 1 つだけの有理式が、式として 0 か。有理式でなければ None
fn one_letter_zero(t: &Term) -> Option<bool> {
    let mut names = Vec::new();
    crate::exact::solve::collect_syms(t, &mut names);
    names.sort();
    names.dedup();
    let [x] = names.as_slice() else { return None };
    crate::exact::poly::to_rational(t, x).map(|(n, _)| n.is_zero())
}

pub(crate) fn proved(a: &Expr, b: &Expr, free: &[String], params: &Params) -> bool {
    let defs = crate::expand::current_defs();
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || {
        let side = |e: &Expr| {
            let mut c = crate::exact::convert::Converter::new(&defs, params);
            c.with_letters(free, free, e).ok().filter(|t| !t.has_division_by_zero())
        };
        let (Some(p), Some(q)) = (side(a), side(b)) else { return false };
        let gap = gammas(&add(vec![p, neg(q)]));
        // 文字 1 つの有理式なら、分子の多項式を計算するだけで決まる（$\binom{n+1}{20}$ を展開すると、項が何万にもなる）
        if let Some(zero) = one_letter_zero(&crate::exact::finite_prod::common_gamma(&gap)) {
            return zero;
        }
        // パスカルの式は、項ごとの分母 r・n − r を払ってから
        vanishes(&gap, free) || super::letters::cleared(&crate::exact::commands::expand(&crate::exact::finite_prod::common_gamma(&gap)))
    })
    .0
}

/// 等式の行。文字が 2 つ以上で、どの文字も全部の辺にあるときだけ（$\binom nr=10$ は、値を決める式）
pub(super) fn identity(row: &Row, sides: &[Expr], free: &[String]) -> Option<Shaped> {
    if let ([n], true) = (free, sides.iter().any(counts)) {
        // 文字 1 つの $\binom n2=10$ は、値を決める式。両辺が同じ式のときだけ答える
        let same = n.chars().count() == 1 && sides.len() > 1 && sides.iter().all(|e| e.uses_var(n)) && sides.windows(2).all(|p| proved(&p[0], &p[1], free, row.params));
        return same.then(|| Shaped::Scene(Scene::new(format!("成り立つ（真）。どの整数 {} でも（二項係数の下の数が 0 以上・上の数以下、階乗の中が 0 以上の範囲で。両辺を階乗に直した式が同じ）", crate::expand::screen_name(n)))));
    }
    if !(2..=4).contains(&free.len()) || !sides.iter().any(counts) || !free.iter().all(|n| sides.iter().all(|e| e.uses_var(n))) {
        return None;
    }
    if free.iter().any(|n| n.chars().count() != 1) {
        return None;
    }
    let conditions: Vec<Expr> = sides.iter().flat_map(needs).collect();
    let title = |n: &String| crate::expand::screen_name(n).to_string();
    // 0 から順に。文字 2 つなら 0〜11、3 つなら 0〜6、4 つなら 0〜4
    let most = [12usize, 7, 5][free.len() - 2];
    let mut good = 0;
    for k in 0..most.pow(free.len() as u32) {
        let mut own = row.params.clone();
        let at: Vec<(&String, usize)> = free.iter().enumerate().map(|(i, n)| (n, k / most.pow(i as u32) % most)).collect();
        own.extend(at.iter().map(|(n, v)| ((*n).clone(), C::new(*v as f64, 0.0))));
        let value = |e: &Expr| super::complex_letters::value(e, &own).map(|v| v.0);
        if !conditions.iter().all(|e| value(e).is_some_and(|v| v.im == 0.0 && v.re >= 0.0 && v.re.fract() == 0.0)) {
            continue;
        }
        let Some(values) = sides.iter().map(value).collect::<Option<Vec<C>>>() else { continue };
        if let Some(p) = values.windows(2).find(|p| (p[0] - p[1]).norm() > 1e-9 * p[0].norm().max(p[1].norm()).max(1.0)) {
            let when = at.iter().map(|(n, v)| format!("{} = {v}", title(n))).collect::<Vec<_>>().join("、");
            crate::views::note_sliders(row.source, row.params);
            return Some(Shaped::Scene(Scene::new(format!("成り立たない（偽）。反例: {when} のとき、左辺 {}・右辺 {}", shown(p[0].re), shown(p[1].re)))));
        }
        good += 1;
    }
    if good == 0 {
        return None;
    }
    crate::views::note_sliders(row.source, row.params);
    let names = free.iter().map(title).collect::<Vec<_>>().join("、");
    Some(Shaped::Scene(Scene::new(if sides.windows(2).all(|p| proved(&p[0], &p[1], free, row.params)) {
        format!("成り立つ（真）。どの整数 {names} でも（二項係数の下の数が 0 以上・上の数以下、階乗の中が 0 以上の範囲で。両辺を階乗に直した式が同じ）")
    } else {
        format!("調べた {good} 組の値では成り立つ（すべてで成り立つかは決められません）")
    })))
}
