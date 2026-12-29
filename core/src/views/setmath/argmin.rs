//! 最小・最大を取る点の集合 $\operatorname{argmin}_{x\in A}f(x)$・$\operatorname{argmax}$（文書 26 の SN18）。
//!
//! 有限集合は要素ごとに丸める前の値で比べる。数直線の区間は、像（[`LineSet::map`]）の端から下限と「取られるか」を決め、
//! 下限と等しい点を解く。取られなければ空集合と、そう言う文。決められないときは答えを出さない

use std::cmp::Ordering;

use super::convex::Num;
use super::mark::{Names, Place};
use super::shape::{self, Seg};
use crate::eval::Program;
use crate::line_set::{LineSet, Span};
use crate::logic::{Lit, Op};
use crate::parser::{Expr, Formula, SetE};

/// 変数 1 つの条件を、数直線の全体で解く。量化などで解く形にならなければ None
pub fn solved(cond: &Formula, var: &str) -> Result<Option<LineSet>, String> {
    if *cond == Formula::True {
        return Ok(Some(LineSet { spans: vec![Span::new(f64::NEG_INFINITY, f64::INFINITY, true, true)], complete: true }));
    }
    if crate::logic::has_quantifier(cond, &crate::expand::set_def) || crate::logic::has_topology(cond, &crate::expand::set_def) {
        return Ok(None);
    }
    let clauses = crate::logic::clauses(cond, &[var.to_string()], &crate::expand::set_def)?;
    let sliders = crate::expand::sliders();
    for l in clauses.iter().flatten() {
        for e in [&l.l, &l.r] {
            let p = Program::compile_with(e, &[var], &sliders)?;
            crate::expand::note_params(p.used_params());
        }
    }
    Ok(Some(widened(crate::line_set::solve_all(&clauses, var, &sliders, None))))
}

/// 解く範囲の端で切れた区間は、∞ まで
fn widened(mut s: LineSet) -> LineSet {
    let far = crate::line_set::image::FAR;
    for p in &mut s.spans {
        *p = Span::new(if p.lo <= -far { f64::NEG_INFINITY } else { p.lo }, if p.hi >= far { f64::INFINITY } else { p.hi }, p.lo_open, p.hi_open);
    }
    s
}

/// 数直線の全体を、周期のある関数なら 1 周期に（値は全部出てくる）
pub fn one_period(on: LineSet, f: &Expr, var: &str) -> LineSet {
    let whole = matches!(on.spans.as_slice(), [s] if s.lo.is_infinite() && s.hi.is_infinite());
    let period = crate::expand::extremum::period(f, var, &crate::expand::sliders()).filter(|p| whole && p.is_finite() && *p > 0.0);
    period.map_or(on, |p| LineSet { spans: vec![Span::closed(0.0, p)], complete: true })
}

/// 折れ・跳びの無い、どこでも値のある式か
fn smooth(f: &Expr) -> bool {
    fn calls(e: &Expr) -> bool {
        use crate::functions::Func as F;
        match e {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
            Expr::Neg(a) => calls(a),
            Expr::Bin(_, a, b) => calls(a) && calls(b),
            Expr::Call(F::Sin | F::Cos | F::Exp | F::Sinh | F::Cosh | F::Tanh | F::Atan | F::Asinh, a) => a.iter().all(calls),
            _ => false,
        }
    }
    calls(f) && crate::logic::domain(f) == Some(Formula::True)
}

/// なめらかな関数の、導関数の零点と閉じた端のうち、値がいちばん小さい（大きい）点。(その値, 点)。
/// 零点を全部見つけたと言えないとき・僅差で決められないときは None
fn by_slope(f: &Expr, var: &str, on: &LineSet, max: bool, program: &Program) -> Option<(f64, Vec<f64>)> {
    if !smooth(f) {
        return None;
    }
    let sliders = crate::expand::sliders();
    let slope = crate::diff::diff(f, var).ok()?;
    let zero = |dom| crate::line_set::solve_all(&[vec![Lit { l: slope.clone(), op: Op::Eq, r: Expr::Num(0.0) }]], var, &sliders, dom);
    let (lo, hi) = (on.spans.first()?.lo, on.spans.last()?.hi);
    let flat = zero((lo.is_finite() && hi.is_finite()).then_some((lo, hi)));
    if !flat.complete || !flat.spans.iter().all(Span::is_point) {
        return None;
    }
    let ends = on.spans.iter().flat_map(|s| [(s.lo, s.lo_open), (s.hi, s.hi_open)]).filter(|e| !e.1).map(|e| e.0);
    let at: Vec<f64> = flat.spans.iter().map(|s| s.lo).filter(|x| on.contains(*x)).chain(ends).collect();
    let values: Vec<f64> = at.iter().map(|x| value(program, *x)).collect();
    let best = values.iter().copied().reduce(|a, b| if (b > a) == max { b } else { a })?;
    let gap = |v: &f64| (v - best).abs() / best.abs().max(1.0);
    if values.iter().any(|v| (1e-12..1e-9).contains(&gap(v))) {
        return None;
    }
    let taken = at.iter().zip(&values).filter(|(_, v)| gap(v) < 1e-12).map(|(x, _)| *x).collect();
    Some((best, taken))
}

/// `_(x∈A)f(x)` の (変数, A の文, f の文)。変数は 1 つか、組 `(a,b)∈A`・並び `a,b∈A`（それぞれが A を動く）
fn parts(rest: &str) -> Option<(Vec<String>, bool, String, String)> {
    let chars: Vec<char> = rest.trim().strip_prefix('_')?.chars().collect();
    let end = super::super::matching(&chars, 0)?;
    let head: String = chars[1..end].iter().collect();
    // 不等式で書いた範囲 t>0・0≤p≤1 は、区間
    let opened = head.contains(['<', '>']).then(|| crate::ode::as_interval(&head)).flatten();
    let (var, set) = opened.as_deref().unwrap_or(&head).split_once('∈')?;
    let inner = var.trim().strip_prefix('(').and_then(|v| v.strip_suffix(')'));
    let names: Vec<String> = inner.unwrap_or(var).split(',').map(|v| super::super::unwritten(v.trim())).collect();
    let each = inner.is_none() && names.len() > 1;
    Some((names, each, set.trim().into(), chars[end + 1..].iter().collect::<String>().trim().into()))
}

fn value(p: &Program, x: f64) -> f64 {
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[&[x]], &mut out);
    crate::eval::as_real(out[0])
}

/// 平面・空間の中を動くときの、最小・最大を取る点。全体の上の 2 次式（最小二乗法）は平方完成で正確に、ほかは探した点
fn over_space(max: bool, vars: &[String], set: SetE, f: &Expr) -> Result<SetE, String> {
    use super::quadratic::{least, Least};
    let (name, small) = if max { ("argmax", "最大") } else { ("argmin", "最小") };
    let sliders = crate::expand::sliders();
    let n = super::dims(&set)?;
    if vars.len() > 1 && vars.len() != n {
        return Err(format!("{name} の動く文字は {} 個ですが、集合の点の成分は {n} 個です", vars.len()));
    }
    let own: Vec<String> = (0..n).map(|k| format!(" 91:{}{k}", vars[if vars.len() > 1 { k } else { 0 }])).collect();
    let tuple = Expr::Tuple(own.iter().map(|v| Expr::Var(v.clone())).collect());
    let put = |e: &Expr| {
        e.substitute(&|v: &str| {
            let k = vars.iter().position(|m| m == v)?;
            Some(if vars.len() > 1 { Expr::Var(own[k].clone()) } else { tuple.clone() })
        })
    };
    let goal = crate::expand::number_value(&put(f), &sliders)?.ok_or_else(|| format!("{name} の後の式は、数になる式で書いてください（ベクトルなら大きさ ‖v‖ など）"))?;
    super::note_sliders(&goal);
    if let Some(e) = {
        let shown: Vec<&str> = own.iter().map(String::as_str).collect();
        crate::eval::param_error_in(&goal, &shown, &sliders)
    } {
        return Err(e);
    }
    let shown = n <= 3;
    if whole_space(&set) {
        match least(&goal, &own, max) {
            Some(Least::Endless) => {
                crate::expand::add_note(&format!("{small}値は無いので空集合（いくらでも{}なる）", if max { "大きく" } else { "小さく" }));
                return Ok(SetE::Empty);
            }
            Some(Least::At { point, free, .. }) if free.is_empty() => {
                if !shown {
                    let text = point.iter().map(|x| super::super::table::number_text(x.v)).collect::<Vec<_>>().join(", ");
                    return Err(format!("{small}を取る点は ({text}) です（成分が {n} 個なので、図にはできません）"));
                }
                return Ok(SetE::Finite(vec![Expr::Tuple(point.iter().map(Num::expr).collect())]));
            }
            Some(Least::At { flat, .. }) if shown => {
                crate::expand::add_note(&format!("{small}を取る点は 1 つに決まらない（1 次方程式の解の全体）"));
                let letters = ["x", "y", "z"];
                let named = |e: &Expr| e.substitute(&|v: &str| own.iter().position(|o| o == v).map(|k| Expr::Var(letters[k].into())));
                let zero = flat.iter().map(|e| Formula::Chain(crate::parser::Chain { exprs: vec![named(e), Expr::Num(0.0)], rels: vec![crate::parser::Rel::Eq], pos: vec![0; 2] })).collect();
                let point = Expr::Tuple(letters[..n].iter().map(|v| Expr::Var((*v).into())).collect());
                return Ok(SetE::Builder { point, cond: Box::new(Formula::And(zero)) });
            }
            _ => {}
        }
    }
    let undecided = || format!("{small}を取る点は、数値では決められません");
    if !shown {
        return Err(undecided());
    }
    let cond = Formula::In(tuple, set);
    let best = crate::relation::optimum::over(&goal, &cond, &sliders, max, false).ok_or_else(undecided)??;
    if best.open {
        return Err(undecided());
    }
    if best.attained != crate::relation::judge::Tri::In {
        crate::expand::add_note(&format!("{small}値は無いので空集合"));
        return Ok(SetE::Empty);
    }
    crate::expand::add_note("探して見つけた点（数値の近似。同じ値の点がほかにもあれば、その 1 つ）");
    Ok(SetE::Finite(vec![Expr::Tuple(best.at.iter().map(|v| Expr::Num(crate::relation::order::snap(*v))).collect())]))
}

/// 集合が ℝⁿ の全体か
fn whole_space(s: &SetE) -> bool {
    match s {
        SetE::Numbers('ℝ') => true,
        SetE::Interval { lo, hi, .. } => lo.infinity_sign().is_some_and(|s| s < 0) && hi.infinity_sign().is_some_and(|s| s > 0),
        SetE::Product(v) => v.iter().all(whole_space),
        _ => false,
    }
}

pub fn set(max: bool, rest: &str, names: &Names) -> Result<SetE, String> {
    let name = if max { "argmax" } else { "argmin" };
    let (small, end) = if max { ("最大", "上限") } else { ("最小", "下限") };
    let (vars, each, on, body) = parts(rest).ok_or_else(|| format!("{name} は、{name}_{{x ∈ A}} f(x) の形で書いてください"))?;
    if body.is_empty() {
        return Err(format!("{name} の後に、{small}にする式を書いてください"));
    }
    let chars: Vec<char> = on.chars().collect();
    let set = super::operand(&names.mark(&chars, Place::Set, &[])?, names)?;
    let sliders = crate::expand::sliders();
    let f = crate::parser::parse_with(&body, &crate::expand::names()).map_err(|e| e.to_string())?;
    let size = super::dims(&set)?;
    if each {
        // argmin_{a,b∈ℝ} f(a,b): それぞれが同じ集合を動く
        return over_space(max, &vars, SetE::Product(vec![set; vars.len()]), &f);
    }
    if vars.len() > 1 || size > 1 && shape::points(&set).is_none() {
        return over_space(max, &vars, set, &f);
    }
    let var = vars.into_iter().next().unwrap_or_default();
    // 動かす文字は、同じ名前のスライダーがあっても、この式の中だけの文字
    let own = " 91:".to_string() + &var;
    // 点の名前（p ∈ 平面の有限集合）は、組を入れる
    if let Some(points) = shape::points(&set) {
        let mut best: Vec<(Num, Expr)> = Vec::new();
        for p in points {
            let at = crate::logic::tuple_of(p.iter().map(Num::expr).collect());
            let e = f.substitute(&|v: &str| (v == var).then(|| at.clone()));
            if let Some(e) = crate::expand::expand(&e, &sliders).ok().and_then(|e| crate::eval::param_error_in(&e, &[], &sliders)) {
                return Err(e);
            }
            // 値の無い点は除く
            let Some(v) = super::number(&e) else { continue };
            match best.first().map(|b| if max { b.0.cmp(&v) } else { v.cmp(&b.0) }) {
                None | Some(Ordering::Less) => best = vec![(v, at)],
                Some(Ordering::Equal) => best.push((v, at)),
                Some(Ordering::Greater) => {}
            }
        }
        return Ok(if best.is_empty() { SetE::Empty } else { SetE::Finite(best.into_iter().map(|b| b.1).collect()) });
    }
    if super::dims(&set)? != 1 {
        return Err(format!("{name} は、数直線の集合か、有限集合の上だけを計算できます"));
    }
    let undecided = || format!("{small}を取る点は、数値では決められません");
    let f = f.substitute(&|v: &str| (*v == var).then(|| Expr::Var(own.clone())));
    // 数だけの二項係数（尤度 $\\binom{10}2p^2(1-p)^8$）は、値に
    let f = crate::expand::expand(&f, &sliders)?.rewrite(&|e| {
        let Expr::Call(crate::functions::Func::NCr, a) = e else { return None };
        let own = a.iter().all(|a| matches!(a, Expr::Num(_)));
        let v = own.then(|| crate::judge::fraction_of(e, &sliders)).flatten().map(|v| v.to_f64().value())?;
        (v.abs() < 9e15).then_some(Expr::Num(v))
    });
    super::note_sliders(&f);
    let program = Program::compile_with(&f, &[&own], &sliders)?;
    let exact = shape::segments(&set);
    let on = match &exact {
        Some(v) => LineSet::of(
            v.iter()
                .map(|s| {
                    let (lo, hi) = (s.lo.as_ref().map_or(f64::NEG_INFINITY, |e| e.0.v), s.hi.as_ref().map_or(f64::INFINITY, |e| e.0.v));
                    Span::new(lo, hi, s.lo.as_ref().is_none_or(|e| e.1), s.hi.as_ref().is_none_or(|e| e.1))
                })
                .collect(),
            &|_| 0.0,
        ),
        None => solved(&Formula::In(Expr::Var(own.clone()), set.clone()), &own)?.filter(|s| s.complete).ok_or_else(undecided)?,
    };
    if on.spans.is_empty() {
        return Ok(SetE::Empty);
    }
    let slopes = by_slope(&f, &own, &on, max, &program);
    let mut image = one_period(on.clone(), &f, &own).map(&f, &own, &sliders);
    // 端の全部が閉じた有限の範囲なら、なめらかな関数の最小は、導関数の零点か端で取られる
    let closed = on.spans.iter().all(|s| !s.lo_open && !s.hi_open);
    if let (true, false, Some((v, _))) = (closed, image.complete, &slopes) {
        image = LineSet { spans: vec![Span::point(*v)], complete: true };
    }
    if !image.complete {
        return Err(undecided());
    }
    let Some(edge) = (if max { image.spans.last() } else { image.spans.first() }) else { return Ok(SetE::Empty) };
    let (bound, open) = if max { (edge.hi, edge.hi_open) } else { (edge.lo, edge.lo_open) };
    if open {
        let text = if bound.is_infinite() { if max { "∞".into() } else { "−∞".into() } } else { super::super::table::number_text(bound) };
        crate::expand::add_note(&format!("{small}値は無いので空集合（{end}は {text}。取られない）"));
        return Ok(SetE::Empty);
    }
    // 下限と等しい点。周期のある関数は表示範囲の中だけ
    let endless = on.spans.iter().any(|s| s.lo.is_infinite() || s.hi.is_infinite());
    let level = |dom: Option<(f64, f64)>| {
        let lit = Lit { l: f.clone(), op: Op::Eq, r: Expr::Num(bound) };
        crate::line_set::solve_all(&[vec![lit]], &own, &sliders, dom)
    };
    let mut at = match slopes.filter(|(v, _)| (v - bound).abs() <= 1e-9 * bound.abs().max(1.0)) {
        Some((_, points)) => LineSet { spans: points.into_iter().map(Span::point).collect(), complete: true },
        None => widened(level(None)),
    };
    if !at.complete && endless {
        let view = crate::expand::view_box();
        at = level(Some((view[0], view[1])));
        crate::expand::add_note("表示範囲の中だけ");
    }
    // 端の点は、方程式を解いた誤差で外れないように、値で調べて足す
    let near = |x: f64| (value(&program, x) - bound).abs() <= 1e-12 * bound.abs().max(1.0);
    let ends = on.spans.iter().flat_map(|s| [(s.lo, s.lo_open), (s.hi, s.hi_open)]).filter(|(x, open)| !open && near(*x)).map(|(x, _)| Span::point(x));
    let inside = at.inter(&on);
    let complete = at.complete;
    let all: Vec<Span> = inside.spans.iter().copied().chain(ends).collect();
    let at = LineSet::of(all, &|x| 1e-9 * x.abs().max(1.0));
    if at.spans.is_empty() || !complete {
        return Err(undecided());
    }
    // 導関数の零点・範囲の端が式で分かれば、その値にする（1/3 が 0.3333… にならないように）
    let mut known: Vec<Num> = exact.iter().flatten().flat_map(|s| [&s.lo, &s.hi]).flatten().map(|e| e.0.clone()).collect();
    if let Some(roots) = crate::diff::diff(&f, &own).ok().and_then(|d| crate::logic::solve_for(&Lit { l: d, op: Op::Eq, r: Expr::Num(0.0) }, &own, &sliders)) {
        known.extend(roots.iter().filter_map(|r| r.value.as_ref()).filter_map(super::number));
    }
    let slope = crate::diff::diff(&f, &own).ok();
    // 近くの分母の小さい分数で、導関数がちょうど 0 になるか
    let fraction = |x: f64| -> Option<Num> {
        let d = slope.as_ref()?;
        (1..=1000).map(|k| f64::from(k)).find_map(|k| {
            let n = (x * k).round();
            if (n / k - x).abs() > 1e-9 * x.abs().max(1.0) {
                return None;
            }
            let q = Num::of(n).div(&Num::of(k));
            let at = super::number(&d.substitute(&|v: &str| (v == own).then(|| q.expr())))?;
            (at.q.is_some() && at.is_zero()).then_some(q)
        })
    };
    let mut rough = false;
    let segs = at
        .spans
        .iter()
        .map(|s| {
            if !s.is_point() {
                return Seg::of_span(s);
            }
            let hit = fraction(s.lo).or_else(|| known.iter().find(|k| (k.v - s.lo).abs() <= 1e-6 * s.lo.abs().max(1.0) && near(k.v)).cloned());
            rough |= hit.is_none();
            Seg::point(hit.unwrap_or_else(|| Num::of(s.lo)))
        })
        .collect();
    if rough {
        crate::expand::add_note("点の位置は数値で求めた近似");
    }
    Ok(shape::line_set(segs))
}
