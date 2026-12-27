//! 文字で大きさや位置の変わる円の上の積分 $\oint_{\lvert z\rvert=r}\frac{dz}{z(z-1)}$ の、文字の条件つきの答え:
//! $0<r<1$ のとき $-2\pi i$、$r>1$ のとき $0$、$r=1$ は極が経路の上に乗るので値が無い。
//!
//! 1. 中身を、極の無い因子と、極 $p_j$（文字の式でもよい）の因子 $(z-p_j)^{-m_j}$ に分け、留数を文字のまま求める
//! 2. 極が円の上に乗る文字の値 $\lvert p_j-c\rvert^2=\rho^2$・半径が 0 になる値・極どうしが重なる値を**全部**境目にする
//! 3. 境目の間では中にある極が変わらないので、間の 1 つの数で中か外かを決め、留数の和を文字の式で書く。間の 2 つの数で、
//!    文字に数を入れて求めた値（[`residue::circle_contour`]）と同じことを確かめる。合わなければ何も言わない
//! 4. 境目そのものは、その値を入れて求める
//!
//! 等式の行は、片側がこの形で、もう片側が文字の式か場合分けのときに、範囲ごとに比べる

use super::cases::{self, Range};
use super::{say, State};
use crate::equation::Plot;
use crate::eval::Params;
use crate::exact::assume::{conjugate, Assumptions, Props};
use crate::exact::commands::expand;
use crate::exact::convert::Converter;
use crate::exact::definite::sort_exact;
use crate::exact::diff::{diff, subst, subst_checked};
use crate::exact::integrate::has;
use crate::exact::num;
use crate::exact::residue;
use crate::exact::term::{add, mul, neg, pow, sub, Atom, Term};
use crate::exact::{complex, poly, solve, values, Budget, Stop};
use crate::functions::Func;
use crate::parser::{Chain, Expr, Rel};
use std::cell::RefCell;

/// 積分の値の代わりに置く名前
const HOLE: &str = "#J";
/// 1 行の場合分けに使ってよい仕事の量
const WORK: u64 = 2_000_000;

fn nf(m: &str) -> Stop {
    Stop::NotFound(m.to_string())
}

/// 円の上の複素積分の節か
fn circle(e: &Expr) -> bool {
    matches!(e, Expr::Op { op, args } if op == "intset" && args.len() == 4
        && matches!(&args[1], Expr::Op { op, .. } if op == "rel:=")
        && matches!(&args[2], Expr::Op { op, .. } if op == "mode:d_z" || op.starts_with(crate::contour::INNER)))
}

/// 式の中の円の積分 1 つを取り出し、そこを [`HOLE`] にした式
fn hollow(e: &Expr) -> (Expr, Vec<Expr>) {
    let found = RefCell::new(Vec::new());
    let new = e.rewrite(&|x| {
        circle(x).then(|| {
            found.borrow_mut().push(x.clone());
            Expr::Var(HOLE.into())
        })
    });
    (new, found.into_inner())
}

/// 極の無い（全平面で正則な）式か
fn entire(t: &Term, z: &str) -> bool {
    if !has(t, z) {
        return true;
    }
    match t {
        Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|t| entire(t, z)),
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => entire(e, z),
        Term::Pow(b, e) => entire(b, z) && e.as_rat().and_then(num::as_int).is_some_and(|k| k >= num::Int::ZERO),
        Term::Fn(Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Exp, v) => v.iter().all(|t| entire(t, z)),
        _ => false,
    }
}

/// 極と位数
type Poles = Vec<(Term, usize)>;

/// 掛け算 1 つの項の、極と、極の因子を除いた残り
fn poles(t: &Term, z: &str) -> Result<(Poles, Term), Stop> {
    let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
    let (mut out, mut rest): (Poles, Vec<Term>) = (Vec::new(), Vec::new());
    for f in factors {
        if entire(&f, z) {
            rest.push(f);
            continue;
        }
        let refuse = || nf("中身の極が求められません");
        let Term::Pow(b, e) = &f else { return Err(refuse()) };
        let m = e.as_rat().and_then(num::as_int).and_then(|k| usize::try_from(-k).ok()).filter(|m| (1..=8).contains(m)).ok_or_else(refuse)?;
        let c = solve::poly_in(b, z).ok_or_else(refuse)?;
        let lead = c.last().cloned().filter(|t| t.is_number() && !t.is_zero()).ok_or_else(refuse)?;
        let roots = match c.as_slice() {
            [q, p] => vec![expand(&neg(mul(vec![q.clone(), pow(p.clone(), Term::int(-1))])))],
            _ => {
                let p = poly::to_poly(b, z).ok_or_else(refuse)?;
                complex::poly_roots(&p, &Budget::new(200_000))?.filter(|r| r.len() == c.len() - 1).ok_or_else(refuse)?
            }
        };
        rest.push(pow(lead, Term::int(-(m as i64))));
        for r in roots {
            match out.iter_mut().find(|p| sub(p.0.clone(), r.clone()).is_zero()) {
                Some(p) => p.1 += m,
                None => out.push((r, m)),
            }
        }
    }
    Ok((out, mul(rest)))
}

/// 極 `k` の留数 $\frac1{(m-1)!}\frac{d^{m-1}}{dz^{m-1}}(z-p)^mf$
fn residue_at(all: &Poles, rest: &Term, k: usize, z: &str) -> Result<Term, Stop> {
    let others = all.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, (p, m))| pow(add(vec![Term::Sym(z.into()), neg(p.clone())]), Term::int(-(*m as i64))));
    let mut g = mul(others.chain([rest.clone()]).collect());
    let (p, m) = &all[k];
    let mut factorial = 1u64;
    for j in 1..*m {
        g = diff(&g, z)?;
        factorial *= j as u64;
    }
    Ok(mul(vec![Term::rat(1, factorial), subst(&g, z, p)]))
}

fn two_pi_i() -> Term {
    mul(vec![Term::int(2), Term::Atom(Atom::Pi), Term::Atom(Atom::I)])
}

/// 円の積分 `e` の、文字 `s` の全部の値での状態（半径が正でない範囲は入れない）
fn of_circle(c: &mut Converter, e: &Expr, s: &str) -> Result<Vec<Range>, Stop> {
    let Expr::Op { args, .. } = e else { return Err(nf("内部エラー: 円の積分の形")) };
    let [Expr::Var(z), Expr::Op { args: sides, .. }, _, body] = args.as_slice() else { return Err(nf("円の経路ではありません")) };
    let (inner, radius) = match sides.as_slice() {
        [Expr::Call(Func::Abs, a), r] | [r, Expr::Call(Func::Abs, a)] if a.len() == 1 => (&a[0], r),
        _ => return Err(nf("円の経路ではありません")),
    };
    let old = c.hold(s, Term::Sym(s.into()), Props::REAL);
    let read = (|| Ok((c.integrand(z, inner)?, c.term(radius)?, c.integrand(z, body)?)))();
    c.release(s, old);
    let (line, radius, f) = read?;
    let pq = solve::poly_in(&line, z).filter(|v| v.len() == 2 && v[1].is_number() && !v[1].is_zero()).ok_or_else(|| nf("円の経路ではありません"))?;
    let by = pow(pq[1].clone(), Term::int(-1));
    let center = expand(&neg(mul(vec![pq[0].clone(), by])));
    let size = crate::exact::term::call(Func::Abs, vec![pq[1].clone()]);
    let rho = mul(vec![radius, pow(size, Term::int(-1))]);
    let real = Assumptions::new().with(s, Props::REAL);
    if !crate::exact::assume::is_real(&rho, &real) {
        return Err(nf("円の半径が実数になりません"));
    }

    // |w|²（文字は実数）
    let square = |w: Term| conjugate(&w, &real).map(|v| expand(&mul(vec![w, v]))).ok_or_else(|| nf("極の実部と虚部を分けられません"));
    let terms = if let Term::Add(v) = &f { v.clone() } else { vec![f.clone()] };
    let mut cuts = Vec::new();
    cases::roots(&rho, 0, s, &mut cuts)?;
    // 項ごとの、（円からの隔たり, 留数）
    let mut parts: Vec<(Term, Term)> = Vec::new();
    for t in &terms {
        let (all, rest) = poles(t, z)?;
        for (k, (p, _)) in all.iter().enumerate() {
            let gap = expand(&sub(square(sub(p.clone(), center.clone()))?, mul(vec![rho.clone(), rho.clone()])));
            if gap.is_zero() {
                return Err(nf("経路の上にいつも特異点があります"));
            }
            cases::roots(&gap, 0, s, &mut cuts)?;
            for (q, _) in &all[..k] {
                cases::roots(&square(sub(p.clone(), q.clone()))?, 0, s, &mut cuts)?;
            }
            parts.push((gap, residue_at(&all, &rest, k, z)?));
        }
    }
    sort_exact(&mut cuts)?;

    let mut at = |v: &Term| -> Result<Option<State>, Stop> {
        let r = subst_checked(&rho, s, v).map_err(|()| nf("円の半径が決まりません"))?;
        if values::real_sign(&r).ok_or_else(|| nf("円の半径の符号が決まりません"))? <= 0 {
            return Ok(None);
        }
        let old = c.hold(s, v.clone(), Props::NONE);
        let out = residue::circle_contour(c, args);
        c.release(s, old);
        match out {
            Ok(t) => Ok(Some(State::Value(t))),
            Err(Stop::NotFound(w)) if w == residue::ON_CIRCLE => Ok(Some(State::Hits)),
            Err(e) => Err(e),
        }
    };
    let mut list: Vec<Range> = Vec::new();
    for k in 0..=cuts.len() {
        let (lo, hi) = (k.checked_sub(1).map(|i| &cuts[i]), cuts.get(k));
        if let Some(l) = lo {
            list.push(Range { lo: Some((l.clone(), true)), hi: Some((l.clone(), true)), state: at(l)? });
        }
        let samples = cases::between(lo, hi)?;
        let state = match at(&samples[0])? {
            None => None,
            Some(first) => {
                let mut sum = Vec::new();
                for (gap, r) in &parts {
                    match values::real_sign(&subst(gap, s, &samples[0])) {
                        Some(-1) => sum.push(r.clone()),
                        Some(1) => {}
                        _ => return Err(nf("極が円の中か外かが決まりません")),
                    }
                }
                let v = cases::tidy(&mul(vec![two_pi_i(), add(sum)]));
                for (x, want) in [(&samples[0], Some(first)), (&samples[1], at(&samples[1])?)] {
                    let (Ok(g), Some(State::Value(w))) = (subst_checked(&v, s, x), want) else { return Err(nf("文字のままの値を確かめられません")) };
                    if super::same_value(&g, &w) != Some(true) {
                        return Err(nf("文字のままの値を確かめられません"));
                    }
                }
                Some(State::Value(v))
            }
        };
        list.push(Range { lo: lo.map(|t| (t.clone(), false)), hi: hi.map(|t| (t.clone(), false)), state });
    }
    Ok(cases::merged(list, s).into_iter().filter(|r| r.state.is_some()).collect())
}

/// 円の積分 1 つを含む式 $\frac1{2\pi i}\oint\cdots$ の、文字 `s` の条件つきの答え
fn of_side(e: &Expr, s: &str, params: &Params) -> Option<Vec<Range>> {
    let (outer, found) = hollow(e);
    let [one] = found.as_slice() else { return None };
    if !one.uses_var(s) {
        return None;
    }
    let defs = crate::expand::current_defs();
    crate::exact::with_work_limit(WORK, || {
        let mut c = Converter::new(&defs, params);
        let list = of_circle(&mut c, one, s).ok()?;
        let outer = c.with_letters(&[s.to_string(), HOLE.to_string()], &[], &outer).ok()?;
        let put = |r: Range| {
            let state = match r.state {
                Some(State::Value(v)) => Some(State::Value(subst_checked(&outer, HOLE, &v).ok()?)),
                o => o,
            };
            Some(Range { state, ..r })
        };
        let list = list.into_iter().map(put).collect::<Option<Vec<_>>>()?;
        (!crate::exact::exhausted() && !list.is_empty()).then_some(list)
    })
    .0
}

/// もう片方の辺の、場合ごとの（条件, 値）。場合分けでなければ、条件の無い 1 つ
fn branches(e: &Expr) -> Option<Vec<(Vec<Expr>, Expr)>> {
    let Expr::Op { op, args } = e else { return Some(vec![(Vec::new(), e.clone())]) };
    if op != "cases" {
        return Some(vec![(Vec::new(), e.clone())]);
    }
    args.iter()
        .map(|a| match a {
            Expr::Op { op, args } if op == "case" => args.split_first().map(|(v, c)| (c.to_vec(), v.clone())),
            _ => None,
        })
        .collect()
}

/// 等式の答えの文。決まらなければ None
fn compare(list: &[Range], other: &Expr, s: &str, swapped: bool, params: &Params) -> Option<String> {
    let defs = crate::expand::current_defs();
    let mut c = Converter::new(&defs, params);
    let sides = branches(other)?;
    let letter = [s.to_string()];
    let mut cuts: Vec<Term> = list.iter().flat_map(|r| [&r.lo, &r.hi]).flatten().map(|x| x.0.clone()).collect();
    for cond in sides.iter().flat_map(|b| &b.0) {
        let Expr::Op { op, args } = cond else { return None };
        op.strip_prefix("rel:")?;
        for w in args.windows(2) {
            let d = c.with_letters(&letter, &[], &Expr::Bin(crate::parser::BinOp::Sub, Box::new(w[0].clone()), Box::new(w[1].clone()))).ok()?;
            cases::roots(&expand(&d), 0, s, &mut cuts).ok()?;
        }
    }
    sort_exact(&mut cuts).ok()?;
    let values = sides.iter().map(|b| c.with_letters(&letter, &[], &b.1).ok()).collect::<Option<Vec<_>>>()?;
    let mut samples = Vec::new();
    for k in 0..=cuts.len() {
        let (lo, hi) = (k.checked_sub(1).map(|i| &cuts[i]), cuts.get(k));
        samples.extend(lo.cloned());
        samples.push(cases::between(lo, hi).ok()?[0].clone());
    }
    let (mut met, mut hits) = (false, Vec::new());
    for x in samples {
        // 半径が正でない値は、式に意味が無い
        let Some(range) = list.iter().find(|r| r.contains(&x)) else { continue };
        let old = c.hold(s, x.clone(), Props::NONE);
        let chosen = (|| {
            for (b, v) in sides.iter().zip(&values) {
                let mut all = true;
                for cond in &b.0 {
                    all &= c.condition(cond).ok()??;
                }
                if all {
                    return Some(Some(v));
                }
            }
            Some(None)
        })();
        c.release(s, old);
        let right = chosen?;
        match (range.state.as_ref()?, right) {
            (State::Value(f), Some(g)) => {
                let d = sub(f.clone(), g.clone());
                if d.is_zero() || expand(&d).is_zero() {
                    met = true;
                    continue;
                }
                let (a, b) = (subst_checked(f, s, &x).ok()?, subst_checked(g, s, &x).ok()?);
                if super::same_value(&a, &b)? {
                    // その点だけ同じかもしれない
                    if range.point().is_some() || cuts.contains(&x) {
                        met = true;
                        continue;
                    }
                    return None;
                }
                let (a, b) = if swapped { (b, a) } else { (a, b) };
                return Some(format!("成り立たない（偽）。反例: {} = {}（左 {}、右 {}）", crate::expand::screen_name(s), say::term(&x), say::term(&a), say::term(&b)));
            }
            // 片方だけ値が無い所は、両辺が決まらないので比べない
            (State::Hits, _) => {
                if !hits.contains(&x) {
                    hits.push(x);
                }
            }
            (State::Value(_), None) => {}
            _ => return None,
        }
    }
    let name = crate::expand::screen_name(s);
    let out = hits.iter().map(|x| format!("{name} = {}", say::term(x))).collect::<Vec<_>>().join("、");
    let more = if out.is_empty() { String::new() } else { format!("。{out} では、経路の上に極があるので積分の値がありません") };
    met.then(|| format!("成り立つ（真）。両辺が決まるどの実数 {name} でも（極が円の中か外かで分けて、留数で計算した値が同じ）{more}"))
}

/// 等式の行の答え
fn claimed(chain: &Chain, s: &str, params: &Params) -> Option<String> {
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    let has_circle = |e: &Expr| !hollow(e).1.is_empty();
    let (whole, other, swapped) = match (has_circle(l), has_circle(r)) {
        (true, false) => (l, r, false),
        (false, true) => (r, l, true),
        _ => return None,
    };
    compare(&of_side(whole, s, params)?, other, s, swapped, params)
}

/// 式の中の、束縛されていない文字
fn free(e: &Expr, out: &mut Vec<String>) {
    let (rest, circles) = hollow(e);
    let bound = |z: &str, v: Vec<String>, out: &mut Vec<String>| v.into_iter().filter(|n| n != z && n != HOLE).for_each(|n| if !out.contains(&n) { out.push(n) });
    bound("", super::row::free(&rest), out);
    for c in &circles {
        if let Expr::Op { args, .. } = c {
            if let Expr::Var(z) = &args[0] {
                args[1..].iter().for_each(|a| bound(z, super::row::free(a), out));
            }
        }
    }
}

/// 今までの道の結果 `old` に、円の積分の場合分けを付ける。決めていない文字が 1 つの式・等式と、スライダーの入った式
pub(super) fn settle(source: &str, params: &Params, old: Result<Plot, String>) -> Result<Plot, String> {
    if !source.contains("@intset(") || !source.contains("abs(") || !source.contains("{d_") {
        return old;
    }
    let Ok(chains) = crate::parser::parse_system_with(source, &crate::expand::names()) else { return old };
    let [chain] = chains.as_slice() else { return old };
    if chain.exprs.iter().map(|e| hollow(e).1.len()).sum::<usize>() != 1 {
        return old;
    }
    let mut names = Vec::new();
    chain.exprs.iter().for_each(|e| free(e, &mut names));
    let (used, rest): (Vec<String>, Vec<String>) = names.into_iter().partition(|n| params.contains_key(n));
    let letters: Vec<String> = rest.into_iter().filter(|n| !crate::expand::is_defined(n)).collect();
    match (letters.as_slice(), chain.rels.is_empty()) {
        // r を座標として描いた行 z = f(r, θ) にも、場合分けを添える
        ([s], true) if old.is_ok() => {
            if let Some(l) = of_side(&chain.exprs[0], s, params).filter(|l| l.len() > 1) {
                crate::expand::add_note(&cases::text(&l, &crate::expand::screen_name(s)));
            }
            old
        }
        ([s], true) => old.map_err(|e| match of_side(&chain.exprs[0], s, params).filter(|_| e.contains("ここでは使えません")) {
            Some(l) => format!("{e}。{}", cases::text(&l, &crate::expand::screen_name(s))),
            None => e,
        }),
        ([s], false) if matches!(&old, Err(e) if e.contains("使えません")) || super::row::open(&old) => match claimed(chain, s, params) {
            Some(kind) => {
                crate::value::remember(Vec::new());
                crate::expand::clear_notes();
                crate::expand::set_kind(kind);
                crate::expand::note_params(&used);
                Ok(Plot::Multi(Vec::new()))
            }
            None => old,
        },
        ([], true) => {
            // 円の大きさ・位置か極を動かすスライダーごとに、値が分かれるときだけ
            let told: Vec<String> = used.iter().take(3).filter_map(|s| of_side(&chain.exprs[0], s, params).filter(|l| l.len() > 1).map(|l| cases::text(&l, &crate::expand::screen_name(s)))).collect();
            match old {
                Ok(p) => {
                    told.iter().for_each(|t| crate::expand::add_note(t));
                    Ok(p)
                }
                Err(e) if !told.is_empty() => Err(format!("{e}。{}", told.join("。"))),
                old => old,
            }
        }
        _ => old,
    }
}
