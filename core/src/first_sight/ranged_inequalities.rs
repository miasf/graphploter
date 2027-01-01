//! 範囲を後ろに書いた、片側が数の不等式 $2\sin x\ge1\ (0\le x\le2\pi)$・$\tan\theta<1\ (0\le\theta<\frac\pi2)$ の解。
//!
//! 片側に文字の無い不等式は、解く式（両側に文字のある $\sin x\le x\ (x\ge0)$ は、どの $x$ でもの主張。[`crate::views::ranged_claims`]）。
//! 範囲を、等号の解・値の無い所（分母の 0・$\tan$ の極・対数の中の 0）・範囲の端で区切り、区切りの間の点の値で、成り立つ区間を決める。
//! 端はどれも厳密な値。等号の解を厳密に求められない式・区切りの間で値の大小がそろわない式は、何も言わない
//!
//! - 座標 $x$: 図（成り立つ点）は今までの道のまま、解を注に（[`note`]）
//! - ほかの文字: 図は無いので、解が答え（[`read`]）

use crate::derivatives::{answer, Answer};
use crate::eval::{Params, Program};
use crate::exact::definite::{cmp_points, solutions_inside, sort_exact};
use crate::exact::latex::Style;
use crate::exact::limit::Point;
use crate::exact::spans::{self, Need, Span};
use crate::exact::term::{sub, Term};
use crate::exact::{solve, Budget, DEFAULT_WORK};
use crate::parser::{Chain, Expr, Formula, Rel};
use crate::textbook::Sheet;
use crate::views::set_of_sets::split;
use std::cmp::Ordering;

/// 区切りの間で値を見る点の数
const SAMPLES: usize = 24;
/// 区切りの数の上限（これより多ければ、区間を並べても読めない）
const CUTS: usize = 40;

/// 範囲の端。無ければ限りなし
#[derive(Default, Clone)]
struct Ends {
    lo: Option<(Term, bool)>,
    hi: Option<(Term, bool)>,
}

/// 範囲 `0<=x<=2 pi`・`x>0,x<1` の端。文字は `v` だけ、端は数
fn ends(ranges: &[&str], v: &str, params: &Params) -> Option<Ends> {
    let mut out = Ends::default();
    for r in ranges {
        let Formula::Chain(Chain { exprs, rels, .. }) = crate::parser::parse_formula(r, &[]).ok()? else { return None };
        let at = exprs.iter().position(|e| matches!(e, Expr::Var(n) if n == v))?;
        if exprs.len() > 3 || exprs.iter().filter(|e| e.uses_var(v)).count() != 1 {
            return None;
        }
        for (k, rel) in rels.iter().enumerate() {
            let (end, before) = if k + 1 == at { (&exprs[k], true) } else if k == at { (&exprs[k + 1], false) } else { return None };
            let (less, closed) = match rel {
                Rel::Lt => (true, false),
                Rel::Le => (true, true),
                Rel::Gt => (false, false),
                Rel::Ge => (false, true),
                _ => return None,
            };
            let side = if before == less { &mut out.lo } else { &mut out.hi };
            if side.is_some() {
                return None;
            }
            *side = Some((crate::exact::term_in(end, params, &[]).filter(Term::is_number)?, closed));
        }
    }
    (out.lo.is_some() || out.hi.is_some()).then_some(out)
}

/// 範囲の中の解。`line` は `式 < 数, 範囲`
pub(super) struct Solved {
    pub letter: String,
    spans: Vec<Span>,
    /// 1 点だけの解
    points: Vec<Term>,
    /// 範囲の全部か
    pub whole: bool,
}

impl Solved {
    pub fn latex(&self) -> String {
        let st = Style { decimal: false, input: false };
        let shown = crate::discrete::tex(&Expr::Var(self.letter.clone()));
        if self.spans.is_empty() && self.points.is_empty() {
            return "\\text{この範囲に解はありません}".into();
        }
        let mut parts = spans::latex(&shown, &self.spans, &st);
        if !self.points.is_empty() {
            parts.push(format!("{shown}={}", solve::points_latex(&self.points, &st)));
        }
        parts.join(",\\ ")
    }

    /// 文の中の値（小数）
    pub fn text(&self) -> String {
        let name = crate::expand::screen_name(&self.letter);
        let number = |t: &Term| solve::approx(t).map_or("?".into(), crate::critical::num_text);
        let sign = |closed: bool| if closed { "≤" } else { "<" };
        let mut parts: Vec<String> = self
            .spans
            .iter()
            .map(|s| match (&s.lo, &s.hi) {
                (Some(a), Some(b)) => format!("{} {} {name} {} {}", number(&a.0), sign(a.1), sign(b.1), number(&b.0)),
                (Some(a), None) => format!("{name} {} {}", if a.1 { "≥" } else { ">" }, number(&a.0)),
                (None, Some(b)) => format!("{name} {} {}", sign(b.1), number(&b.0)),
                (None, None) => format!("どの {name} でも"),
            })
            .collect();
        parts.extend(self.points.iter().map(|p| format!("{name} = {}", number(p))));
        if parts.is_empty() { "この範囲に解はありません".into() } else { format!("この範囲の解: {}", parts.join("、")) }
    }
}

pub(super) fn solved(line: &str, params: &Params) -> Option<Solved> {
    if !line.contains(',') || !line.contains(['<', '>', '≤', '≥']) || line.contains(['@', ';', '⦃', '⟦', '[', '∈', '⇒', '⇔', '≠', '∣', '\'', '_', '…', '∧', '∨', '¬', '≈', '≡', '∞']) && !line.contains("@logbase(") {
        return None;
    }
    let parts = split(line, |c| c == ',');
    let (claim, ranges) = parts.split_first()?;
    let names = crate::expand::names();
    let Formula::Chain(Chain { exprs, rels, .. }) = crate::parser::parse_formula(claim, &names).ok()? else { return None };
    let ([l, r], [rel]) = (exprs.as_slice(), rels.as_slice()) else { return None };
    let (less, closed) = match rel {
        Rel::Lt => (true, false),
        Rel::Le => (true, true),
        Rel::Gt => (false, false),
        Rel::Ge => (false, true),
        _ => return None,
    };
    // スライダーを使う行は、動かすたびに変わるので言わない
    let letters = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.retain(|n| !crate::expand::is_defined(n));
        v.sort();
        v.dedup();
        v
    };
    let (a, b) = (letters(l), letters(r));
    let own = if a.is_empty() { b } else if b.is_empty() { a } else { return None };
    let [v] = own.as_slice() else { return None };
    if params.contains_key(v) || matches!(l, Expr::Var(_)) || matches!(r, Expr::Var(_)) || matches!(v.as_str(), "z" | "w") {
        return None;
    }
    let range = ends(ranges, v, params)?;
    let free = [v.clone()];
    let budget = Budget::new(DEFAULT_WORK / 5);
    let (cuts, lo, hi) = crate::exact::with_work_limit(DEFAULT_WORK / 5, || {
        let gap = sub(crate::exact::term_in(l, params, &free)?, crate::exact::term_in(r, params, &free)?);
        let point = |e: &Option<(Term, bool)>, far: Point| e.as_ref().map_or(far, |e| Point::Finite(e.0.clone()));
        let (lo, hi) = (point(&range.lo, Point::MinusInf), point(&range.hi, Point::PlusInf));
        if cmp_points(&lo, &hi)? != Ordering::Less {
            return None;
        }
        // 等号の解と、値の無い所・折れ目
        let zeros = |t: &Term| -> Option<Vec<Term>> {
            if !solve::contains(t, v) {
                return Some(Vec::new());
            }
            let s = solve::solve(t, &Term::zero(), v, &budget).ok().filter(|s| !s.all && s.spans.is_empty())?;
            solutions_inside(&s, &lo, &hi).ok()
        };
        let mut needs: Vec<Need> = Vec::new();
        for e in [l, r] {
            spans::needs_of_expr(e, v, &mut |e| crate::exact::term_in(e, params, &free).ok_or_else(|| crate::exact::Stop::NotFound(String::new())), &mut needs).ok()?;
        }
        let mut cuts = zeros(&gap)?;
        for n in &needs {
            cuts.extend(zeros(n.term())?);
        }
        sort_exact(&mut cuts).ok()?;
        cuts.dedup_by(|a, b| a == b || cmp_points(&Point::Finite(a.clone()), &Point::Finite(b.clone())) == Some(Ordering::Equal));
        // 等号の成り立つ点か・値のある点か
        let at = |p: &Term| -> Option<(bool, bool)> {
            let real = needs.iter().map(|n| n.holds(v, p)).collect::<Option<Vec<_>>>()?.into_iter().all(|t| t);
            if !real {
                return Some((false, false));
            }
            let g = crate::exact::diff::subst_checked(&gap, v, p).ok()?;
            let s = if g.is_zero() { 0 } else { crate::exact::values::real_sign(&g).or_else(|| crate::limits_state::shown_zero(&g).then_some(0))? };
            Some((true, if s == 0 { closed } else { (s < 0) == less }))
        };
        let cuts = cuts.into_iter().map(|p| at(&p).map(|a| (p, a))).collect::<Option<Vec<_>>>()?;
        let end = |e: &Option<(Term, bool)>| -> Option<Option<(Term, bool)>> {
            Some(match e {
                None => None,
                Some((t, open)) => Some((t.clone(), *open && at(t)?.1)),
            })
        };
        Some((cuts, end(&range.lo)?, end(&range.hi)?))
    })
    .0?;
    if cuts.len() > CUTS {
        return None;
    }
    // 区切りの間の値
    let program = |e: &Expr| crate::expand::expand(e, params).ok().and_then(|e| Program::compile_with(&e, &[v.as_str()], params).ok());
    let (p, q) = (program(l)?, program(r)?);
    let holds = |x: f64| -> Option<Option<bool>> {
        let value = |p: &Program| {
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&[&[x]], &mut out);
            out[0]
        };
        let (a, b) = (value(&p), value(&q));
        if !a.re.is_finite() || !b.re.is_finite() || a.im.abs() > 1e-12 || b.im.abs() > 1e-12 {
            return Some(None);
        }
        // 等号に近すぎる点では決めない
        ((a.re - b.re).abs() > 1e-12 * (1.0 + a.re.abs().max(b.re.abs()))).then_some(Some((a.re < b.re) == less))
    };
    let mut marks: Vec<Option<(Term, bool)>> = vec![lo.clone()];
    marks.extend(cuts.iter().map(|(p, (_, h))| Some((p.clone(), *h))));
    marks.push(hi.clone());
    let place = |m: &Option<(Term, bool)>, far: f64| m.as_ref().map_or(Some(far), |m| solve::approx(&m.0));
    let mut inside = Vec::new();
    for w in marks.windows(2) {
        let (a, b) = (place(&w[0], f64::NEG_INFINITY)?, place(&w[1], f64::INFINITY)?);
        let sample = |k: usize| {
            let t = (k as f64 + 0.5) / SAMPLES as f64;
            match (a.is_finite(), b.is_finite()) {
                (true, true) => a + (b - a) * t,
                (true, false) => a + t / (1.0 - t),
                (false, true) => b - t / (1.0 - t),
                (false, false) => (2.0 * t - 1.0) / (t * (1.0 - t)),
            }
        };
        let seen: Vec<Option<bool>> = (0..SAMPLES).map(|k| holds(sample(k))).collect::<Option<_>>()?;
        if seen.iter().any(|s| *s != seen[0]) {
            return None;
        }
        inside.push(seen[0] == Some(true));
    }
    // つなぐ
    let (mut out, mut points): (Vec<Span>, Vec<Term>) = (Vec::new(), Vec::new());
    let mut open: Option<Option<(Term, bool)>> = None;
    for (k, on) in inside.iter().enumerate() {
        if *on && open.is_none() {
            open = Some(marks[k].clone());
        }
        let edge = &marks[k + 1];
        let joined = *on && inside.get(k + 1) == Some(&true) && edge.as_ref().is_some_and(|e| e.1);
        if *on && !joined {
            out.push(Span { lo: open.take()?, hi: edge.clone() });
        } else if !*on && inside.get(k + 1) != Some(&true) {
            // 両側が外れる、1 点だけの解
            points.extend(edge.as_ref().filter(|e| e.1).map(|e| e.0.clone()));
        }
    }
    if inside.first() == Some(&false) {
        if let Some((t, true)) = &marks[0] {
            points.insert(0, t.clone());
        }
    }
    let same = |a: &Option<(Term, bool)>, b: &Option<(Term, bool)>| a.as_ref().map(|e| e.1) == b.as_ref().map(|e| e.1);
    let whole = points.is_empty() && matches!(out.as_slice(), [s] if same(&s.lo, &range.lo) && same(&s.hi, &range.hi) && inside.iter().all(|t| *t));
    Some(Solved { letter: v.clone(), spans: out, points, whole })
}

/// 座標でない文字の不等式の行の答え
pub(super) fn read(line: &str, others: &[&str], sheet: &Sheet) -> Option<String> {
    if !line.contains(',') || !line.contains(['<', '>']) {
        return None;
    }
    let used = super::names(line);
    let [v] = used.as_slice() else { return None };
    let taken = sheet.params.contains_key(v) || sheet.names(v) || crate::expand::is_defined(v) || others.iter().any(|l| super::names(l).contains(v));
    if taken || matches!(v.as_str(), "x" | "y" | "z" | "w" | "r" | "n" | "k" | "m" | "p" | "q") {
        return None;
    }
    // 文字が 2 か所以上の式は、今までの段が主張として読む
    let claim = crate::generic::Scan::new(split(line, |c| c == ',').first()?)?;
    if (0..claim.len_tokens()).filter(|k| matches!(claim.tok(*k), Some(crate::parser::Tok::Var(n)) if n == v)).count() > 1 {
        return None;
    }
    let s = solved(line, sheet.params).filter(|s| !s.whole)?;
    let kind = format!("{} の不等式。{}", crate::views::choice::greek(&s.letter), s.text());
    Some(answer(Answer { kind, latex: s.latex() }))
}

/// 座標 $x$ の不等式の行に添える注
pub(super) fn note(line: &str, params: &Params) -> Option<String> {
    let s = solved(line, params).filter(|s| !s.whole && matches!(s.letter.as_str(), "x" | "y"))?;
    Some(s.text())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn latex(line: &str) -> Option<String> {
        solved(line, &Params::new()).map(|s| s.latex())
    }

    #[test]
    fn solutions_are_exact() {
        let t = latex("2 sin x>=1,0<=x<=2 pi").unwrap();
        assert!(t.contains("\\frac{\\pi}{6}") && t.contains("\\frac{5\\pi}{6}") && !t.contains(",\\ "), "{t}");
        let t = latex("cos x<((1)/(2)),0<=x<2 pi").unwrap();
        assert!(t.contains("\\frac{\\pi}{3}") && t.contains("\\frac{5\\pi}{3}"), "{t}");
        // tan の極で切れる
        let t = latex("tan {theta} <1,0<= {theta} < pi").unwrap();
        assert!(t.contains("\\frac{\\pi}{4}") && t.contains("\\frac{\\pi}{2}"), "{t}");
        // 2 つの区間・1 点だけの解・解なし
        assert_eq!(latex("x^(2)>=1,-2<=x<=2").unwrap().matches(",\\ ").count(), 1);
        assert_eq!(latex("x^(2)<=0,-2<=x<=2").unwrap(), "x=0");
        assert!(latex("sin x>2,0<=x<= pi").unwrap().contains("ありません"));
        assert!(solved("x^(2)>=0,-1<=x<=1", &Params::new()).unwrap().whole);
        // 両側に文字のある式は、主張
        assert!(latex("sin x<=x,x>=0").is_none());
        assert!(latex("2 sin x>=1").is_none());
    }
}
