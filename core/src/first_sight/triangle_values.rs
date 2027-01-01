//! 三角形の辺と角の値を上の行で決めた後の主張: $\triangle ABC,\ a=7,\ b=5,\ c=3$ の下の $A=120^\circ$・$\cos A=-\frac12$・$S=\frac{15\sqrt3}4$。
//!
//! 辺 $a,b,c$ は角 $A,B,C$ の対辺、$S$ は面積、$R$・$r$ は外接円・内接円の半径。上の行の値が三角形を決めるとき（3 辺・2 辺とその間の角・
//! 1 辺と 2 角・2 辺と向かいの角）だけ、3 つの辺を厳密な値にして、主張の両辺の差が 0 かを調べる。
//! 2 辺と向かいの角の三角形は 2 つあることがある: どちらでも成り立てば真、どちらでも成り立たなければ偽、ほかは言わない。
//! 値が余っていて食い違う・三角形にならないときも、何も言わない（条件の方の間違い）

use super::names;
use crate::eval::Params;
use crate::exact::term::{add, call, div, mul, neg, pow, sub, Atom, Term};
use crate::exact::{diff::subst, num::Rat, solve::approx, values::real_sign};
use crate::functions::Func;
use crate::limits_state::shown_zero;
use crate::parser::{Expr, Formula, Rel};

const KNOWN: [&str; 9] = ["a", "b", "c", "A", "B", "C", "R", "S", "r"];
const SIDES: [&str; 3] = ["a", "b", "c"];
const ANGLES: [&str; 3] = ["A", "B", "C"];

fn pi() -> Term {
    Term::Atom(Atom::Pi)
}

fn square(t: &Term) -> Term {
    pow(t.clone(), Term::int(2))
}

fn root(t: Term) -> Term {
    pow(t, Term::rat(1, 2))
}

fn cos(t: &Term) -> Term {
    call(Func::Cos, vec![t.clone()])
}

fn sin(t: &Term) -> Term {
    call(Func::Sin, vec![t.clone()])
}

/// 符号（0 と示せれば 0）
fn sign(t: &Term) -> Option<i32> {
    if t.is_zero() || shown_zero(t) { Some(0) } else { real_sign(t) }
}

fn positive(t: &Term) -> bool {
    sign(t) == Some(1)
}

/// 上の行で値の決まった辺と角
type Values = [Option<Term>; 6];

/// 三角形の 3 辺（2 つあることがある）。決まらなければ空
fn sides(v: &Values) -> Vec<[Term; 3]> {
    let side = |k: usize| v[k].clone();
    let angle = |k: usize| v[k + 3].clone();
    if let (Some(a), Some(b), Some(c)) = (side(0), side(1), side(2)) {
        return vec![[a, b, c]];
    }
    // 2 つの角から、3 つ目の角
    let mut angles = [angle(0), angle(1), angle(2)];
    for k in 0..3 {
        if let (None, Some(p), Some(q)) = (&angles[k], &angles[(k + 1) % 3], &angles[(k + 2) % 3]) {
            angles[k] = Some(sub(pi(), add(vec![p.clone(), q.clone()])));
        }
    }
    let known: Vec<usize> = (0..3).filter(|k| v[*k].is_some()).collect();
    if let ([k, ..], [Some(p), Some(q), Some(r)]) = (known.as_slice(), &angles) {
        // 正弦定理
        let Some(s) = side(*k) else { return Vec::new() };
        let all = [p, q, r];
        let of = |j: usize| if j == *k { s.clone() } else { div(mul(vec![s.clone(), sin(all[j])]), sin(all[*k])) };
        return vec![[of(0), of(1), of(2)]];
    }
    let [i, j] = known.as_slice() else { return Vec::new() };
    let (i, j, k) = (*i, *j, 3 - *i - *j);
    let (Some(p), Some(q)) = (side(i), side(j)) else { return Vec::new() };
    let put = |t: Term| {
        let mut out = [Term::zero(), Term::zero(), Term::zero()];
        (out[i], out[j], out[k]) = (p.clone(), q.clone(), t);
        out
    };
    if let Some(t) = angle(k) {
        // 余弦定理
        return vec![put(root(add(vec![square(&p), square(&q), neg(mul(vec![Term::int(2), p.clone(), q.clone(), cos(&t)]))])))];
    }
    for (at, facing, other) in [(i, &p, &q), (j, &q, &p)] {
        let Some(t) = angle(at) else { continue };
        // 向かいの辺 p・もう 1 つの辺 q: x² − 2q cos(t) x + q² − p² = 0
        let middle = mul(vec![other.clone(), cos(&t)]);
        let under = sub(square(facing), square(&mul(vec![other.clone(), sin(&t)])));
        return match sign(&under) {
            Some(0) => vec![put(middle)],
            Some(1) => [root(under.clone()), neg(root(under))].into_iter().map(|d| add(vec![middle.clone(), d])).filter(positive).map(put).collect(),
            _ => Vec::new(),
        };
    }
    Vec::new()
}

/// 主張に出る 1 つの値だけが、上の行から決まるとき: 3 つ目の角・外接円の半径
fn partial(v: &Values, used: &[String]) -> Option<(&'static str, Term)> {
    let [n] = used else { return None };
    if let Some(k) = ANGLES.iter().position(|m| m == n) {
        let (Some(p), Some(q)) = (&v[3 + (k + 1) % 3], &v[3 + (k + 2) % 3]) else { return None };
        return Some((ANGLES[k], sub(pi(), add(vec![p.clone(), q.clone()]))));
    }
    if n != "R" {
        return None;
    }
    (0..3).find_map(|k| Some(("R", div(v[k].clone()?, mul(vec![Term::int(2), sin(v[k + 3].as_ref()?)])))))
}

/// 辺から、ほかの値
fn value(n: &str, s: &[Term; 3]) -> Option<Term> {
    if let Some(k) = SIDES.iter().position(|m| *m == n) {
        return Some(s[k].clone());
    }
    let half = div(add(s.to_vec()), Term::int(2));
    let area = || root(mul(vec![half.clone(), sub(half.clone(), s[0].clone()), sub(half.clone(), s[1].clone()), sub(half.clone(), s[2].clone())]));
    if let Some(k) = ANGLES.iter().position(|m| *m == n) {
        let (p, q) = (&s[(k + 1) % 3], &s[(k + 2) % 3]);
        return Some(call(Func::Acos, vec![crate::exact::commands::expand(&div(add(vec![square(p), square(q), neg(square(&s[k]))]), mul(vec![Term::int(2), p.clone(), q.clone()])))]));
    }
    Some(match n {
        "S" => area(),
        "R" => div(mul(s.to_vec()), mul(vec![Term::int(4), area()])),
        "r" => div(area(), half.clone()),
        _ => return None,
    })
}

fn squeezed(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 主張の行が、上の行の三角形で成り立つか。上の行では決まらなければ None
pub(super) fn verdict(line: &str, above: &[&str], params: &Params) -> Option<bool> {
    if !above.iter().any(|l| squeezed(l) == "△ABC") || !line.contains('=') || line.contains(['⦃', '⟦', '∈', ';', '⇒', '⇔', ',', '<', '>', '≠', '@', '\'', '_']) {
        return None;
    }
    let free: Vec<String> = KNOWN.iter().map(|n| n.to_string()).collect();
    let read = |e: &Expr| {
        let mut p = params.clone();
        p.retain(|n, _| !KNOWN.contains(&n.as_str()));
        crate::exact::term_in(e, &p, &free)
    };
    let used = names(line);
    if used.is_empty() || !used.iter().all(|n| KNOWN.contains(&n.as_str())) {
        return None;
    }
    let Formula::Chain(c) = crate::parser::parse_formula(line, &free).ok()? else { return None };
    let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    // 上の行の値。スライダーの値は、短い小数のときだけ（丸めた √13 では、等しいかを決められない）
    let mut given: Values = Default::default();
    let own = if let Expr::Var(n) = l { Some(n.as_str()) } else { None };
    for (k, n) in SIDES.iter().chain(&ANGLES).enumerate() {
        let row = above.iter().find_map(|t| {
            let (h, v) = t.split_once('=')?;
            (h.trim() == *n && !v.contains(['=', ',', '<', '>'])).then_some(v)
        });
        given[k] = match row {
            Some(v) => Some(read(&crate::parser::parse(v.trim()).ok()?).filter(Term::is_number)?),
            None if own == Some(*n) => None,
            None => match params.get(*n) {
                Some(v) if v.im == 0.0 && (v.re * 1e6).fract() == 0.0 => Some(Term::Num(Rat::from((v.re * 1e6).round() as i64) / Rat::from(1_000_000))),
                Some(_) => return None,
                None => None,
            },
        };
    }
    let worked = || {
        if given.iter().flatten().any(|t| !positive(t)) || given.iter().filter(|t| t.is_some()).count() > 5 {
            return None;
        }
        // 三角形の全体は決まらなくても、角 2 つで残りの角、向かい合う辺と角で R は決まる
        if let Some((n, v)) = partial(&given, &used) {
            let put = |t: &Term| subst(t, n, &v);
            let (p, q) = (put(&read(l)?), put(&read(r)?));
            return Some(sign(&sub(p, q))? == 0);
        }
        let found = sides(&given);
        let mut told: Vec<bool> = Vec::new();
        for s in &found {
            // 三角形になるか
            let apart = (0..3).all(|k| positive(&sub(add(vec![s[(k + 1) % 3].clone(), s[(k + 2) % 3].clone()]), s[k].clone())));
            if !apart || s.iter().any(|t| !positive(t)) {
                continue;
            }
            // 余った値との食い違い
            for (k, n) in SIDES.iter().chain(&ANGLES).enumerate() {
                if let Some(v) = &given[k] {
                    if (approx(&value(n, s)?)? - approx(v)?).abs() > 1e-9 {
                        return None;
                    }
                }
            }
            let put = |t: &Term| used.iter().try_fold(t.clone(), |t, n| Some(subst(&t, n, &value(n, s)?)));
            // 角そのものの主張 A=120° は、余弦で比べる（角は 0 と π の間）
            let angle = own.filter(|n| ANGLES.contains(n));
            let (p, q) = (put(&read(l)?)?, put(&read(r)?)?);
            let d = if angle.is_some() {
                if !positive(&q) || !positive(&sub(pi(), q.clone())) {
                    told.push(false);
                    continue;
                }
                sub(cos(&p), cos(&q))
            } else {
                sub(p, q)
            };
            told.push(sign(&d)? == 0);
        }
        let first = *told.first()?;
        told.iter().all(|t| *t == first).then_some(first)
    };
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, worked).0
}

/// 名前 1 つを決めるのでない主張 $\cos A=\frac12$ の行の答え
pub(super) fn read(line: &str, others: &[&str], sheet: &crate::textbook::Sheet) -> Option<String> {
    if line.split_once('=').is_some_and(|(l, _)| KNOWN.contains(&l.trim())) {
        return None;
    }
    let holds = verdict(line, others, sheet.params)?;
    super::told(format!("{}。上の行で決まる三角形で調べました", if holds { "成り立つ（真）" } else { "成り立たない（偽）" }))
}

/// 辺・角の値の行 $A=120^\circ$ に添える注
pub(super) fn note(line: &str, above: &[&str], params: &Params) -> Option<String> {
    Some(if verdict(line, above, params)? { "上の行で決まる三角形で成り立つ（真）".into() } else { "上の行で決まる三角形では成り立たない（偽）".into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sides_and_angles() {
        let say = |above: &[&str], line: &str| verdict(line, &[&["△ABC"], above].concat(), &Params::new());
        let abc = ["a=7", "b=5", "c=3"];
        assert_eq!(say(&abc, "A=120^(°)"), Some(true));
        assert_eq!(say(&abc, "A=60^(°)"), Some(false));
        assert_eq!(say(&abc, "cos A=-((1)/(2))"), Some(true));
        assert_eq!(say(&abc, "S=((15 sqrt(3))/(4))"), Some(true));
        assert_eq!(say(&abc, "R=((7)/(sqrt(3)))"), Some(true));
        assert_eq!(say(&abc, "S=6"), Some(false));
        assert_eq!(say(&["A=60^(°)", "b=3", "c=4"], "a=sqrt(13)"), Some(true));
        assert_eq!(say(&["A=60^(°)", "b=3", "c=4"], "a=5"), Some(false));
        // 1 辺と 2 角
        assert_eq!(say(&["a=2", "A=45^(°)", "B=60^(°)"], "b=sqrt(6)"), Some(true));
        assert_eq!(say(&["a=2", "A=45^(°)", "B=60^(°)"], "C=75^(°)"), Some(true));
        // 2 辺と向かいの角: 三角形が 2 つ（c = 1, 2）
        let two = ["a=1", "b=sqrt(3)", "A=30^(°)"];
        assert_eq!(say(&two, "c=1"), None);
        assert_eq!(say(&two, "c=3"), Some(false));
        // 三角形の全体は決まらないが、決まる値
        assert_eq!(say(&["A=45^(°)", "B=60^(°)"], "C=75^(°)"), Some(true));
        assert_eq!(say(&["A=30^(°)", "a=5"], "R=5"), Some(true));
        assert_eq!(say(&["A=30^(°)", "a=5"], "R=10"), Some(false));
        // 決まらない・三角形にならない・△ の行が無い
        assert_eq!(say(&["a=3"], "b=4"), None);
        assert_eq!(say(&["a=1", "b=2", "c=5"], "A=30^(°)"), None);
        assert_eq!(verdict("A=120^(°)", &abc, &Params::new()), None);
    }
}
