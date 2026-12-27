//! 決めていない文字の残る極限の行 $\lim_{z\to0}\frac{az}z=1$・$\lim_{x\to0}\frac{\sin bx}x$。
//!
//! 極限を文字のまま計算し（$a$）、等式なら「$a=1$ のときだけ真」と、成り立つ文字の値を言う。文字について解いた値は、もとの行に入れて
//! もう 1 度極限を計算し、確かめる。文字の値で様子の変わる極限（$\lim_{x\to\infty}e^{ax}$）は、答えずに今までの誤りのまま

use super::*;
use crate::equation::Plot;
use crate::exact::term::sub;
use crate::exact::{commands, diff, solve, vanish, Budget};
use crate::parser::{Expr, Rel};

/// 極限があって、束縛されていない文字があるか
fn limits(e: &Expr) -> bool {
    let found = Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Binder { op, .. } if op == "lim"));
        None
    });
    found.get()
}

/// 今までの答え `old` が「決めていない文字」の誤りの行に、文字のままの答えを付ける
pub(crate) fn settle(source: &str, params: &Params, old: Result<Plot, String>) -> Result<Plot, String> {
    // 1 つの文字の値で違うだけの「偽」も、成り立つ値があればそちらを言う（$\lim_{x\to\infty}\frac{ax+1}x=2$ は a = 2 で真）
    let refuted = matches!(&old, Ok(_)) && crate::expand::kind_label().is_some_and(|k| k.starts_with("成り立たない（偽）。反例:"));
    if !source.contains("@lim(") || !refuted && !matches!(&old, Err(e) if e.contains("ここでは使えません")) {
        return old;
    }
    let Some(kind) = crate::exact::with_work_limit(WORK, || answered(source, params)).0 else { return old };
    if refuted && !kind.contains("のときだけ") {
        return old;
    }
    crate::value::remember(Vec::new());
    crate::expand::clear_notes();
    crate::expand::set_kind(kind);
    crate::views::note_sliders(source, params);
    Ok(Plot::Multi(Vec::new()))
}

fn answered(source: &str, params: &Params) -> Option<String> {
    let chains = crate::parser::parse_system_with(source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    if !chain.exprs.iter().any(limits) {
        return None;
    }
    let letters: Vec<String> = {
        let mut all: Vec<String> = chain.exprs.iter().flat_map(crate::limits_state::row::free).filter(|n| !params.contains_key(n) && !crate::expand::is_defined(n)).collect();
        all.sort();
        all.dedup();
        all
    };
    if letters.is_empty() || letters.len() > 4 || letters.iter().any(|n| crate::equation::coord_index(n).is_some() || called(source, n)) {
        return None;
    }
    // 近づく文字が複素数なら、決めていない文字も複素数かもしれない
    let complex = chain.exprs.iter().any(crate::parser::uses_i) || source.contains("@lim(z") || source.contains("@lim(w");
    let kind = if complex { Props::NONE } else { Props::REAL };
    let bind: Vec<(&str, Term, Props)> = letters.iter().map(|n| (n.as_str(), sym(n), kind)).collect();
    let value = |e: &Expr| term_of(e, &bind, params).ok().map(|t| neat(&t));
    let shown = |n: &String| crate::expand::screen_name(n);
    match (chain.exprs.as_slice(), chain.rels.as_slice()) {
        ([e], []) => {
            let t = value(e)?;
            // 具体的な値でもう 1 度計算して、合うことを確かめる
            checked(e, &t, &letters, params)?;
            let note = letters.iter().filter(|n| solve::contains(&t, n)).map(shown).collect::<Vec<_>>();
            Some(if note.is_empty() { format!("値: {}（どの {} でも）", words(&t), letters.iter().map(shown).collect::<Vec<_>>().join(", ")) } else { format!("値: {}（{} は決めていない文字）", words(&t), note.join(", ")) })
        }
        ([l, r], [Rel::Eq]) => {
            let (a, b) = (value(l)?, value(r)?);
            for (e, t) in [(l, &a), (r, &b)] {
                if limits(e) {
                    checked(e, t, &letters, params)?;
                }
            }
            let d = commands::expand(&sub(a.clone(), b.clone()));
            let all = letters.iter().map(shown).collect::<Vec<_>>().join(", ");
            if vanish::vanishes(&d) || vanish::vanishes(&neat(&d)) {
                return Some(format!("成り立つ（真）。どの {all} でも等しい"));
            }
            let sides = format!("（左辺は {}、右辺は {}）", words(&a), words(&b));
            let left: Vec<&String> = letters.iter().filter(|n| solve::contains(&d, n)).collect();
            if left.is_empty() {
                return d.is_number().then(|| format!("成り立たない（偽）。どの {all} でも違います{sides}"));
            }
            // 1 つの文字について解く（1 次の文字を先に）
            let linear = left.iter().find(|n| solve::poly_in(&d, n).is_some_and(|p| p.len() == 2)).copied();
            let n = linear.unwrap_or(left[0]);
            let roots = match (linear, left.len()) {
                (Some(_), _) => {
                    let p = solve::poly_in(&d, n)?;
                    // 係数の文字が 0 になる場合は、別の話になる
                    if !p[1].is_number() {
                        return None;
                    }
                    vec![neat(&crate::exact::term::neg(crate::exact::term::div(p[0].clone(), p[1].clone())))]
                }
                (None, 1) if !complex => {
                    let s = solve::solve(&a, &b, n, &Budget::new(WORK)).ok()?;
                    if s.all || !s.families.is_empty() || !s.spans.is_empty() {
                        return None;
                    }
                    s.points
                }
                (None, 1) => crate::exact::complex::solve_z(&a, &b, n, &Budget::new(WORK)).ok()??,
                _ => return None,
            };
            // 解いた値を、もとの行に入れて確かめる
            for v in roots.iter().filter(|v| v.is_number()) {
                let put: Vec<(&str, Term, Props)> = letters.iter().map(|m| (m.as_str(), if m == n { v.clone() } else { sym(m) }, kind)).collect();
                let (a, b) = (term_of(l, &put, params).ok()?, term_of(r, &put, params).ok()?);
                if !vanish::vanishes(&neat(&sub(a, b))) {
                    return None;
                }
            }
            let kinds = if complex { "複素数" } else { "実数" };
            if roots.is_empty() {
                return Some(format!("成り立たない（偽）。どの{kinds} {} でも違います{sides}", shown(n)));
            }
            let at = roots.iter().map(words).collect::<Vec<_>>().join(", ");
            Some(format!("{} = {at} のときだけ成り立つ（真）{sides}", shown(n)))
        }
        _ => None,
    }
}

/// 文字に数を入れて極限を計算し直しても、文字のままの答え `t` と合うか（0・負の数・分数も。合わない値があれば None）
fn checked(e: &Expr, t: &Term, letters: &[String], params: &Params) -> Option<()> {
    for k in [0i64, 1, -1, 2, -3] {
        let at = |j: usize| Term::int(if k == 0 { 0 } else { k + j as i64 * k.signum() });
        let put: Vec<(&str, Term, Props)> = letters.iter().enumerate().map(|(j, n)| (n.as_str(), at(j), Props::NONE)).collect();
        let mut want = t.clone();
        for (j, n) in letters.iter().enumerate() {
            want = match diff::subst_checked(&want, n, &at(j)) {
                Ok(t) => t,
                // 分母が 0 になる値は、答えの式でも除いてある
                Err(()) => return if k == 0 { Some(()) } else { None },
            };
        }
        if want.has_division_by_zero() {
            continue;
        }
        let got = term_of(e, &put, params).ok()?;
        if !vanish::vanishes(&neat(&sub(got, want))) {
            return None;
        }
    }
    Some(())
}
