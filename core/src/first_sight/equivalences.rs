//! 値の無い所のある式の入った、$x$ だけの同値と「ならば」: $\log_3x^2=2\log_3x\Leftrightarrow x\ne0$・$\sqrt{x+2}=x\Leftrightarrow x=2$。
//!
//! 今までの段が両側の図だけを描いて、真偽を言わなかった行に注を足す。方程式・不等式を満たすのは、両辺の値が決まる $x$ だけ
//! （$\log_3x$ は $x<0$ で値が無いので、$x=-1$ は左を満たさない）。
//!
//! 両側の式の、等号の解と値の無い所の境目で数直線を区切る。区切りの間では、どの等式・不等式の真偽も変わらないので、区切りの点と、
//! 間の有理数の点 1 つずつを厳密な値で調べれば決まる。境目を全部は求められない式・符号の決まらない点があれば、何も言わない

use crate::eval::Params;
use crate::exact::definite::sort_exact;
use crate::exact::num::Rat;
use crate::exact::spans::{self, Need};
use crate::exact::term::{add, call, mul, neg, pow, sub, Term};
use crate::exact::assume::{expand_log, Assumptions, Props};
use crate::exact::{diff::subst_checked, solve, Budget, Stop, DEFAULT_WORK};
use crate::functions::Func;
use crate::parser::{Expr, Formula, Rel};
use crate::views::set_of_sets::split;

const X: &str = "x";

/// 等式・不等式 1 つ
struct Atom {
    gap: Term,
    /// None は ≠
    rel: Option<Rel>,
    needs: Vec<Need>,
    /// 両辺が、値の決まるどの $x$ でも同じか（$\log_3x^2=2\log_3x$）
    same: bool,
}

enum Side {
    Is(Atom),
    All(Vec<Side>),
    Any(Vec<Side>),
}

/// $x>0$ として、$|x|$・$|-x|$ を $x$ に
fn plain_abs(t: &Term) -> Term {
    let x = Term::Sym(X.into());
    match t {
        Term::Fn(Func::Abs, v) if matches!(v.as_slice(), [a] if *a == x || *a == neg(x.clone())) => x,
        Term::Add(v) => add(v.iter().map(plain_abs).collect()),
        Term::Mul(v) => mul(v.iter().map(plain_abs).collect()),
        Term::Pow(b, e) => pow(plain_abs(b), plain_abs(e)),
        Term::Fn(f, v) => call(*f, v.iter().map(plain_abs).collect()),
        _ => t.clone(),
    }
}

fn atom(l: &Expr, r: &Expr, rel: Option<Rel>, params: &Params) -> Option<Side> {
    let free = [X.to_string()];
    let term = |e: &Expr| crate::exact::term_in(e, params, &free);
    let mut needs = Vec::new();
    for e in [l, r] {
        spans::needs_of_expr(e, X, &mut |e| term(e).ok_or_else(|| Stop::NotFound(String::new())), &mut needs).ok()?;
    }
    let gap = sub(term(l)?, term(r)?);
    // $\ln x$ のある式は $x>0$ でだけ値があるので、$x$ を正として対数を分けられる
    let positive = needs.iter().any(|n| matches!(n, Need::Positive(t) if *t == Term::Sym(X.into())));
    let zero = |t: &Term| crate::limits_state::shown_zero(&expand_log(&plain_abs(t), &Assumptions::new().with(X, Props::POSITIVE)));
    // $\ln x^2=2\ln|x|$ は、$x>0$ と、$x$ を $-x$ に替えた式の両方で
    let turned = || subst_checked(&gap, X, &neg(Term::Sym(X.into()))).is_ok_and(|t| zero(&t));
    let logs = || !needs.is_empty() && zero(&gap) && (positive || turned());
    let same = gap.is_zero() || logs();
    Some(Side::Is(Atom { gap, rel, needs, same }))
}

fn side(f: &Formula, params: &Params) -> Option<Side> {
    let all = |v: &[Formula]| v.iter().map(|f| side(f, params)).collect::<Option<Vec<_>>>();
    Some(match f {
        Formula::And(v) => Side::All(all(v)?),
        Formula::Or(v) => Side::Any(all(v)?),
        Formula::Ne(l, r) => atom(l, r, None, params)?,
        Formula::Chain(c) if !c.rels.is_empty() => Side::All(c.exprs.windows(2).zip(&c.rels).map(|(e, rel)| atom(&e[0], &e[1], Some(*rel), params)).collect::<Option<Vec<_>>>()?),
        _ => return None,
    })
}

impl Side {
    fn atoms<'a>(&'a self, out: &mut Vec<&'a Atom>) {
        match self {
            Side::Is(a) => out.push(a),
            Side::All(v) | Side::Any(v) => v.iter().for_each(|s| s.atoms(out)),
        }
    }

    /// $x$ がその値のとき満たすか。値の無い式は、満たさない（`lost` を立てる）。決められなければ None
    fn holds(&self, at: &Term, lost: &mut bool) -> Option<bool> {
        let a = match self {
            Side::All(v) => return v.iter().map(|s| s.holds(at, lost)).collect::<Option<Vec<_>>>().map(|v| v.into_iter().all(|t| t)),
            Side::Any(v) => return v.iter().map(|s| s.holds(at, lost)).collect::<Option<Vec<_>>>().map(|v| v.into_iter().any(|t| t)),
            Side::Is(a) => a,
        };
        for n in &a.needs {
            if !n.holds(X, at)? {
                *lost = true;
                return Some(false);
            }
        }
        let g = subst_checked(&a.gap, X, at).ok()?;
        let s = if a.same || g.is_zero() || crate::limits_state::shown_zero(&g) { 0 } else { crate::exact::values::real_sign(&g)? };
        Some(match a.rel {
            None => s != 0,
            Some(Rel::Eq) => s == 0,
            Some(Rel::Lt) => s < 0,
            Some(Rel::Le) => s <= 0,
            Some(Rel::Gt) => s > 0,
            Some(Rel::Ge) => s >= 0,
        })
    }
}

/// 反例。どの $x$ でも成り立てば Ok(None)
struct Against {
    at: Term,
    left: bool,
    lost: bool,
}

fn judged(line: &str, params: &Params) -> Option<Option<Against>> {
    let both = line.contains('⇔');
    let parts = split(line, |c| c == if both { '⇔' } else { '⇒' });
    let [a, b] = parts.as_slice() else { return None };
    let names = crate::expand::names();
    let read = |t: &str| crate::parser::parse_formula(t.trim(), &names).ok();
    let (f, g) = (read(a)?, read(b)?);
    for f in [&f, &g] {
        let mut used = Vec::new();
        f.collect_vars(&mut used);
        if used.iter().any(|v| v != X) {
            return None;
        }
    }
    let (left, right) = (side(&f, params)?, side(&g, params)?);
    let mut atoms = Vec::new();
    left.atoms(&mut atoms);
    right.atoms(&mut atoms);
    // 値の無い所のある式が無ければ、今までの段の答えで足りる
    if atoms.iter().all(|a| a.needs.is_empty()) {
        return None;
    }
    let budget = Budget::new(DEFAULT_WORK / 5);
    let mut cuts: Vec<Term> = Vec::new();
    for t in atoms.iter().flat_map(|a| (!a.same).then_some(&a.gap).into_iter().chain(a.needs.iter().map(Need::term))) {
        if !solve::contains(t, X) {
            continue;
        }
        let s = solve::solve(t, &Term::zero(), X, &budget).ok()?;
        if !s.families.is_empty() {
            return None;
        }
        cuts.extend(s.points);
        cuts.extend(s.spans.iter().flat_map(|s| [&s.lo, &s.hi]).flatten().map(|e| e.0.clone()));
    }
    sort_exact(&mut cuts).ok()?;
    cuts.dedup();
    // 区切りの間の、短い有理数
    let values: Vec<f64> = cuts.iter().map(solve::approx).collect::<Option<_>>()?;
    let mut points = cuts;
    let between = |a: f64, b: f64| -> Option<Term> {
        [1u32, 2, 3, 4, 5, 8, 10, 16, 64, 1000, 1_000_000].into_iter().find_map(|d| {
            let k = ((a + b) / 2.0 * f64::from(d)).round();
            let v = k / f64::from(d);
            (v > a && v < b && k.abs() < 1e15).then(|| Term::Num(Rat::from(k as i64) / Rat::from(d)))
        })
    };
    let ends = (values.first().copied().unwrap_or(0.0) - 2.0, values.last().copied().unwrap_or(0.0) + 2.0);
    let marks: Vec<f64> = std::iter::once(ends.0).chain(values.iter().copied()).chain([ends.1]).collect();
    for w in marks.windows(2) {
        if w[1] - w[0] > 1e-9 {
            points.push(between(w[0], w[1])?);
        }
    }
    // 整数の反例を先に
    points.sort_by_key(|t| !t.as_rat().is_some_and(|q| crate::exact::num::as_int(q).is_some()));
    for at in points {
        let (mut lost, mut none) = (false, false);
        let (p, q) = (left.holds(&at, &mut lost)?, right.holds(&at, &mut none)?);
        if p && !q || both && q && !p {
            return Some(Some(Against { at, left: p, lost: lost || none }));
        }
    }
    Some(None)
}

/// 対数の恒等式 $\log_2(4x)=\log_2x+2$・$f(x)=\log_3x$ の下の $f(9x)=f(x)+2$ の注（$\log x$ のある式は $x>0$ でだけ値がある）
pub(super) fn logarithms(line: &str, params: &Params) -> Option<String> {
    if line.contains(['@', ';', '⦃', '⟦', '∈', '∣', '\'', '_', '…', '∞', '¬', ',']) && !line.contains("@logbase(") || line.matches('=').count() != 1 || params.contains_key(X) {
        return None;
    }
    let names = crate::expand::names();
    let (l, r) = line.split_once('=')?;
    let read = |t: &str| crate::parser::parse_with(t.trim(), &names).ok();
    let (l, r) = (read(l)?, read(r)?);
    let mut used = Vec::new();
    [&l, &r].iter().for_each(|e| e.collect_vars(&mut used));
    used.retain(|n| !crate::expand::is_defined(n));
    if matches!(l, Expr::Var(_)) || !used.iter().all(|n| n == X) || !l.uses_var(X) || !r.uses_var(X) || crate::expand::definition_line(&l).is_some() {
        return None;
    }
    let Side::Is(a) = crate::exact::with_work_limit(DEFAULT_WORK / 5, || atom(&l, &r, Some(Rel::Eq), params)).0? else { return None };
    (a.same && a.needs.iter().any(|n| matches!(n, Need::Positive(_)))).then(|| "両辺が決まるどの x でも等しい（真）。恒等式です".into())
}

/// 図を描いた $x$ の同値・「ならば」の行に添える注
pub(super) fn note(line: &str, params: &Params) -> Option<String> {
    if line.contains(['@', ';', '⦃', '⟦', '∈', '∣', '\'', '_', '…', '∞', '¬', ',']) && !line.contains("@logbase(") || !["sqrt", "log", "ln", "/"].iter().any(|w| line.contains(w)) {
        return None;
    }
    let found = crate::exact::with_work_limit(DEFAULT_WORK / 5, || judged(line, params)).0?;
    let Some(a) = found else { return Some("両側を満たす x を厳密に比べて、どの x でも成り立つ（真）".into()) };
    let at = solve::approx(&a.at).map(crate::critical::num_text)?;
    let (yes, no) = if a.left { ("左", "右") } else { ("右", "左") };
    Some(format!("いつでも成り立つ文ではない（偽）。反例: x = {at}（{yes}だけを満たします{}）", if a.lost { format!("。{no}は、値の無い式があります") } else { String::new() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domains_decide() {
        let say = |t: &str| judged(t, &Params::new()).map(|f| f.map(|a| solve::approx(&a.at).unwrap()));
        assert!(matches!(say("@logbase(3) x^(2)=2 @logbase(3) x⇔x≠0"), Some(Some(v)) if v < 0.0));
        assert_eq!(say("@logbase(3) x^(2)=2 @logbase(3) x⇔x>0"), Some(None));
        assert_eq!(say("@logbase(3) x^(2)=2 @logbase(3) abs(x)⇔x≠0"), Some(None));
        assert!(matches!(say("@logbase(3) x^(2)=2 @logbase(3) abs(x)⇔x>0"), Some(Some(v)) if v < 0.0));
        assert!(!matches!(say("ln(x^(2))=2 ln(abs(x-1))⇔x≠0"), Some(None)));
        assert_eq!(say("ln(x^(2))=2 ln(abs(x))⇔x≠0"), Some(None));
        assert_eq!(say("sqrt(x+2)=x⇔x=2"), Some(None));
        assert_eq!(say("sqrt(x+2)=x⇔(x=2∨x=-1)"), Some(Some(-1.0)));
        assert_eq!(say("sqrt(x+2)=x⇒x+2=x^(2)"), Some(None));
        assert_eq!(say("x+2=x^(2)⇒sqrt(x+2)=x"), Some(Some(-1.0)));
        assert!(matches!(say("1/x<1⇔x>1"), Some(Some(v)) if v < 0.0));
        assert_eq!(say("1/x<1⇔(x>1∨x<0)"), Some(None));
        // 値の無い所の無い式・ほかの文字
        assert_eq!(say("x^(2)=4⇔x=2"), None);
        assert_eq!(say("sqrt(x)=a⇔x=a^(2)"), None);
    }
}
